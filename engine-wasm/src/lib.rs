// lib.rs — Punto de entrada WebAssembly (Rust 1.100.1 + Lua 5.5.1) expuesto a React mediante wasm-bindgen.
// Provee soporte de memoria/libm/excepciones para Lua y la API de colonia autónoma, zonas y herramientas.

pub mod lua_vm;
pub mod noise;
pub mod pixel_art;
pub mod png_export;
pub mod world;

use std::alloc::{alloc, dealloc, realloc, Layout};
use std::os::raw::c_void;
use wasm_bindgen::prelude::*;

use crate::lua_vm::{push_lua_log, LuaVm, DEFAULT_COLONY_LUA};
use crate::pixel_art::ColonistAnim;
use crate::png_export::{export_atlas_png, export_world_map_png};
use crate::world::{
    map_dimensions_for_code, ColonistIntent, CropKind, ProfessionEntry, World, TILE_SIZE,
};

/* ==================== SOPORTE LIBC / TRAMPOLÍN PARA LUA 5.5.1 EN WASM32 ==================== */

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(inline_js = "
export function wasm_lua_try_js(f, l, ud, jmp) {
  try {
    const fn = globalThis.__siltLuaCall;
    if (fn) {
      fn(f, l, ud);
    }
  } catch (e) {
    if (e && e.__luaJmp === jmp) {
      return;
    }
    throw e;
  }
}
export function wasm_lua_throw_js(jmp) {
  throw { __luaJmp: jmp };
}
")]
extern "C" {
    fn wasm_lua_try_js(f: usize, l: usize, ud: usize, jmp: usize);
    fn wasm_lua_throw_js(jmp: usize);
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_lua_try(
    f: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    l: *mut c_void,
    ud: *mut c_void,
    jmp: *mut c_void,
) {
    if let Some(func) = f {
        wasm_lua_try_js(func as usize, l as usize, ud as usize, jmp as usize);
    }
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_lua_throw(jmp: *mut c_void) -> ! {
    wasm_lua_throw_js(jmp as usize);
    unreachable!()
}

#[wasm_bindgen]
pub fn wasm_call_lua_pfunc(f: usize, l: usize, ud: usize) {
    if f != 0 {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            unsafe { std::mem::transmute(f) };
        unsafe { func(l as *mut c_void, ud as *mut c_void) };
    }
}

const ALLOC_HEADER: usize = 16;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_alloc(size: usize) -> *mut u8 {
    let total = size.max(1) + ALLOC_HEADER;
    let layout = Layout::from_size_align(total, 16).unwrap();
    let ptr = unsafe { alloc(layout) };
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    unsafe {
        *(ptr as *mut usize) = total;
        ptr.add(ALLOC_HEADER)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }
    unsafe {
        let base = ptr.sub(ALLOC_HEADER);
        let total = *(base as *const usize);
        let layout = Layout::from_size_align(total, 16).unwrap();
        dealloc(base, layout);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
    if ptr.is_null() {
        return unsafe { rust_alloc(new_size) };
    }
    unsafe {
        let base = ptr.sub(ALLOC_HEADER);
        let old_total = *(base as *const usize);
        let new_total = new_size.max(1) + ALLOC_HEADER;
        let old_layout = Layout::from_size_align(old_total, 16).unwrap();
        let new_base = realloc(base, old_layout, new_total);
        if new_base.is_null() {
            return std::ptr::null_mut();
        }
        *(new_base as *mut usize) = new_total;
        new_base.add(ALLOC_HEADER)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_abort() -> ! {
    panic!("Lua abort en sandbox WASM");
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_lua_log(s: *const u8, len: usize) {
    if s.is_null() || len == 0 {
        return;
    }
    let slice = unsafe { std::slice::from_raw_parts(s, len) };
    let txt = String::from_utf8_lossy(slice).trim().to_string();
    if !txt.is_empty() {
        push_lua_log(txt);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_floor(x: f64) -> f64 { libm::floor(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_ceil(x: f64) -> f64 { libm::ceil(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_trunc(x: f64) -> f64 { libm::trunc(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_round(x: f64) -> f64 { libm::round(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_sqrt(x: f64) -> f64 { libm::sqrt(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_pow(x: f64, y: f64) -> f64 { libm::pow(x, y) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_fmod(x: f64, y: f64) -> f64 { libm::fmod(x, y) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_exp(x: f64) -> f64 { libm::exp(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_ln(x: f64) -> f64 { libm::log(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_log2(x: f64) -> f64 { libm::log2(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_log10(x: f64) -> f64 { libm::log10(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_sin(x: f64) -> f64 { libm::sin(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_cos(x: f64) -> f64 { libm::cos(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_tan(x: f64) -> f64 { libm::tan(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_asin(x: f64) -> f64 { libm::asin(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_acos(x: f64) -> f64 { libm::acos(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_atan(x: f64) -> f64 { libm::atan(x) }
#[unsafe(no_mangle)]
pub extern "C" fn rust_f64_atan2(y: f64, x: f64) -> f64 { libm::atan2(y, x) }

/* ==================== API PRINCIPAL DEL MOTOR EXPORTADA A REACT ==================== */

#[wasm_bindgen]
pub struct ColonyEngine {
    world: World,
    lua: LuaVm,
    ai_accum: f32,
}

#[wasm_bindgen]
impl ColonyEngine {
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

    pub fn resize(&mut self, width: usize, height: usize) {
        self.world.resize_framebuffer(width, height);
    }

    /// Crea una nueva colonia con nombre, tamaño de mapa (0..=3) y semilla aleatoria
    pub fn setup_colony(&mut self, seed: u32, size_code: u8, colony_name: &str) {
        self.world
            .regenerate_with_config(seed as u64, size_code, colony_name.to_string());
        self.lua.call_init(&mut self.world);
        self.lua.call_tick(&mut self.world, 0.016, 0);
    }

    pub fn regenerate_seed(&mut self, seed: u32) {
        self.world.regenerate(seed as u64);
        self.lua.call_init(&mut self.world);
        self.lua.call_tick(&mut self.world, 0.016, 0);
    }

    pub fn step(&mut self, dt: f32) {
        self.world.step_simulation(dt);
        self.ai_accum += dt;
        if self.ai_accum >= 0.25 {
            self.ai_accum = 0.0;
            let tc = self.world.tick_count;
            self.lua.call_tick(&mut self.world, 0.25, tc);
        }
    }

    pub fn render_frame(&mut self) -> js_sys::Uint8ClampedArray {
        self.world.render_to_buffer();
        unsafe { js_sys::Uint8ClampedArray::view(&self.world.framebuffer) }
    }

    pub fn pan_camera(&mut self, dx: f32, dy: f32) {
        let max_w = (self.world.grid_w as f32) * TILE_SIZE as f32;
        let max_h = (self.world.grid_h as f32) * TILE_SIZE as f32;
        self.world.cam_x = (self.world.cam_x + dx / self.world.zoom).clamp(120.0, max_w - 120.0);
        self.world.cam_y = (self.world.cam_y + dy / self.world.zoom).clamp(120.0, max_h - 120.0);
    }

    pub fn set_camera(&mut self, x: f32, y: f32) {
        self.world.cam_x = x;
        self.world.cam_y = y;
    }

    pub fn set_zoom(&mut self, z: f32) {
        self.world.zoom = z.clamp(0.65, 2.2);
    }

    pub fn get_zoom(&self) -> f32 {
        self.world.zoom
    }

    /// Marca o elimina una celda de Zona de Almacenamiento bajo la posición en pantalla
    pub fn set_storage_zone_screen(&mut self, sx: f32, sy: f32, active: bool) -> bool {
        let zoom = self.world.zoom.clamp(0.65, 2.2);
        let wx = self.world.cam_x + (sx - self.world.fb_w as f32 * 0.5) / zoom;
        let wy = self.world.cam_y + (sy - self.world.fb_h as f32 * 0.5) / zoom;
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        let mut changed = false;
        if !active {
            // Al usar el borrador (- Zona), limpia designaciones y capas de zona/pared/cultivo
            if self.world.designate_at_world(wx, wy, 0) {
                changed = true;
            }
            if gx >= 0 && gy >= 0 && self.world.erase_tile_layers(gx as usize, gy as usize) {
                changed = true;
            }
            return changed;
        }
        if gx >= 0 && gy >= 0 {
            if self.world.set_storage_zone_tile(gx as usize, gy as usize, true) {
                changed = true;
            }
        }
        changed
    }

    /// Coloca un plano de pared de madera bajo la posición en pantalla
    pub fn designate_wall_screen(&mut self, sx: f32, sy: f32) -> bool {
        let zoom = self.world.zoom.clamp(0.65, 2.2);
        let wx = self.world.cam_x + (sx - self.world.fb_w as f32 * 0.5) / zoom;
        let wy = self.world.cam_y + (sy - self.world.fb_h as f32 * 0.5) / zoom;
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0 && gy >= 0 {
            self.world.set_wall_blueprint_tile(gx as usize, gy as usize)
        } else {
            false
        }
    }

    /// Marca o actualiza una parcela de cultivo (crop_code: 0=Papas, 1=Zanahorias) bajo el puntero
    pub fn set_farm_zone_screen(&mut self, sx: f32, sy: f32, crop_code: u8) -> bool {
        let zoom = self.world.zoom.clamp(0.65, 2.2);
        let wx = self.world.cam_x + (sx - self.world.fb_w as f32 * 0.5) / zoom;
        let wy = self.world.cam_y + (sy - self.world.fb_h as f32 * 0.5) / zoom;
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0 && gy >= 0 {
            self.world
                .set_farm_zone_tile(gx as usize, gy as usize, CropKind::from_u8(crop_code))
        } else {
            false
        }
    }

    /// Cambia el cultivo seleccionado de una parcela o toda su zona conectada
    pub fn set_farm_zone_crop(
        &mut self,
        tile_idx: usize,
        crop_code: u8,
        apply_connected: bool,
    ) -> bool {
        self.world
            .set_farm_zone_crop(tile_idx, CropKind::from_u8(crop_code), apply_connected)
    }

    /// Designa tala (mode=1), minado de menas (mode=2), corte de arbustos (mode=3) o desmarca (mode=0)
    pub fn designate_work_screen(&mut self, sx: f32, sy: f32, mode: u8) -> bool {
        let zoom = self.world.zoom.clamp(0.65, 2.2);
        let wx = self.world.cam_x + (sx - self.world.fb_w as f32 * 0.5) / zoom;
        let wy = self.world.cam_y + (sy - self.world.fb_h as f32 * 0.5) / zoom;
        self.world.designate_at_world(wx, wy, mode)
    }

    /// Genera una zona de almacenamiento aleatoria sobre terreno firme
    pub fn place_random_storage_zone(&mut self) -> bool {
        self.world.place_random_storage_zone()
    }

    /// Activa o desactiva una profesión en un colono (máximo 5 profesiones)
    pub fn toggle_colonist_profession(&mut self, colonist_id: u32, prof_code: u8) -> bool {
        self.world.toggle_colonist_profession(colonist_id, prof_code)
    }

    /// Cierra la selección actual de colono/objeto/cultivo
    pub fn clear_selection(&mut self) {
        self.world.selected_colonist_id = None;
        self.world.selected_prop_id = None;
        self.world.selected_item_id = None;
        self.world.selected_farm_tile = None;
    }

    /// Inspecciona colonos o zonas de cultivo al hacer clic; si hace clic afuera, cierra inspectores
    pub fn click_screen(&mut self, sx: f32, sy: f32) {
        let zoom = self.world.zoom.clamp(0.65, 2.2);
        let wx = self.world.cam_x + (sx - self.world.fb_w as f32 * 0.5) / zoom;
        let wy = self.world.cam_y + (sy - self.world.fb_h as f32 * 0.5) / zoom;

        let mut hit_col: Option<(u32, f32)> = None;
        for c in &self.world.colonists {
            let d = ((c.x - wx).powi(2) + (c.y - 12.0 - wy).powi(2)).sqrt();
            if d < 26.0 && hit_col.map_or(true, |(_, bd)| d < bd) {
                hit_col = Some((c.id, d));
            }
        }
        if let Some((cid, _)) = hit_col {
            self.world.selected_colonist_id = Some(cid);
            self.world.selected_prop_id = None;
            self.world.selected_item_id = None;
            self.world.selected_farm_tile = None;
            return;
        }

        // Clic fuera de cualquier colono cierra el menú del colono
        self.world.selected_colonist_id = None;

        let mut hit_item: Option<(u32, f32)> = None;
        for it in &self.world.floor_items {
            let d = ((it.x - wx).powi(2) + (it.y - 10.0 - wy).powi(2)).sqrt();
            if d < 24.0 && hit_item.map_or(true, |(_, bd)| d < bd) {
                hit_item = Some((it.id, d));
            }
        }
        if let Some((iid, _)) = hit_item {
            self.world.selected_item_id = Some(iid);
            self.world.selected_prop_id = None;
            self.world.selected_farm_tile = None;
            return;
        }

        let mut hit_prop: Option<(u32, f32)> = None;
        for p in &self.world.props {
            let d = ((p.x - wx).powi(2) + (p.y - 14.0 - wy).powi(2)).sqrt();
            if d < 32.0 && hit_prop.map_or(true, |(_, bd)| d < bd) {
                hit_prop = Some((p.id, d));
            }
        }
        if let Some((pid, _)) = hit_prop {
            self.world.selected_prop_id = Some(pid);
            self.world.selected_item_id = None;
            self.world.selected_farm_tile = None;
            return;
        }

        self.world.selected_prop_id = None;
        self.world.selected_item_id = None;

        // Revisar si el clic cayó en una zona de cultivo para abrir su selector de semilla
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx >= 0
            && gy >= 0
            && (gx as usize) < self.world.grid_w
            && (gy as usize) < self.world.grid_h
        {
            let idx = gy as usize * self.world.grid_w + gx as usize;
            if self.world.farm_plots[idx].active {
                self.world.selected_farm_tile = Some(idx);
                return;
            }
        }
        self.world.selected_farm_tile = None;
    }

    pub fn select_colonist(&mut self, id: u32) {
        if let Some(c) = self.world.colonists.iter().find(|c| c.id == id) {
            self.world.selected_colonist_id = Some(id);
            self.world.cam_x = c.x;
            self.world.cam_y = c.y;
        }
    }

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

    pub fn export_atlas_png(&self) -> Vec<u8> {
        export_atlas_png(self.world.seed, &self.world.atlas)
    }

    pub fn export_world_png(&self) -> Vec<u8> {
        export_world_map_png(&self.world)
    }

    pub fn get_hud_json(&self) -> String {
        let sel = self
            .world
            .selected_colonist_id
            .and_then(|id| self.world.colonists.iter().find(|c| c.id == id));

        let sel_json = if let Some(c) = sel {
            let task_label = match c.intent {
                ColonistIntent::Idle => "Tranquilo",
                ColonistIntent::Wander => "Paseando tranquilo",
                ColonistIntent::GatherWood => "Talando",
                ColonistIntent::GatherStone => "Minando mena",
                ColonistIntent::GatherFood => "Recolectando",
                ColonistIntent::EquipTool => "Recogiendo herramienta",
                ColonistIntent::PickupItem => "Recogiendo del piso",
                ColonistIntent::HaulToStorage => "Llevando al almacén",
                ColonistIntent::Rest => "Descansando",
                ColonistIntent::Sleep => "Durmiendo",
                ColonistIntent::BuildWall => "Construyendo pared",
                ColonistIntent::TendFarm => "Cultivando",
                ColonistIntent::CutShrub => "Cortando arbusto",
            };
            let anim_label = match c.anim {
                ColonistAnim::Idle => "Reposo",
                ColonistAnim::Walk => "Caminando",
                ColonistAnim::Work => "Trabajando",
                ColonistAnim::Carry => "Cargando",
                ColonistAnim::Swim => "Nadando",
                ColonistAnim::Sleep => "Durmiendo",
            };
            let carrying_label = match c.carrying_item {
                Some(k) => format!("\"{}\"", k.label_es()),
                None => "null".to_string(),
            };
            let profs_json = c
                .professions
                .iter()
                .map(|p| {
                    format!(
                        r#"{{"code":{},"name":"{}","level":{},"xp":{},"xpToNext":{}}}"#,
                        p.kind as u8,
                        p.kind.label_es(),
                        p.level,
                        p.xp,
                        ProfessionEntry::xp_to_next(p.level)
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                r#"{{"id":{},"name":"{}","role":"{}","task":"{}","anim":"{}","tool":"{}","energy":{:.2},"carrying":{},"carryingLabel":{},"maxProfessions":5,"professions":[{}]}}"#,
                c.id,
                c.name,
                c.role,
                task_label,
                anim_label,
                c.equipped_tool.label_es(),
                c.energy,
                c.carry_amount,
                carrying_label,
                profs_json
            )
        } else {
            "null".to_string()
        };

        let sel_farm_json = if let Some(idx) = self.world.selected_farm_tile {
            if let Some(fc) = self.world.farm_plots.get(idx).filter(|f| f.active) {
                let zone_cells = self.world.count_connected_farm_cells(idx);
                format!(
                    r#"{{"tileIdx":{},"cropCode":{},"cropName":"{}","stageName":"{}","growthPct":{},"zoneCells":{}}}"#,
                    idx,
                    fc.crop as u8,
                    fc.crop.label_es(),
                    fc.stage.label_es(),
                    (fc.growth * 100.0).round() as i32,
                    zone_cells
                )
            } else {
                "null".to_string()
            }
        } else {
            "null".to_string()
        };

        let logs = self
            .lua
            .take_logs()
            .into_iter()
            .map(|s| format!("\"{}\"", escape_json(&s)))
            .collect::<Vec<_>>()
            .join(",");

        let lua_err = match &self.lua.last_error {
            Some(e) => format!("\"{}\"", escape_json(e)),
            None => "null".to_string(),
        };

        let (_, _, map_size_label) = map_dimensions_for_code(self.world.map_size_code);
        let cname = escape_json(&self.world.colony_name);
        let biome_name = escape_json(self.world.biome.label_es());
        let camera_biome = escape_json(self.world.camera_biome_label());

        format!(
            r#"{{"seed":{},"colonyName":"{}","biomeName":"{}","cameraBiome":"{}","mapSizeCode":{},"mapSizeLabel":"{}","gridW":{},"gridH":{},"wood":{},"woodOak":{},"woodPine":{},"woodWillow":{},"woodPalm":{},"sticks":{},"stone":{},"food":{},"potatoes":{},"carrots":{},"looseItems":{},"storedItems":{},"storageCells":{},"designatedTrees":{},"designatedOres":{},"designatedShrubs":{},"wallBlueprints":{},"builtWalls":{},"farmCells":{},"farmTasks":{},"cycle":{},"timeOfDay":{:.3},"colonists":{},"refugeX":{:.1},"refugeY":{:.1},"camX":{:.1},"camY":{:.1},"zoom":{:.2},"selected":{},"selectedFarm":{},"luaLogs":[{}],"luaError":{}}}"#,
            self.world.seed,
            cname,
            biome_name,
            camera_biome,
            self.world.map_size_code,
            map_size_label,
            self.world.grid_w,
            self.world.grid_h,
            self.world.wood,
            self.world.wood_oak,
            self.world.wood_pine,
            self.world.wood_willow,
            self.world.wood_palm,
            self.world.sticks,
            self.world.stone,
            self.world.food,
            self.world.potatoes,
            self.world.carrots,
            self.world.loose_items_count,
            self.world.stored_items_count,
            self.world.storage_cells_count,
            self.world.designated_trees_count,
            self.world.designated_ores_count,
            self.world.designated_shrubs_count,
            self.world.wall_blueprints_count,
            self.world.built_walls_count,
            self.world.farm_cells_count,
            self.world.farm_tasks_count,
            self.world.cycle,
            self.world.time_of_day,
            self.world.colonists.len(),
            self.world.refuge_x,
            self.world.refuge_y,
            self.world.cam_x,
            self.world.cam_y,
            self.world.zoom,
            sel_json,
            sel_farm_json,
            logs,
            lua_err
        )
    }
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
