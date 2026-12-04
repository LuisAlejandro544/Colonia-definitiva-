// pixel_art/mod.rs — Núcleo del generador procedural Pixel Art en Rust WASM.
// Define el búfer RGBA `Sprite`, sus primitivas de dibujo, la estructura `PixelAtlas`
// y reexporta los submódulos modulares de colonos, terrenos, ítems y paredes conectadas.

pub mod colonist;
pub mod items;
pub mod terrain;
pub mod walls;

pub use colonist::{generate_colonist_frame, ColonistAnim, ColonistAppearance};
pub use items::{
    generate_coal_48, generate_crop_item_48, generate_crop_stage_64, generate_furnace_item_48,
    generate_ore_vein_48, generate_plank_48, generate_resource_48, generate_seed_item_48,
    generate_statue_item_48, generate_sticks_48, generate_stone_brick_48, generate_tilled_soil_64,
    generate_tool_48, generate_tree_sapling_48, generate_wood_48, generate_wooden_barrel_48,
    generate_wooden_bucket_48, generate_wooden_cup_48, generate_wooden_door_item_48, ToolKind,
};
pub use terrain::{
    generate_earth_tile_64, generate_refuge_64, generate_river_tile_64, generate_sea_tile_64,
    generate_shrub_48, generate_stone_tile_64, generate_tree_64, generate_tree_stage_64,
};
pub use walls::{
    generate_carpenter_bench_64, generate_carpenter_bench_rot_64, generate_door_blueprint_64,
    generate_furnace_64, generate_mason_bench_64, generate_mason_bench_rot_64, generate_statue_64,
    generate_wall_blueprint_64, generate_wood_door_64, generate_wood_floor_64,
    generate_wood_floor_blueprint_64, generate_wood_wall_64,
};

pub type Rgba = [u8; 4];

/// Construye un color RGBA de 8 bits por canal en tiempo de compilación.
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    [r, g, b, a]
}

/// Lienzo RGBA en memoria utilizado para componer sprites procedurales 48x48 y 64x64.
#[derive(Clone)]
pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
}

impl Sprite {
    /// Crea un sprite transparente con dimensiones `w` por `h`.
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![0; w * h * 4],
        }
    }

    /// Escribe un píxel con mezcla alfa si es semitransparente.
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Rgba) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let idx = ((y as usize) * self.w + (x as usize)) * 4;
        if c[3] == 255 {
            self.pixels[idx] = c[0];
            self.pixels[idx + 1] = c[1];
            self.pixels[idx + 2] = c[2];
            self.pixels[idx + 3] = 255;
        } else if c[3] > 0 {
            let sa = c[3] as f32 / 255.0;
            let da = 1.0 - sa;
            self.pixels[idx] = (c[0] as f32 * sa + self.pixels[idx] as f32 * da) as u8;
            self.pixels[idx + 1] = (c[1] as f32 * sa + self.pixels[idx + 1] as f32 * da) as u8;
            self.pixels[idx + 2] = (c[2] as f32 * sa + self.pixels[idx + 2] as f32 * da) as u8;
            self.pixels[idx + 3] = self.pixels[idx + 3].max(c[3]);
        }
    }

    /// Lee el color RGBA de un píxel (o transparente si está fuera de límites).
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Rgba {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return [0, 0, 0, 0];
        }
        let idx = ((y as usize) * self.w + (x as usize)) * 4;
        [
            self.pixels[idx],
            self.pixels[idx + 1],
            self.pixels[idx + 2],
            self.pixels[idx + 3],
        ]
    }

    /// Rellena un rectángulo sólido alineado a la rejilla de píxeles.
    pub fn fill_rect(&mut self, x0: i32, y0: i32, w: i32, h: i32, c: Rgba) {
        for y in y0..(y0 + h) {
            for x in x0..(x0 + w) {
                self.set(x, y, c);
            }
        }
    }

    /// Rellena una elipse centrada en `(cx, cy)` con radios `(rx, ry)`.
    pub fn fill_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba) {
        let min_x = (cx - rx - 1.0).floor() as i32;
        let max_x = (cx + rx + 1.0).ceil() as i32;
        let min_y = (cy - ry - 1.0).floor() as i32;
        let max_y = (cy + ry + 1.0).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = (x as f32 + 0.5 - cx) / rx.max(0.5);
                let dy = (y as f32 + 0.5 - cy) / ry.max(0.5);
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }

    /// Traza un segmento grueso redondeado (útil para brazos, piernas, troncos y ramas).
    pub fn fill_capsule(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, c: Rgba) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = ((dx * dx + dy * dy).sqrt() * 2.0).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.fill_ellipse(x0 + dx * t, y0 + dy * t, radius, radius, c);
        }
    }

    /// Añade un contorno pixel art oscuro de 1px alrededor de píxeles opacos.
    pub fn apply_outline(&mut self, outline: Rgba) {
        let copy = self.pixels.clone();
        let sw = self.w;
        let w = sw as i32;
        let h = self.h as i32;
        let is_opaque = |x: i32, y: i32| -> bool {
            if x < 0 || y < 0 || x >= w || y >= h {
                return false;
            }
            copy[((y as usize) * sw + (x as usize)) * 4 + 3] > 200
        };
        for y in 0..h {
            for x in 0..w {
                if !is_opaque(x, y)
                    && (is_opaque(x - 1, y)
                        || is_opaque(x + 1, y)
                        || is_opaque(x, y - 1)
                        || is_opaque(x, y + 1))
                {
                    self.set(x, y, outline);
                }
            }
        }
    }
}

/// Banco completo de texturas y sprites generados por semilla en Rust.
pub struct PixelAtlas {
    pub earth: Vec<Sprite>,           // 5 x 64x64 (incluye arena costera)
    pub stone: Vec<Sprite>,           // 4 x 64x64
    pub sea: Vec<Sprite>,             // 4 x 64x64
    pub river: Vec<Sprite>,           // 4 x 64x64 (río de agua dulce)
    pub trees: Vec<Sprite>,           // 4 x 64x64 (Roble, Pino, Sauce, Palma — Grande)
    pub trees_small: Vec<Sprite>,     // 4 x 64x64 (Etapa Pequeño por especie)
    pub trees_medium: Vec<Sprite>,    // 4 x 64x64 (Etapa Mediano por especie)
    pub refuge: Vec<Sprite>,          // 2 x 64x64 (frames)
    pub shrubs: Vec<Sprite>,          // 3 x 48x48 (especies)
    pub resources: Vec<Sprite>,       // 3 x 48x48 (Madera base, Piedra, Frutos)
    pub wood_items: Vec<Sprite>,      // 4 x 48x48 (Roble, Pino, Sauce, Palma)
    pub stick_item: Sprite,           // 48x48 (Palos de arbusto)
    pub coal_item: Sprite,            // 48x48 (Carbón mineral)
    pub crop_items: Vec<Sprite>,      // 2 x 48x48 (Papas, Zanahorias)
    pub seed_items: Vec<Sprite>,      // 2 x 48x48 (Semillas de Papa y Zanahoria)
    pub tree_sapling_item: Sprite,    // 48x48 (Brote de árbol plantable)
    pub ores: Vec<Sprite>,            // 3 x 48x48 (Menas de roca minables: Carbón, Férrica, Cuarzo)
    pub tools: Vec<Sprite>,           // 6 x 48x48 (Pala, Pico, Espada, Hacha, Azada, Cincel)
    pub tilled_soil: Sprite,          // 64x64 tierra labrada
    pub crop_potato: Vec<Sprite>,     // 3 x 64x64 etapas papa
    pub crop_carrot: Vec<Sprite>,     // 3 x 64x64 etapas zanahoria
    pub wall_wood: Vec<Sprite>,           // 16 x 64x64 auto-tiling de pared de troncos (mascara NESW)
    pub wall_blueprint: Vec<Sprite>,      // 16 x 64x64 planos conectados de pared
    pub wood_floor: Sprite,               // 64x64 suelo de tablones de madera
    pub wood_floor_blueprint: Sprite,     // 64x64 plano de suelo de tablones
    pub wood_door_h: Sprite,              // 64x64 puerta de madera horizontal cerrada
    pub wood_door_v: Sprite,              // 64x64 puerta de madera vertical cerrada
    pub wood_door_open_h: Sprite,         // 64x64 puerta horizontal abierta
    pub wood_door_open_v: Sprite,         // 64x64 puerta vertical abierta
    pub door_blueprint: Sprite,           // 64x64 plano de puerta
    pub carpenter_bench: Vec<Sprite>,     // 2 x 64x64 [plano, construida]
    pub mason_bench: Vec<Sprite>,         // 2 x 64x64 [plano, construida]
    pub carpenter_bench_rot: Vec<Sprite>, // 8 x 64x64 ([0..4] planos S/E/N/O, [4..8] construidas S/E/N/O)
    pub mason_bench_rot: Vec<Sprite>,     // 8 x 64x64 ([0..4] planos S/E/N/O, [4..8] construidas S/E/N/O)
    pub furnace: Vec<Sprite>,             // 3 x 64x64 [plano, construido f0, construido f1]
    pub statue: Vec<Sprite>,              // 2 x 64x64 [plano, construida]
    pub plank_item: Sprite,               // 48x48 tablones de madera
    pub cup_item: Sprite,                 // 48x48 vaso de madera
    pub bucket_item: Sprite,              // 48x48 cubo de madera
    pub door_item: Sprite,                // 48x48 puerta portátil
    pub barrel_item: Sprite,              // 48x48 barril artesanal
    pub stone_brick_item: Sprite,         // 48x48 ladrillos de piedra
    pub furnace_item: Sprite,             // 48x48 horno portátil
    pub statue_item: Sprite,              // 48x48 estatua portátil
}

impl PixelAtlas {
    /// Genera todos los sprites 64x64 y 48x48 del atlas de forma determinista según `seed`.
    pub fn generate(seed: u64) -> Self {
        Self {
            earth: (0..5).map(|v| generate_earth_tile_64(seed, v)).collect(),
            stone: (0..4).map(|v| generate_stone_tile_64(seed, v)).collect(),
            sea: (0..4).map(|f| generate_sea_tile_64(seed, f)).collect(),
            river: (0..4).map(|f| generate_river_tile_64(seed, f)).collect(),
            trees: (0..4).map(|s| generate_tree_64(seed, s)).collect(),
            trees_small: (0..4).map(|s| generate_tree_stage_64(seed, s, 0)).collect(),
            trees_medium: (0..4).map(|s| generate_tree_stage_64(seed, s, 1)).collect(),
            refuge: (0..2).map(generate_refuge_64).collect(),
            shrubs: (0..3).map(|s| generate_shrub_48(seed, s)).collect(),
            resources: (0..3).map(generate_resource_48).collect(),
            wood_items: (0..4).map(generate_wood_48).collect(),
            stick_item: generate_sticks_48(),
            coal_item: generate_coal_48(),
            crop_items: (0..2).map(generate_crop_item_48).collect(),
            seed_items: (0..2).map(generate_seed_item_48).collect(),
            tree_sapling_item: generate_tree_sapling_48(),
            ores: (0..3).map(|v| generate_ore_vein_48(seed, v)).collect(),
            tools: vec![
                generate_tool_48(ToolKind::Shovel),
                generate_tool_48(ToolKind::Pickaxe),
                generate_tool_48(ToolKind::Sword),
                generate_tool_48(ToolKind::Axe),
                generate_tool_48(ToolKind::Hoe),
                generate_tool_48(ToolKind::Chisel),
            ],
            tilled_soil: generate_tilled_soil_64(),
            crop_potato: (0..3).map(|st| generate_crop_stage_64(0, st)).collect(),
            crop_carrot: (0..3).map(|st| generate_crop_stage_64(1, st)).collect(),
            wall_wood: (0..16).map(generate_wood_wall_64).collect(),
            wall_blueprint: (0..16).map(generate_wall_blueprint_64).collect(),
            wood_floor: generate_wood_floor_64(),
            wood_floor_blueprint: generate_wood_floor_blueprint_64(),
            wood_door_h: generate_wood_door_64(false, false),
            wood_door_v: generate_wood_door_64(true, false),
            wood_door_open_h: generate_wood_door_64(false, true),
            wood_door_open_v: generate_wood_door_64(true, true),
            door_blueprint: generate_door_blueprint_64(),
            carpenter_bench: vec![
                generate_carpenter_bench_64(false),
                generate_carpenter_bench_64(true),
            ],
            mason_bench: vec![
                generate_mason_bench_64(false),
                generate_mason_bench_64(true),
            ],
            carpenter_bench_rot: (0..8)
                .map(|i| generate_carpenter_bench_rot_64(i >= 4, (i % 4) as u8))
                .collect(),
            mason_bench_rot: (0..8)
                .map(|i| generate_mason_bench_rot_64(i >= 4, (i % 4) as u8))
                .collect(),
            furnace: vec![
                generate_furnace_64(false, 0),
                generate_furnace_64(true, 0),
                generate_furnace_64(true, 1),
            ],
            statue: vec![generate_statue_64(false), generate_statue_64(true)],
            plank_item: generate_plank_48(),
            cup_item: generate_wooden_cup_48(),
            bucket_item: generate_wooden_bucket_48(),
            door_item: generate_wooden_door_item_48(),
            barrel_item: generate_wooden_barrel_48(),
            stone_brick_item: generate_stone_brick_48(),
            furnace_item: generate_furnace_item_48(),
            statue_item: generate_statue_item_48(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprite_dimensions_match_spec_64_and_48() {
        let atlas = PixelAtlas::generate(12345);
        assert_eq!(atlas.earth.len(), 5);
        assert_eq!(atlas.earth[0].w, 64);
        assert_eq!(atlas.earth[4].h, 64);
        assert_eq!(atlas.stone[0].w, 64);
        assert_eq!(atlas.sea[0].w, 64);
        assert_eq!(atlas.river.len(), 4);
        assert_eq!(atlas.river[0].w, 64);
        assert_eq!(atlas.trees[0].w, 64);
        assert_eq!(atlas.trees_small.len(), 4);
        assert_eq!(atlas.trees_medium.len(), 4);
        assert_eq!(atlas.trees_small[0].w, 64);
        assert_eq!(atlas.trees_medium[3].h, 64);
        assert_eq!(atlas.refuge[0].w, 64);
        assert_eq!(atlas.wall_wood.len(), 16);
        assert_eq!(atlas.wall_wood[0].w, 64);
        assert_eq!(atlas.wall_blueprint.len(), 16);
        assert_eq!(atlas.wood_floor.w, 64);
        assert_eq!(atlas.wood_floor_blueprint.h, 64);
        assert_eq!(atlas.wood_door_h.w, 64);
        assert_eq!(atlas.wood_door_v.h, 64);
        assert_eq!(atlas.carpenter_bench.len(), 2);
        assert_eq!(atlas.carpenter_bench[1].w, 64);
        assert_eq!(atlas.mason_bench.len(), 2);
        assert_eq!(atlas.mason_bench[1].w, 64);
        assert_eq!(atlas.carpenter_bench_rot.len(), 8);
        assert_eq!(atlas.carpenter_bench_rot[5].w, 64);
        assert_eq!(atlas.mason_bench_rot.len(), 8);
        assert_eq!(atlas.mason_bench_rot[7].h, 64);
        assert_eq!(atlas.furnace.len(), 3);
        assert_eq!(atlas.furnace[1].h, 64);
        assert_eq!(atlas.statue.len(), 2);
        assert_eq!(atlas.statue[1].w, 64);
        assert_eq!(atlas.tilled_soil.w, 64);
        assert_eq!(atlas.crop_potato.len(), 3);
        assert_eq!(atlas.crop_carrot.len(), 3);

        assert_eq!(atlas.shrubs[0].w, 48);
        assert_eq!(atlas.shrubs[0].h, 48);
        assert_eq!(atlas.resources[0].w, 48);
        assert_eq!(atlas.wood_items.len(), 4);
        assert_eq!(atlas.wood_items[3].w, 48);
        assert_eq!(atlas.stick_item.w, 48);
        assert_eq!(atlas.coal_item.w, 48);
        assert_eq!(atlas.tree_sapling_item.h, 48);
        assert_eq!(atlas.plank_item.w, 48);
        assert_eq!(atlas.cup_item.w, 48);
        assert_eq!(atlas.bucket_item.w, 48);
        assert_eq!(atlas.door_item.w, 48);
        assert_eq!(atlas.barrel_item.h, 48);
        assert_eq!(atlas.stone_brick_item.w, 48);
        assert_eq!(atlas.furnace_item.w, 48);
        assert_eq!(atlas.statue_item.h, 48);
        assert_eq!(atlas.crop_items.len(), 2);
        assert_eq!(atlas.crop_items[0].w, 48);
        assert_eq!(atlas.seed_items.len(), 2);
        assert_eq!(atlas.seed_items[0].w, 48);
        assert_eq!(atlas.seed_items[1].h, 48);
        assert_eq!(atlas.ores.len(), 3);
        assert_eq!(atlas.ores[0].w, 48);
        assert_eq!(atlas.ores[0].h, 48);
        assert_eq!(atlas.tools.len(), 6);
        assert_eq!(atlas.tools[0].w, 48);
        assert_eq!(atlas.tools[5].h, 48);

        // Validar unión continua de paredes de troncos hacia Este-Oeste y Norte-Sur
        let wall_ew = &atlas.wall_wood[0b0010 | 0b1000];
        let edge_left_alpha = wall_ew.get(0, 30)[3];
        let edge_right_alpha = wall_ew.get(63, 30)[3];
        assert_eq!(edge_left_alpha, 255);
        assert_eq!(edge_right_alpha, 255);

        let wall_ns = &atlas.wall_wood[0b0001 | 0b0100];
        assert_eq!(wall_ns.get(32, 0)[3], 255);
        assert_eq!(wall_ns.get(32, 63)[3], 255);

        let app = ColonistAppearance::from_seed(77);
        let col = generate_colonist_frame(&app, ColonistAnim::Work, 1, 1, 0, ToolKind::Chisel);
        assert_eq!(col.w, 48);
        assert_eq!(col.h, 48);
        assert!(col.pixels.as_chunks::<4>().0.iter().any(|px| px[3] == 255));

        let sleeping = generate_colonist_frame(&app, ColonistAnim::Sleep, 0, 0, 0, ToolKind::None);
        assert_eq!(sleeping.w, 48);
        assert!(sleeping.pixels.as_chunks::<4>().0.iter().any(|px| px[3] == 255));
    }
}
