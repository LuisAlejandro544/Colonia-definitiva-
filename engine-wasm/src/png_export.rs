// png_export.rs — Exportador nativo a formato .PNG dentro de Rust WebAssembly.
// Genera la hoja Atlas Pixel Art (64x64 tierra/piedra/mar/árboles/refugio + 48x48 arbustos/recursos/5 herramientas/colonos humanos)
// y un mapa completo de la semilla actual con zonas de almacenamiento.

use crate::pixel_art::{
    generate_colonist_frame, rgba, ColonistAnim, ColonistAppearance, PixelAtlas, Sprite, ToolKind,
};
use crate::world::{
    BenchKind, CropKind, FloorState, StructureState, TileBiome, TileKind, WallState, World,
    TILE_SIZE,
};

fn blit_into(dst: &mut [u8], dst_w: usize, dst_h: usize, sp: &Sprite, dx: usize, dy: usize) {
    for sy in 0..sp.h {
        let ty = dy + sy;
        if ty >= dst_h {
            continue;
        }
        for sx in 0..sp.w {
            let tx = dx + sx;
            if tx >= dst_w {
                continue;
            }
            let sidx = (sy * sp.w + sx) * 4;
            let a = sp.pixels[sidx + 3];
            if a == 0 {
                continue;
            }
            let didx = (ty * dst_w + tx) * 4;
            if a == 255 {
                dst[didx] = sp.pixels[sidx];
                dst[didx + 1] = sp.pixels[sidx + 1];
                dst[didx + 2] = sp.pixels[sidx + 2];
                dst[didx + 3] = 255;
            } else {
                let sa = a as u16;
                let da = 255 - sa;
                dst[didx] = ((sp.pixels[sidx] as u16 * sa + dst[didx] as u16 * da) / 255) as u8;
                dst[didx + 1] = ((sp.pixels[sidx + 1] as u16 * sa + dst[didx + 1] as u16 * da) / 255) as u8;
                dst[didx + 2] = ((sp.pixels[sidx + 2] as u16 * sa + dst[didx + 2] as u16 * da) / 255) as u8;
                dst[didx + 3] = 255;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_box(
    dst: &mut [u8],
    dst_w: usize,
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    border: [u8; 4],
    fill: [u8; 4],
) {
    for y in y0..(y0 + h) {
        for x in x0..(x0 + w) {
            let is_edge = x == x0 || y == y0 || x == x0 + w - 1 || y == y0 + h - 1;
            let c = if is_edge { border } else { fill };
            let idx = (y * dst_w + x) * 4;
            dst[idx] = c[0];
            dst[idx + 1] = c[1];
            dst[idx + 2] = c[2];
            dst[idx + 3] = c[3];
        }
    }
}

fn encode_rgba_png(w: u32, h: u32, rgba_bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("png header");
        writer.write_image_data(rgba_bytes).expect("png data");
    }
    out
}

/// Renderiza una hoja de sprites .PNG completa con todos los diseños 64x64 y 48x48
pub fn export_atlas_png(seed: u64, atlas: &PixelAtlas) -> Vec<u8> {
    let w = 592usize;
    let h = 848usize;
    let mut buf = vec![0u8; w * h * 4];
    for px in buf.as_chunks_mut::<4>().0 {
        px[0] = 20;
        px[1] = 24;
        px[2] = 24;
        px[3] = 255;
    }

    let cell_bg = rgba(30, 35, 34, 255);
    let cell_border = rgba(66, 76, 72, 255);

    // Fila 1: 4 Tierra 64x64 + 4 Piedra 64x64
    for i in 0..4 {
        let x = 16 + i * 70;
        draw_box(&mut buf, w, x - 1, 15, 66, 66, cell_border, cell_bg);
        blit_into(&mut buf, w, h, &atlas.earth[i], x, 16);

        let x2 = 16 + (i + 4) * 70;
        draw_box(&mut buf, w, x2 - 1, 15, 66, 66, cell_border, cell_bg);
        blit_into(&mut buf, w, h, &atlas.stone[i], x2, 16);
    }

    // Fila 2: 4 Mar 64x64 + 4 Árboles 64x64
    for i in 0..4 {
        let x = 16 + i * 70;
        draw_box(&mut buf, w, x - 1, 91, 66, 66, cell_border, cell_bg);
        blit_into(&mut buf, w, h, &atlas.sea[i], x, 92);

        let x2 = 16 + (i + 4) * 70;
        draw_box(&mut buf, w, x2 - 1, 91, 66, 66, cell_border, cell_bg);
        blit_into(&mut buf, w, h, &atlas.trees[i], x2, 92);
    }

    // Fila 3: 2 Refugio (64x64) + 3 Arbustos (48x48) + 3 Recursos (48x48)
    for (i, sp) in atlas.refuge.iter().enumerate().take(2) {
        let x = 16 + i * 70;
        draw_box(&mut buf, w, x - 1, 167, 66, 66, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, x, 168);
    }
    for i in 0..3 {
        let x = 162 + i * 56;
        draw_box(&mut buf, w, x - 1, 175, 50, 50, cell_border, cell_bg);
        blit_into(&mut buf, w, h, &atlas.shrubs[i], x, 176);

        let x2 = 342 + i * 56;
        draw_box(&mut buf, w, x2 - 1, 175, 50, 50, cell_border, cell_bg);
        blit_into(&mut buf, w, h, &atlas.resources[i], x2, 176);
    }

    // Fila 4: Herramientas 48x48 (Pala, Pico, Espada, Hacha, Azada, Cincel) + Palos + Maderas de biomas
    for (i, sp) in atlas.tools.iter().enumerate().take(5) {
        let x = 16 + i * 62;
        draw_box(&mut buf, w, x - 1, 245, 50, 50, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, x, 246);
    }
    draw_box(&mut buf, w, 331, 245, 50, 50, cell_border, cell_bg);
    blit_into(&mut buf, w, h, &atlas.stick_item, 332, 246);
    for (m, sp) in atlas.wood_items.iter().enumerate().take(4).skip(1) {
        let mx = 332 + m * 56;
        draw_box(&mut buf, w, mx - 1, 245, 50, 50, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, mx, 246);
    }

    // Filas 5 y 6: Colonos Humanos Procedurales 48x48 con herramientas y carga en mano
    let anims = [
        (ColonistAnim::Idle, 0, 0, ToolKind::Shovel),
        (ColonistAnim::Idle, 3, 0, ToolKind::Sword),
        (ColonistAnim::Walk, 0, 1, ToolKind::Axe),
        (ColonistAnim::Walk, 2, 1, ToolKind::Pickaxe),
        (ColonistAnim::Work, 1, 1, ToolKind::Hoe),
        (ColonistAnim::Work, 2, 1, ToolKind::Chisel),
        (ColonistAnim::Carry, 0, 0, ToolKind::None),
        (ColonistAnim::Carry, 2, 1, ToolKind::None),
        (ColonistAnim::Swim, 0, 0, ToolKind::None),
        (ColonistAnim::Swim, 2, 1, ToolKind::None),
    ];

    for c_idx in 0..2 {
        let app = ColonistAppearance::from_seed(seed.wrapping_add((c_idx as u64 + 1) * 7919));
        let y = 312 + c_idx * 64;
        for (a_idx, &(anim, frame, facing, tool)) in anims.iter().enumerate() {
            let x = 16 + a_idx * 56;
            draw_box(&mut buf, w, x - 1, y - 1, 50, 50, cell_border, cell_bg);
            let carry = ((c_idx * 3 + a_idx) % 27) as u8;
            let sp = generate_colonist_frame(&app, anim, frame, facing, carry, tool);
            blit_into(&mut buf, w, h, &sp, x, y);
        }
    }

    // Fila 7: Paredes de troncos conectadas (tramo E-O continuo + esquina + unión + pilar)
    let wall_masks = [2usize, 10, 8, 6, 12, 5, 15, 0];
    for (wi, &mask) in wall_masks.iter().enumerate() {
        let x = 16 + wi * 70;
        if wi >= 3 {
            draw_box(&mut buf, w, x - 1, 459, 66, 66, cell_border, cell_bg);
        } else {
            draw_box(&mut buf, w, x - 1, 459, 72, 66, cell_border, cell_bg);
        }
        blit_into(&mut buf, w, h, &atlas.wall_wood[mask], x, 460);
    }

    // Fila 8: Carpintería 64x64 (Mesa, Suelo de tablones, Puerta) + 5 ítems artesanales 48x48
    let structs_row8 = [
        &atlas.carpenter_bench[1],
        &atlas.wood_floor,
        &atlas.wood_door_h,
    ];
    for (si, sp) in structs_row8.iter().enumerate() {
        let x = 16 + si * 72;
        draw_box(&mut buf, w, x - 1, 539, 66, 66, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, x, 540);
    }
    let craft_items = [
        &atlas.plank_item,
        &atlas.cup_item,
        &atlas.bucket_item,
        &atlas.door_item,
        &atlas.barrel_item,
    ];
    for (ci, sp) in craft_items.iter().enumerate() {
        let x = 246 + ci * 64;
        draw_box(&mut buf, w, x - 1, 547, 50, 50, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, x, 548);
    }

    // Fila 9: Arena costera (64x64) + Cultivos (48x48) + Semillas (48x48)
    draw_box(&mut buf, w, 15, 619, 66, 66, cell_border, cell_bg);
    blit_into(&mut buf, w, h, &atlas.earth[4], 16, 620);
    let farm_items = [
        &atlas.crop_items[0],
        &atlas.crop_items[1],
        &atlas.seed_items[0],
        &atlas.seed_items[1],
    ];
    for (fi, sp) in farm_items.iter().enumerate() {
        let x = 98 + fi * 64;
        draw_box(&mut buf, w, x - 1, 627, 50, 50, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, x, 628);
    }

    // Fila 10: Cantería y carbón (Mesa de Cantero, Horno, Estatua 64x64 + Carbón, Mena Carbón, Cincel, Ladrillos 48x48)
    let mason_structs = [
        &atlas.mason_bench[1],
        &atlas.furnace[1],
        &atlas.statue[1],
    ];
    for (mi, sp) in mason_structs.iter().enumerate() {
        let x = 16 + mi * 72;
        draw_box(&mut buf, w, x - 1, 695, 66, 66, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, x, 696);
    }
    let mason_items = [
        &atlas.ores[0],
        &atlas.coal_item,
        &atlas.tools[5],
        &atlas.stone_brick_item,
        &atlas.furnace_item,
    ];
    for (ii, sp) in mason_items.iter().enumerate() {
        let x = 246 + ii * 64;
        draw_box(&mut buf, w, x - 1, 703, 50, 50, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, x, 704);
    }

    // Fila 11: Reforestación (Brote 48x48 + 3 etapas de crecimiento Pequeño -> Mediano -> Grande para Roble y Pino)
    draw_box(&mut buf, w, 15, 779, 50, 50, cell_border, cell_bg);
    blit_into(&mut buf, w, h, &atlas.tree_sapling_item, 16, 780);
    let tree_stages = [
        &atlas.trees_small[0],
        &atlas.trees_medium[0],
        &atlas.trees[0],
        &atlas.trees_small[1],
        &atlas.trees_medium[1],
        &atlas.trees[1],
    ];
    for (ti, sp) in tree_stages.iter().enumerate() {
        let x = 84 + ti * 72;
        draw_box(&mut buf, w, x - 1, 771, 66, 66, cell_border, cell_bg);
        blit_into(&mut buf, w, h, sp, x, 772);
    }

    encode_rgba_png(w as u32, h as u32, &buf)
}

/// Genera una vista previa .PNG rápida para una combinación (semilla, tamaño, guía de terreno)
/// antes de fundar la colonia.
pub fn preview_world_map_png(seed: u64, size_code: u8, biome_guide: u8) -> Vec<u8> {
    let preview_world = World::new_with_guided_config(
        seed,
        size_code,
        biome_guide,
        "Vista Previa".to_string(),
        64,
        64,
    );
    export_world_map_png(&preview_world)
}

/// Renderiza una vista cenital .PNG de la semilla y tamaño actual del mundo
pub fn export_world_map_png(world: &World) -> Vec<u8> {
    let gw = world.grid_w;
    let gh = world.grid_h;
    let scale = if gw >= 80 { 4usize } else if gw >= 60 { 5usize } else { 6usize };
    let w = gw * scale;
    let h = gh * scale;
    let mut buf = vec![0u8; w * h * 4];

    for gy in 0..gh {
        for gx in 0..gw {
            let idx_cell = gy * gw + gx;
            let c = world.tiles[idx_cell];
            let mut col = match c.kind {
                TileKind::Sea => {
                    if c.variant % 2 == 1 {
                        rgba(38, 94, 104, 255)
                    } else {
                        rgba(24, 64, 76, 255)
                    }
                }
                TileKind::River => rgba(44, 148, 176, 255),
                TileKind::Earth if c.variant == 4 => rgba(210, 186, 134, 255),
                TileKind::Earth => match c.biome {
                    TileBiome::OakForest => rgba(88, 126, 58, 255),
                    TileBiome::PineTaiga => rgba(64, 102, 74, 255),
                    TileBiome::WillowSwamp => rgba(72, 106, 68, 255),
                    TileBiome::PalmCoast => rgba(132, 114, 72, 255),
                    _ => rgba(92, 116, 62, 255),
                },
                TileKind::Stone => rgba(112, 120, 124, 255),
            };
            match world.floors[idx_cell].state {
                FloorState::WoodPlankBlueprint => col = rgba(164, 146, 102, 255),
                FloorState::WoodPlank => col = rgba(168, 118, 68, 255),
                FloorState::None => {}
            }
            if world.storage_zones[idx_cell] {
                col = rgba(212, 166, 72, 255);
            } else if world.farm_plots[idx_cell].active {
                col = match world.farm_plots[idx_cell].crop {
                    CropKind::Potato => rgba(132, 178, 72, 255),
                    CropKind::Carrot => rgba(224, 134, 52, 255),
                };
            } else if world
                .sapling_plots
                .get(idx_cell)
                .is_some_and(|s| s.active)
            {
                col = rgba(102, 184, 86, 255);
            }
            match world.walls[idx_cell].state {
                WallState::WoodBlueprint | WallState::DoorBlueprint => col = rgba(126, 178, 214, 255),
                WallState::WoodWall => col = rgba(138, 92, 54, 255),
                WallState::WoodDoor => col = rgba(210, 154, 78, 255),
                WallState::None => {}
            }
            if let Some(sc) = world.structures.get(idx_cell) {
                match sc.state {
                    StructureState::FurnaceBlueprint | StructureState::StatueBlueprint => {
                        col = rgba(140, 186, 218, 255);
                    }
                    StructureState::Furnace => col = rgba(224, 108, 48, 255),
                    StructureState::Statue => col = rgba(218, 222, 228, 255),
                    StructureState::None => {}
                }
            }
            if let Some(b) = world.benches.iter().find(|b| b.gx == gx && b.gy == gy) {
                col = match b.kind {
                    BenchKind::Carpenter => rgba(235, 198, 112, 255),
                    BenchKind::Mason => rgba(182, 192, 206, 255),
                };
            }
            for py in 0..scale {
                for px in 0..scale {
                    let idx = ((gy * scale + py) * w + (gx * scale + px)) * 4;
                    buf[idx] = col[0];
                    buf[idx + 1] = col[1];
                    buf[idx + 2] = col[2];
                    buf[idx + 3] = 255;
                }
            }
        }
    }

    // Dibujar refugio central
    let rx = ((world.refuge_x / TILE_SIZE as f32) * scale as f32) as usize;
    let ry = ((world.refuge_y / TILE_SIZE as f32) * scale as f32) as usize;
    for dy in 0..4 {
        for dx in 0..4 {
            let x = (rx + dx).min(w - 1);
            let y = (ry + dy).min(h - 1);
            let idx = (y * w + x) * 4;
            buf[idx] = 248;
            buf[idx + 1] = 178;
            buf[idx + 2] = 68;
            buf[idx + 3] = 255;
        }
    }

    encode_rgba_png(w as u32, h as u32, &buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_export_produces_valid_png_signature() {
        let atlas = PixelAtlas::generate(9001);
        let bytes = export_atlas_png(9001, &atlas);
        assert!(bytes.len() > 256);
        assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);

        let preview = preview_world_map_png(9001, 0, 2);
        assert!(preview.len() > 128);
        assert_eq!(&preview[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }
}
