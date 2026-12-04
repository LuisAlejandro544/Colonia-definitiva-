// lib.rs — Punto de entrada WebAssembly (Rust 1.100.1 + Lua 5.5.1) expuesto a React mediante wasm-bindgen.
// Coordina los submódulos del motor y expone `ColonyEngine` para simulación, cámara, zonas y exportación PNG.

mod hud_snapshot;
pub mod lua_vm;
pub mod noise;
pub mod pixel_art;
pub mod png_export;
pub mod wasm_runtime;
pub mod world;

use wasm_bindgen::prelude::*;

use crate::hud_snapshot::build_hud_json;
use crate::lua_vm::{LuaVm, DEFAULT_COLONY_LUA};
use crate::png_export::{export_atlas_png, export_world_map_png, preview_world_map_png};
use crate::world::{
    CropKind, DragPreviewState, FloorState, StructureState, WallState, World, TILE_SIZE,
};

/// Genera una previsualización PNG rápida del mundo sin instanciar aún la partida.
#[wasm_bindgen]
pub fn preview_world_png(seed: u32, size_code: u8, biome_guide: u8) -> Vec<u8> {
    preview_world_map_png(seed as u64, size_code, biome_guide)
}

/// Fachada pública del motor compilado a WebAssembly e invocada desde React.
#[wasm_bindgen]
pub struct ColonyEngine {
    world: World,
    lua: LuaVm,
    ai_accum: f32,
}

#[wasm_bindgen]
impl ColonyEngine {
    /// Inicializa un nuevo motor de colonia con semilla y resolución de framebuffer dadas.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: u32, width: usize, height: usize) -> ColonyEngine {
        let mut world = World::new(seed as u64, width, height);
        let mut lua = LuaVm::new();
        let _ = lua.load_script(&mut world, DEFAULT_COLONY_LUA);
        lua.call_tick(&mut world, 0.016, 0);
        ColonyEngine {
            world,
            lua,
            ai_accum: 0.0,
        }
    }

    /// Redimensiona el framebuffer interno del renderizador por software.
    pub fn resize(&mut self, width: usize, height: usize) {
        self.world.resize_framebuffer(width, height);
    }

    /// Crea una nueva colonia con nombre, tamaño de mapa (0..=3) y semilla aleatoria.
    pub fn setup_colony(&mut self, seed: u32, size_code: u8, colony_name: &str) {
        self.setup_colony_guided(seed, size_code, 0, colony_name);
    }

    /// Crea una nueva colonia permitiendo una guía opcional de bioma/terreno (0=Auto, 1..=6).
    pub fn setup_colony_guided(
        &mut self,
        seed: u32,
        size_code: u8,
        biome_guide: u8,
        colony_name: &str,
    ) {
        self.world.regenerate_with_guided_config(
            seed as u64,
            size_code,
            biome_guide,
            colony_name.to_string(),
        );
        self.lua.call_init(&mut self.world);
        self.lua.call_tick(&mut self.world, 0.016, 0);
    }

    /// Genera una miniatura .PNG para la pantalla de creación de partida.
    pub fn export_preview_png(&self, seed: u32, size_code: u8, biome_guide: u8) -> Vec<u8> {
        preview_world_map_png(seed as u64, size_code, biome_guide)
    }

    /// Regenera el mundo manteniendo tamaño y nombre de colonia con nueva semilla.
    pub fn regenerate_seed(&mut self, seed: u32) {
        self.world.regenerate(seed as u64);
        self.lua.call_init(&mut self.world);
        self.lua.call_tick(&mut self.world, 0.016, 0);
    }

    /// Avanza la simulación física y ejecuta la IA Lua 5.5.1 cada 0.25s simulados.
    pub fn step(&mut self, dt: f32) {
        self.world.step_simulation(dt);
        self.ai_accum += dt;
        if self.ai_accum >= 0.25 {
            self.ai_accum = 0.0;
            let tc = self.world.tick_count;
            self.lua.call_tick(&mut self.world, 0.25, tc);
        }
    }

    /// Renderiza el cuadro actual y devuelve una vista directa al framebuffer RGBA.
    pub fn render_frame(&mut self) -> js_sys::Uint8ClampedArray {
        self.world.render_to_buffer();
        unsafe { js_sys::Uint8ClampedArray::view(&self.world.framebuffer) }
    }

    /// Desplaza la cámara dentro de los límites válidos del mapa.
    pub fn pan_camera(&mut self, dx: f32, dy: f32) {
        let max_w = (self.world.grid_w as f32) * TILE_SIZE as f32;
        let max_h = (self.world.grid_h as f32) * TILE_SIZE as f32;
        self.world.cam_x = (self.world.cam_x + dx / self.world.zoom).clamp(120.0, max_w - 120.0);
        self.world.cam_y = (self.world.cam_y + dy / self.world.zoom).clamp(120.0, max_h - 120.0);
    }

    /// Centra la cámara en coordenadas absolutas del mundo.
    pub fn set_camera(&mut self, x: f32, y: f32) {
        self.world.cam_x = x;
        self.world.cam_y = y;
    }

    /// Ajusta el nivel de zoom acotado al rango pixel-perfect soportado.
    pub fn set_zoom(&mut self, z: f32) {
        self.world.zoom = z.clamp(0.65, 2.2);
    }

    pub fn get_zoom(&self) -> f32 {
        self.world.zoom
    }

    /// Convierte coordenadas de pantalla `(sx, sy)` a coordenadas del mundo.
    fn screen_to_world(&self, sx: f32, sy: f32) -> (f32, f32) {
        let zoom = self.world.zoom.clamp(0.65, 2.2);
        let wx = self.world.cam_x + (sx - self.world.fb_w as f32 * 0.5) / zoom;
        let wy = self.world.cam_y + (sy - self.world.fb_h as f32 * 0.5) / zoom;
        (wx, wy)
    }

    /// Devuelve el índice de loseta X bajo las coordenadas de pantalla.
    pub fn screen_to_tile_x(&self, sx: f32, sy: f32) -> i32 {
        let (wx, _) = self.screen_to_world(sx, sy);
        ((wx / TILE_SIZE as f32).floor() as i32).clamp(0, self.world.grid_w as i32 - 1)
    }

    /// Devuelve el índice de loseta Y bajo las coordenadas de pantalla.
    pub fn screen_to_tile_y(&self, sx: f32, sy: f32) -> i32 {
        let (_, wy) = self.screen_to_world(sx, sy);
        ((wy / TILE_SIZE as f32).floor() as i32).clamp(0, self.world.grid_h as i32 - 1)
    }

    /// Actualiza o cancela la previsualización de arrastre estilo RimWorld en el motor.
    pub fn set_drag_preview(
        &mut self,
        active: bool,
        tool_code: u8,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
    ) {
        if !active || tool_code == 0 {
            self.world.drag_preview = DragPreviewState::default();
            return;
        }
        let max_x = self.world.grid_w.saturating_sub(1) as i32;
        let max_y = self.world.grid_h.saturating_sub(1) as i32;
        self.world.drag_preview = DragPreviewState {
            active: true,
            tool_code,
            start_gx: x0.clamp(0, max_x) as usize,
            start_gy: y0.clamp(0, max_y) as usize,
            end_gx: x1.clamp(0, max_x) as usize,
            end_gy: y1.clamp(0, max_y) as usize,
        };
    }

    /// Ejecuta la construcción/designación al soltar el arrastre (línea ortogonal, caja o loseta única).
    pub fn commit_drag_brush(
        &mut self,
        tool_code: u8,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        crop_code: u8,
    ) -> bool {
        self.world.drag_preview = DragPreviewState::default();
        let max_x = self.world.grid_w.saturating_sub(1) as i32;
        let max_y = self.world.grid_h.saturating_sub(1) as i32;
        let ux0 = x0.clamp(0, max_x) as usize;
        let uy0 = y0.clamp(0, max_y) as usize;
        let ux1 = x1.clamp(0, max_x) as usize;
        let uy1 = y1.clamp(0, max_y) as usize;
        match tool_code {
            6 | 7 => self.world.apply_brush_line_tiles(tool_code, ux0, uy0, ux1, uy1),
            1..=5 | 8 | 13 | 14 => self
                .world
                .apply_brush_rect_tiles(tool_code, ux0, uy0, ux1, uy1, crop_code),
            9 => {
                if let Some(bid) = self.world.set_carpenter_bench_tile(ux1, uy1) {
                    self.clear_selection();
                    self.world.selected_bench_id = Some(bid);
                    true
                } else {
                    false
                }
            }
            10 => {
                if let Some(bid) = self.world.set_mason_bench_tile(ux1, uy1) {
                    self.clear_selection();
                    self.world.selected_bench_id = Some(bid);
                    true
                } else {
                    false
                }
            }
            11 => self.world.set_structure_blueprint_tile(ux1, uy1, false),
            12 => self.world.set_structure_blueprint_tile(ux1, uy1, true),
            _ => false,
        }
    }

    /// Marca o elimina una celda de Zona de Almacenamiento bajo la posición en pantalla.
    pub fn set_storage_zone_screen(&mut self, sx: f32, sy: f32, active: bool) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        let mut changed = false;
        if !active {
            if self.world.designate_at_world(wx, wy, 0) {
                changed = true;
            }
            if gx >= 0 && gy >= 0 && self.world.erase_tile_layers(gx as usize, gy as usize) {
                changed = true;
            }
            return changed;
        }
        if gx >= 0 && gy >= 0 && self.world.set_storage_zone_tile(gx as usize, gy as usize, true) {
            changed = true;
        }
        changed
    }

    /// Coloca un plano de pared de madera bajo la posición en pantalla.
    pub fn designate_wall_screen(&mut self, sx: f32, sy: f32) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0 && gy >= 0 {
            self.world.set_wall_blueprint_tile(gx as usize, gy as usize)
        } else {
            false
        }
    }

    /// Coloca un plano de puerta de madera transitable bajo la posición en pantalla.
    pub fn designate_door_screen(&mut self, sx: f32, sy: f32) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0 && gy >= 0 {
            self.world.set_door_blueprint_tile(gx as usize, gy as usize)
        } else {
            false
        }
    }

    /// Coloca un plano de suelo de tablones de madera bajo la posición en pantalla.
    pub fn designate_floor_screen(&mut self, sx: f32, sy: f32) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0 && gy >= 0 {
            self.world.set_floor_blueprint_tile(gx as usize, gy as usize)
        } else {
            false
        }
    }

    /// Coloca un plano de Mesa del Carpintero bajo la posición en pantalla.
    pub fn designate_carpenter_bench_screen(&mut self, sx: f32, sy: f32) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0
            && gy >= 0
            && let Some(bid) = self
                .world
                .set_carpenter_bench_tile(gx as usize, gy as usize)
        {
            self.world.selected_bench_id = Some(bid);
            self.world.selected_colonist_id = None;
            self.world.selected_farm_tile = None;
            return true;
        }
        false
    }

    /// Coloca un plano de Mesa de Cantero bajo la posición en pantalla.
    pub fn designate_mason_bench_screen(&mut self, sx: f32, sy: f32) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0
            && gy >= 0
            && let Some(bid) = self
                .world
                .set_mason_bench_tile(gx as usize, gy as usize)
        {
            self.world.selected_bench_id = Some(bid);
            self.world.selected_colonist_id = None;
            self.world.selected_farm_tile = None;
            return true;
        }
        false
    }

    /// Coloca un plano de Horno de piedra (`is_statue=false`) o Estatua tallada (`is_statue=true`).
    pub fn designate_structure_screen(&mut self, sx: f32, sy: f32, is_statue: bool) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0 && gy >= 0 {
            self.world
                .set_structure_blueprint_tile(gx as usize, gy as usize, is_statue)
        } else {
            false
        }
    }

    /// Marca una parcela de tierra para plantar un brote de árbol (`species >= 4` infiere del bioma).
    pub fn set_sapling_zone_screen(&mut self, sx: f32, sy: f32, species: u8) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0 && gy >= 0 {
            self.world
                .set_sapling_zone_tile(gx as usize, gy as usize, species)
        } else {
            false
        }
    }

    /// Cambia la receta activa de una Mesa del Carpintero o Cantero.
    pub fn set_bench_recipe(&mut self, bench_id: u32, recipe_code: u8) -> bool {
        self.world.set_bench_recipe(bench_id, recipe_code)
    }

    /// Añade o resta encargos manuales a una Mesa artesanal.
    pub fn queue_bench_order(&mut self, bench_id: u32, delta: i32) -> bool {
        self.world.queue_bench_order(bench_id, delta)
    }

    /// Alterna fabricación automática continua en una Mesa artesanal.
    pub fn toggle_bench_auto(&mut self, bench_id: u32) -> bool {
        self.world.toggle_bench_auto(bench_id)
    }

    /// Ajusta la orientación previa (0=Sur, 1=Este, 2=Norte, 3=Oeste) al emplazar mesas nuevas.
    pub fn set_bench_rotation_preview(&mut self, rot: u8) {
        self.world.set_bench_placement_rotation(rot);
    }

    /// Devuelve la orientación actual de previsualización (0..=3) para mesas nuevas.
    pub fn get_bench_rotation_preview(&self) -> u8 {
        self.world.bench_placement_rotation % 4
    }

    /// Rota 90° en sentido horario una mesa artesanal (plano o construida) existente.
    pub fn rotate_bench(&mut self, bench_id: u32) -> bool {
        self.world.rotate_bench(bench_id)
    }

    /// Exporta el estado completo del mundo y su script Lua activo para almacenamiento en OPFS.
    pub fn export_save_data(&self) -> String {
        self.world.export_save_data(&self.lua.script_source)
    }

    /// Restaura el mundo y su IA Lua desde datos previamente exportados para OPFS.
    pub fn import_save_data(&mut self, raw: &str) -> bool {
        let Some((loaded, saved_lua)) =
            World::import_save_data(raw, self.world.fb_w, self.world.fb_h)
        else {
            return false;
        };
        self.world = loaded;
        if let Some(src) = saved_lua {
            let _ = self.lua.load_script(&mut self.world, &src);
        }
        true
    }

    /// Marca o actualiza una parcela de cultivo (`crop_code`: 0=Papas, 1=Zanahorias) bajo el puntero.
    pub fn set_farm_zone_screen(&mut self, sx: f32, sy: f32, crop_code: u8) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0 && gy >= 0 {
            self.world
                .set_farm_zone_tile(gx as usize, gy as usize, CropKind::from_u8(crop_code))
        } else {
            false
        }
    }

    /// Cambia el cultivo seleccionado de una parcela o toda su zona conectada.
    pub fn set_farm_zone_crop(
        &mut self,
        tile_idx: usize,
        crop_code: u8,
        apply_connected: bool,
    ) -> bool {
        self.world
            .set_farm_zone_crop(tile_idx, CropKind::from_u8(crop_code), apply_connected)
    }

    /// Designa tala (mode=1), minado de menas (mode=2), corte de arbustos (mode=3) o desmarca (mode=0).
    pub fn designate_work_screen(&mut self, sx: f32, sy: f32, mode: u8) -> bool {
        let (wx, wy) = self.screen_to_world(sx, sy);
        self.world.designate_at_world(wx, wy, mode)
    }

    /// Genera una zona de almacenamiento aleatoria sobre terreno firme.
    pub fn place_random_storage_zone(&mut self) -> bool {
        self.world.place_random_storage_zone()
    }

    /// Activa o desactiva una profesión en un colono (máximo 5 profesiones).
    pub fn toggle_colonist_profession(&mut self, colonist_id: u32, prof_code: u8) -> bool {
        self.world.toggle_colonist_profession(colonist_id, prof_code)
    }

    /// Cambia el criterio de elección del Líder (0=Fuerte, 1=Carismático, 2=Resistente).
    pub fn set_leader_criterion(&mut self, criterion_code: u8) -> bool {
        self.world.set_leader_criterion(criterion_code)
    }

    /// Selecciona manualmente el nodo activo en el Árbol de Enfoque.
    pub fn set_focus_target(&mut self, node_id: u8) -> bool {
        self.world.set_focus_target(node_id)
    }

    /// Alterna el progreso automático del Árbol de Enfoque.
    pub fn toggle_focus_auto(&mut self) -> bool {
        self.world.toggle_focus_auto()
    }

    /// Cierra la selección actual de colono/objeto/cultivo/mesa/muro/suelo/estructura.
    pub fn clear_selection(&mut self) {
        self.world.selected_colonist_id = None;
        self.world.selected_prop_id = None;
        self.world.selected_item_id = None;
        self.world.selected_farm_tile = None;
        self.world.selected_bench_id = None;
        self.world.selected_wall_tile = None;
        self.world.selected_floor_tile = None;
        self.world.selected_structure_tile = None;
    }

    /// Inspecciona colonos, mesas, objetos del piso, estructuras, muros/puertas, props, cultivos o suelos al hacer clic.
    pub fn click_screen(&mut self, sx: f32, sy: f32) {
        let (wx, wy) = self.screen_to_world(sx, sy);

        let mut hit_col: Option<(u32, f32)> = None;
        for c in &self.world.colonists {
            let d = ((c.x - wx).powi(2) + (c.y - 12.0 - wy).powi(2)).sqrt();
            if d < 26.0 && hit_col.is_none_or(|(_, bd)| d < bd) {
                hit_col = Some((c.id, d));
            }
        }
        if let Some((cid, _)) = hit_col {
            self.clear_selection();
            self.world.selected_colonist_id = Some(cid);
            return;
        }

        // Mesas del Carpintero / Cantero
        let mut hit_bench: Option<(u32, f32)> = None;
        for b in &self.world.benches {
            let d = ((b.x - wx).powi(2) + (b.y - wy).powi(2)).sqrt();
            if d < 32.0 && hit_bench.is_none_or(|(_, bd)| d < bd) {
                hit_bench = Some((b.id, d));
            }
        }
        if let Some((bid, _)) = hit_bench {
            self.clear_selection();
            self.world.selected_bench_id = Some(bid);
            return;
        }

        // Objetos físicos en el piso o almacén
        let mut hit_item: Option<(u32, f32)> = None;
        for it in &self.world.floor_items {
            let d = ((it.x - wx).powi(2) + (it.y - 10.0 - wy).powi(2)).sqrt();
            if d < 24.0 && hit_item.is_none_or(|(_, bd)| d < bd) {
                hit_item = Some((it.id, d));
            }
        }
        if let Some((iid, _)) = hit_item {
            self.clear_selection();
            self.world.selected_item_id = Some(iid);
            return;
        }

        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        let tile_idx = if gx >= 0
            && gy >= 0
            && (gx as usize) < self.world.grid_w
            && (gy as usize) < self.world.grid_h
        {
            Some(gy as usize * self.world.grid_w + gx as usize)
        } else {
            None
        };

        if let Some(idx) = tile_idx {
            if self.world.structures[idx].state != StructureState::None {
                self.clear_selection();
                self.world.selected_structure_tile = Some(idx);
                return;
            }
            if self.world.walls[idx].state != WallState::None {
                self.clear_selection();
                self.world.selected_wall_tile = Some(idx);
                return;
            }
        }

        let mut hit_prop: Option<(u32, f32)> = None;
        for p in &self.world.props {
            let d = ((p.x - wx).powi(2) + (p.y - 14.0 - wy).powi(2)).sqrt();
            if d < 32.0 && hit_prop.is_none_or(|(_, bd)| d < bd) {
                hit_prop = Some((p.id, d));
            }
        }
        if let Some((pid, _)) = hit_prop {
            self.clear_selection();
            self.world.selected_prop_id = Some(pid);
            return;
        }

        if let Some(idx) = tile_idx {
            if self.world.farm_plots[idx].active {
                self.clear_selection();
                self.world.selected_farm_tile = Some(idx);
                return;
            }
            if self.world.floors[idx].state != FloorState::None {
                self.clear_selection();
                self.world.selected_floor_tile = Some(idx);
                return;
            }
        }

        self.clear_selection();
    }

    /// Selecciona un colono por su ID y centra la cámara en su posición actual.
    pub fn select_colonist(&mut self, id: u32) {
        if let Some(c) = self.world.colonists.iter().find(|c| c.id == id) {
            self.world.selected_colonist_id = Some(id);
            self.world.selected_bench_id = None;
            self.world.cam_x = c.x;
            self.world.cam_y = c.y;
        }
    }

    /// Compila y activa un nuevo script Lua 5.5.1 sobre el mundo en ejecución.
    pub fn eval_lua(&mut self, script: &str) -> String {
        match self.lua.load_script(&mut self.world, script) {
            Ok(()) => "OK".to_string(),
            Err(e) => e,
        }
    }

    pub fn get_lua_source(&self) -> String {
        self.lua.script_source.clone()
    }

    pub fn get_lua_version(&self) -> String {
        self.lua.version()
    }

    pub fn get_rust_version(&self) -> String {
        "Rust 1.100.1".to_string()
    }

    /// Exporta la hoja de sprites Atlas en formato PNG válido desde Rust.
    pub fn export_atlas_png(&self) -> Vec<u8> {
        export_atlas_png(self.world.seed, &self.world.atlas)
    }

    /// Exporta la vista cenital del mapa actual en formato PNG válido desde Rust.
    pub fn export_world_png(&self) -> Vec<u8> {
        export_world_map_png(&self.world)
    }

    /// Devuelve la instantánea JSON del estado actual para el HUD React.
    pub fn get_hud_json(&self) -> String {
        build_hud_json(&self.world, &self.lua)
    }
}
