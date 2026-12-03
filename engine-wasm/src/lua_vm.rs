// lua_vm.rs — Puente seguro entre Rust 1.100.1 y la máquina virtual real de Lua 5.5.1 (en C).
// Expone la librería global `colony` para que Lua 5.5.1 dirija de forma autónoma
// a los colonos: equipar herramientas (pala, pico, espada, hacha, azada), recoger objetos
// del piso y acarrearlos hacia las zonas de almacenamiento estilo RimWorld.

#![allow(non_snake_case)]
use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

use crate::pixel_art::ToolKind;
use crate::world::{
    tool_compatible_with_intent, ColonistIntent, CropStage, ProfessionKind, PropKind, WallState,
    World, COLONIST_AUTONOMOUS_SEARCH_RADIUS, COLONIST_WANDER_RADIUS, TILE_SIZE, WOOD_WALL_COST,
};

#[repr(C)]
pub struct lua_State {
    _private: [u8; 0],
}

type LuaCFunction = unsafe extern "C" fn(L: *mut lua_State) -> c_int;

const LUA_OK: c_int = 0;
const LUA_TFUNCTION: c_int = 6;

unsafe extern "C" {
    fn luaL_newstate() -> *mut lua_State;
    fn lua_close(L: *mut lua_State);
    fn rust_lua_open_safe_libs(L: *mut lua_State);
    fn rust_lua_version_string() -> *const c_char;
    fn rust_lua_do_pcall(L: *mut lua_State, nargs: c_int, nresults: c_int) -> c_int;
    fn rust_lua_pop(L: *mut lua_State, n: c_int);

    fn luaL_loadbufferx(
        L: *mut lua_State,
        buff: *const c_char,
        sz: usize,
        name: *const c_char,
        mode: *const c_char,
    ) -> c_int;

    fn lua_getglobal(L: *mut lua_State, name: *const c_char) -> c_int;
    fn lua_setglobal(L: *mut lua_State, name: *const c_char);
    fn lua_createtable(L: *mut lua_State, narr: c_int, nrec: c_int);
    fn lua_setfield(L: *mut lua_State, idx: c_int, k: *const c_char);
    fn lua_seti(L: *mut lua_State, idx: c_int, n: i64);

    fn lua_pushnumber(L: *mut lua_State, n: f64);
    fn lua_pushinteger(L: *mut lua_State, n: i64);
    fn lua_pushstring(L: *mut lua_State, s: *const c_char) -> *const c_char;
    fn lua_pushboolean(L: *mut lua_State, b: c_int);
    fn lua_pushcclosure(L: *mut lua_State, f: LuaCFunction, n: c_int);

    fn lua_tonumberx(L: *mut lua_State, idx: c_int, isnum: *mut c_int) -> f64;
    fn lua_tointegerx(L: *mut lua_State, idx: c_int, isnum: *mut c_int) -> i64;
    fn lua_tolstring(L: *mut lua_State, idx: c_int, len: *mut usize) -> *const c_char;
    fn lua_type(L: *mut lua_State, idx: c_int) -> c_int;
    fn lua_settop(L: *mut lua_State, idx: c_int);
}

thread_local! {
    static ACTIVE_WORLD: Cell<*mut World> = const { Cell::new(std::ptr::null_mut()) };
    static LUA_LOGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn push_lua_log(msg: String) {
    LUA_LOGS.with(|logs| {
        let mut b = logs.borrow_mut();
        if b.len() >= 32 {
            b.remove(0);
        }
        b.push(msg);
    });
}

fn with_world<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&mut World) -> R,
{
    let ptr = ACTIVE_WORLD.with(|c| c.get());
    if ptr.is_null() {
        None
    } else {
        Some(f(unsafe { &mut *ptr }))
    }
}

unsafe fn get_str_arg(L: *mut lua_State, idx: c_int) -> String {
    let mut len: usize = 0;
    let p = unsafe { lua_tolstring(L, idx, &mut len) };
    if p.is_null() {
        return String::new();
    }
    let slice = unsafe { std::slice::from_raw_parts(p as *const u8, len) };
    String::from_utf8_lossy(slice).into_owned()
}

unsafe fn set_kv_str(L: *mut lua_State, key: &str, val: &str) {
    let ck = CString::new(key).unwrap();
    let cv = CString::new(val).unwrap_or_else(|_| CString::new("").unwrap());
    unsafe {
        lua_pushstring(L, cv.as_ptr());
        lua_setfield(L, -2, ck.as_ptr());
    }
}

unsafe fn set_kv_num(L: *mut lua_State, key: &str, val: f64) {
    let ck = CString::new(key).unwrap();
    unsafe {
        lua_pushnumber(L, val);
        lua_setfield(L, -2, ck.as_ptr());
    }
}

unsafe fn set_kv_int(L: *mut lua_State, key: &str, val: i64) {
    let ck = CString::new(key).unwrap();
    unsafe {
        lua_pushinteger(L, val);
        lua_setfield(L, -2, ck.as_ptr());
    }
}

unsafe fn set_kv_bool(L: *mut lua_State, key: &str, val: bool) {
    let ck = CString::new(key).unwrap();
    unsafe {
        lua_pushboolean(L, if val { 1 } else { 0 });
        lua_setfield(L, -2, ck.as_ptr());
    }
}

/* ==================== FUNCIONES HOST EXPUESTAS A LUA 5.5.1 ==================== */

unsafe extern "C" fn lua_colony_version(L: *mut lua_State) -> c_int {
    unsafe {
        let v = rust_lua_version_string();
        lua_pushstring(L, v);
    }
    1
}

unsafe extern "C" fn lua_colony_log(L: *mut lua_State) -> c_int {
    let msg = unsafe { get_str_arg(L, 1) };
    push_lua_log(msg);
    0
}

unsafe extern "C" fn lua_colony_get_stats(L: *mut lua_State) -> c_int {
    unsafe { lua_createtable(L, 0, 30) };
    with_world(|w| unsafe {
        let free_walls = w
            .walls
            .iter()
            .filter(|wc| wc.state == WallState::WoodBlueprint && wc.reserved_by.is_none())
            .count() as i64;
        let free_farms = w
            .farm_plots
            .iter()
            .filter(|fc| {
                fc.active
                    && matches!(fc.stage, CropStage::Untilled | CropStage::Mature)
                    && fc.reserved_by.is_none()
            })
            .count() as i64;
        let free_loose = w
            .floor_items
            .iter()
            .filter(|it| !it.in_storage && it.reserved_by.is_none())
            .count() as i64;

        set_kv_int(L, "seed", w.seed as i64);
        set_kv_str(L, "biome", w.camera_biome_label());
        set_kv_int(L, "wood", w.wood as i64);
        set_kv_int(L, "wood_oak", w.wood_oak as i64);
        set_kv_int(L, "wood_pine", w.wood_pine as i64);
        set_kv_int(L, "wood_willow", w.wood_willow as i64);
        set_kv_int(L, "wood_palm", w.wood_palm as i64);
        set_kv_int(L, "sticks", w.sticks as i64);
        set_kv_int(L, "stone", w.stone as i64);
        set_kv_int(L, "food", w.food as i64);
        set_kv_int(L, "potatoes", w.potatoes as i64);
        set_kv_int(L, "carrots", w.carrots as i64);
        set_kv_int(L, "loose_items", w.loose_items_count as i64);
        set_kv_int(L, "free_loose_items", free_loose);
        set_kv_int(L, "stored_items", w.stored_items_count as i64);
        set_kv_int(L, "storage_cells", w.storage_cells_count as i64);
        set_kv_int(L, "designated_trees", w.designated_trees_count as i64);
        set_kv_int(L, "designated_ores", w.designated_ores_count as i64);
        set_kv_int(L, "designated_shrubs", w.designated_shrubs_count as i64);
        set_kv_int(L, "wall_blueprints", w.wall_blueprints_count as i64);
        set_kv_int(L, "free_wall_blueprints", free_walls);
        set_kv_int(L, "built_walls", w.built_walls_count as i64);
        set_kv_int(L, "farm_cells", w.farm_cells_count as i64);
        set_kv_int(L, "farm_tasks", w.farm_tasks_count as i64);
        set_kv_int(L, "free_farm_tasks", free_farms);
        set_kv_int(L, "wood_wall_cost", WOOD_WALL_COST as i64);
        set_kv_int(L, "cycle", w.cycle as i64);
        set_kv_num(L, "time_of_day", w.time_of_day as f64);
        set_kv_int(L, "colonist_count", w.colonists.len() as i64);
    });
    1
}

unsafe extern "C" fn lua_colony_get_colonists(L: *mut lua_State) -> c_int {
    with_world(|w| unsafe {
        lua_createtable(L, w.colonists.len() as c_int, 0);
        for (i, col) in w.colonists.iter().enumerate() {
            lua_createtable(L, 0, 21);
            set_kv_int(L, "id", col.id as i64);
            set_kv_str(L, "name", &col.name);
            set_kv_str(L, "role", &col.role);
            set_kv_num(L, "x", col.x as f64);
            set_kv_num(L, "y", col.y as f64);
            set_kv_num(L, "home_x", col.home_x as f64);
            set_kv_num(L, "home_y", col.home_y as f64);
            set_kv_num(L, "energy", col.energy as f64);
            set_kv_int(L, "carrying", col.carry_amount as i64);
            set_kv_bool(
                L,
                "carrying_wood",
                col.carry_amount > 0 && col.carrying_item.map_or(false, |k| k.is_wood()),
            );
            set_kv_bool(L, "has_lumberjack", col.has_profession(ProfessionKind::Lumberjack));
            set_kv_bool(L, "has_miner", col.has_profession(ProfessionKind::Miner));
            set_kv_bool(L, "has_farmer", col.has_profession(ProfessionKind::Farmer));
            set_kv_bool(L, "has_doctor", col.has_profession(ProfessionKind::Doctor));
            set_kv_bool(L, "has_hauler", col.has_profession(ProfessionKind::Hauler));
            set_kv_bool(L, "has_builder", col.has_profession(ProfessionKind::Builder));
            set_kv_bool(L, "has_cook", col.has_profession(ProfessionKind::Cook));
            let tool_name = match col.equipped_tool {
                ToolKind::None => "none",
                ToolKind::Shovel => "shovel",
                ToolKind::Pickaxe => "pickaxe",
                ToolKind::Sword => "sword",
                ToolKind::Axe => "axe",
                ToolKind::Hoe => "hoe",
            };
            set_kv_str(L, "tool", tool_name);
            set_kv_bool(L, "busy", col.intent != ColonistIntent::Idle);
            let st = match col.intent {
                ColonistIntent::Idle => "idle",
                ColonistIntent::Wander => "wander",
                ColonistIntent::GatherWood => "gather_wood",
                ColonistIntent::GatherStone => "gather_stone",
                ColonistIntent::GatherFood => "gather_food",
                ColonistIntent::EquipTool => "equip_tool",
                ColonistIntent::PickupItem => "pickup_item",
                ColonistIntent::HaulToStorage => "haul_to_storage",
                ColonistIntent::Rest => "rest",
                ColonistIntent::Sleep => "sleep",
                ColonistIntent::BuildWall => "build_wall",
                ColonistIntent::TendFarm => "tend_farm",
                ColonistIntent::CutShrub => "cut_shrub",
            };
            set_kv_str(L, "state", st);
            lua_seti(L, -2, (i + 1) as i64);
        }
    })
    .unwrap_or_else(|| unsafe { lua_createtable(L, 0, 0) });
    1
}

unsafe extern "C" fn lua_colony_find_nearest(L: *mut lua_State) -> c_int {
    let x = unsafe { lua_tonumberx(L, 1, std::ptr::null_mut()) } as f32;
    let y = unsafe { lua_tonumberx(L, 2, std::ptr::null_mut()) } as f32;
    let kind = unsafe { get_str_arg(L, 3) };

    let res = with_world(|w| {
        if kind == "refuge" {
            return Some((1u32, w.refuge_x, w.refuge_y));
        }
        if kind == "storage_slot" {
            return w.find_storage_drop_spot(x, y).map(|(sx, sy)| (1u32, sx, sy));
        }
        if matches!(
            kind.as_str(),
            "tool" | "axe" | "pickaxe" | "hoe" | "shovel" | "sword"
        ) {
            let wanted_tool = match kind.as_str() {
                "axe" => Some(ToolKind::Axe),
                "pickaxe" => Some(ToolKind::Pickaxe),
                "hoe" => Some(ToolKind::Hoe),
                "shovel" => Some(ToolKind::Shovel),
                "sword" => Some(ToolKind::Sword),
                _ => None,
            };
            let max_r2 = COLONIST_AUTONOMOUS_SEARCH_RADIUS * COLONIST_AUTONOMOUS_SEARCH_RADIUS;
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for item in &w.floor_items {
                let Some(it_tool) = item.kind.to_tool() else {
                    continue;
                };
                if item.reserved_by.is_some() {
                    continue;
                }
                if let Some(wt) = wanted_tool {
                    if it_tool != wt {
                        continue;
                    }
                }
                let d2 = (item.x - x).powi(2) + (item.y - y).powi(2);
                let d2_ref = (item.x - w.refuge_x).powi(2) + (item.y - w.refuge_y).powi(2);
                if d2 > max_r2 && d2_ref > max_r2 {
                    continue;
                }
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, item.id, item.x, item.y));
                }
            }
            return best.map(|(_, id, ix, iy)| (id, ix, iy));
        }
        if kind == "loose_item" {
            let max_r2 = COLONIST_AUTONOMOUS_SEARCH_RADIUS * COLONIST_AUTONOMOUS_SEARCH_RADIUS;
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for item in &w.floor_items {
                if item.in_storage || item.reserved_by.is_some() {
                    continue;
                }
                let d2 = (item.x - x).powi(2) + (item.y - y).powi(2);
                let d2_ref = (item.x - w.refuge_x).powi(2) + (item.y - w.refuge_y).powi(2);
                if d2 > max_r2 && d2_ref > max_r2 {
                    continue;
                }
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, item.id, item.x, item.y));
                }
            }
            return best.map(|(_, id, ix, iy)| (id, ix, iy));
        }
        if kind == "wall_blueprint" {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, wc) in w.walls.iter().enumerate() {
                if wc.state != WallState::WoodBlueprint || wc.reserved_by.is_some() {
                    continue;
                }
                let gx = idx % w.grid_w;
                let gy = idx / w.grid_w;
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let d2 = (wx - x).powi(2) + (wy - y).powi(2);
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, (idx + 1) as u32, wx, wy));
                }
            }
            return best.map(|(_, id, wx, wy)| (id, wx, wy));
        }
        if kind == "farm_task" {
            let mut best: Option<(u8, f32, u32, f32, f32)> = None;
            for (idx, fc) in w.farm_plots.iter().enumerate() {
                if !fc.active || fc.reserved_by.is_some() {
                    continue;
                }
                let priority = match fc.stage {
                    CropStage::Mature => 0u8,
                    CropStage::Untilled => 1u8,
                    _ => continue,
                };
                let gx = idx % w.grid_w;
                let gy = idx / w.grid_w;
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let d2 = (wx - x).powi(2) + (wy - y).powi(2);
                let replace = match best {
                    None => true,
                    Some((bp, bd2, _, _, _)) => priority < bp || (priority == bp && d2 < bd2),
                };
                if replace {
                    best = Some((priority, d2, (idx + 1) as u32, wx, wy));
                }
            }
            return best.map(|(_, _, id, wx, wy)| (id, wx, wy));
        }

        let mut best: Option<(f32, u32, f32, f32)> = None;
        for prop in &w.props {
            let matches = match kind.as_str() {
                // Solo árboles explícitamente designados para tala por el jugador
                "tree" | "designated_tree" | "wood" => {
                    prop.kind == PropKind::Tree && prop.designated
                }
                // Solo menas de roca explícitamente designadas para minado por el jugador
                "ore" | "stone" | "designated_ore" => {
                    (prop.kind == PropKind::OreVein
                        || (prop.kind == PropKind::Resource && prop.subtype == 1))
                        && prop.designated
                }
                // Solo arbustos explícitamente designados para corte (sueltan Palos)
                "shrub" | "designated_shrub" | "cut_shrub" => {
                    prop.kind == PropKind::Shrub && prop.designated
                }
                "berry" | "food" => {
                    (prop.kind == PropKind::Shrub && prop.subtype == 0)
                        || (prop.kind == PropKind::Resource && prop.subtype == 2)
                }
                _ => false,
            };
            if !matches || prop.amount <= 0 {
                continue;
            }
            let d2 = (prop.x - x).powi(2) + (prop.y - y).powi(2);
            if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                best = Some((d2, prop.id, prop.x, prop.y));
            }
        }
        best.map(|(_, id, px, py)| (id, px, py))
    })
    .flatten();

    match res {
        Some((id, px, py)) => unsafe {
            lua_pushboolean(L, 1);
            lua_pushinteger(L, id as i64);
            lua_pushnumber(L, px as f64);
            lua_pushnumber(L, py as f64);
            4
        },
        None => unsafe {
            lua_pushboolean(L, 0);
            lua_pushinteger(L, 0);
            lua_pushnumber(L, x as f64);
            lua_pushnumber(L, y as f64);
            4
        },
    }
}

unsafe extern "C" fn lua_colony_command(L: *mut lua_State) -> c_int {
    let cid = unsafe { lua_tointegerx(L, 1, std::ptr::null_mut()) } as u32;
    let action = unsafe { get_str_arg(L, 2) };
    let target_id = unsafe { lua_tointegerx(L, 3, std::ptr::null_mut()) } as u32;
    let tx = unsafe { lua_tonumberx(L, 4, std::ptr::null_mut()) } as f32;
    let ty = unsafe { lua_tonumberx(L, 5, std::ptr::null_mut()) } as f32;

    with_world(|w| {
        let intended = match action.as_str() {
            "gather_wood" => ColonistIntent::GatherWood,
            "gather_stone" => ColonistIntent::GatherStone,
            "gather_food" => ColonistIntent::GatherFood,
            "cut_shrub" => ColonistIntent::CutShrub,
            "equip_tool" => ColonistIntent::EquipTool,
            "pickup_item" => ColonistIntent::PickupItem,
            "haul_to_storage" => ColonistIntent::HaulToStorage,
            "rest" => ColonistIntent::Rest,
            "sleep" => ColonistIntent::Sleep,
            "build_wall" => ColonistIntent::BuildWall,
            "tend_farm" => ColonistIntent::TendFarm,
            "wander" => ColonistIntent::Wander,
            _ => ColonistIntent::Idle,
        };

        let Some(col_idx) = w.colonists.iter().position(|c| c.id == cid) else {
            return;
        };

        // Validar compatibilidad estricta herramienta <-> tarea antes de reservar nada
        if !tool_compatible_with_intent(w.colonists[col_idx].equipped_tool, intended) {
            return;
        }

        // Liberar reservas previas de pared/cultivo si cambia de orden
        if let Some(old_w) = w.colonists[col_idx].target_wall_tile.take() {
            if let Some(wc) = w.walls.get_mut(old_w) {
                if wc.reserved_by == Some(cid) {
                    wc.reserved_by = None;
                }
            }
        }
        if let Some(old_f) = w.colonists[col_idx].target_farm_tile.take() {
            if let Some(fc) = w.farm_plots.get_mut(old_f) {
                if fc.reserved_by == Some(cid) {
                    fc.reserved_by = None;
                }
            }
        }

        match intended {
            ColonistIntent::EquipTool | ColonistIntent::PickupItem => {
                if let Some(it) = w.floor_items.iter_mut().find(|i| i.id == target_id) {
                    it.reserved_by = Some(cid);
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_item_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_prop_id = None;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::BuildWall => {
                if target_id == 0 {
                    return;
                }
                let widx = (target_id - 1) as usize;
                let ok = w
                    .walls
                    .get_mut(widx)
                    .map_or(false, |wc| {
                        if wc.state == WallState::WoodBlueprint && wc.reserved_by.is_none() {
                            wc.reserved_by = Some(cid);
                            true
                        } else {
                            false
                        }
                    });
                if !ok {
                    return;
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_wall_tile = Some(widx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::TendFarm => {
                if target_id == 0 {
                    return;
                }
                let fidx = (target_id - 1) as usize;
                let ok = w
                    .farm_plots
                    .get_mut(fidx)
                    .map_or(false, |fc| {
                        if fc.active
                            && matches!(fc.stage, CropStage::Untilled | CropStage::Mature)
                            && fc.reserved_by.is_none()
                        {
                            fc.reserved_by = Some(cid);
                            true
                        } else {
                            false
                        }
                    });
                if !ok {
                    return;
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_farm_tile = Some(fidx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::Wander => {
                let hx = w.colonists[col_idx].home_x;
                let hy = w.colonists[col_idx].home_y;
                let dx = tx - hx;
                let dy = ty - hy;
                let d = (dx * dx + dy * dy).sqrt();
                let (clamped_x, clamped_y) = if d > COLONIST_WANDER_RADIUS && d > 0.001 {
                    let s = COLONIST_WANDER_RADIUS / d;
                    (hx + dx * s, hy + dy * s)
                } else {
                    (tx, ty)
                };
                let (land_x, land_y) = w.clamp_to_nearest_land(clamped_x, clamped_y);
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_prop_id = None;
                col.target_item_id = None;
                col.target_x = land_x;
                col.target_y = land_y;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((land_x - col.x).powi(2) + (land_y - col.y).powi(2)).sqrt();
            }
            _ => {
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_prop_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_item_id = None;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
        }
    });
    0
}

unsafe extern "C" fn lua_colony_set_biome(L: *mut lua_State) -> c_int {
    let sea_lvl = unsafe { lua_tonumberx(L, 1, std::ptr::null_mut()) } as f32;
    let forest = unsafe { lua_tonumberx(L, 2, std::ptr::null_mut()) } as f32;
    let stone = unsafe { lua_tonumberx(L, 3, std::ptr::null_mut()) } as f32;
    with_world(|w| {
        if sea_lvl > 0.1 && sea_lvl < 0.7 {
            w.sea_level = sea_lvl;
        }
        if forest > 0.05 && forest <= 1.5 {
            w.forest_density = forest;
        }
        if stone > 0.05 && stone <= 1.5 {
            w.stone_density = stone;
        }
    });
    0
}

/* ==================== IA AUTÓNOMA RIMWORLD EN LUA 5.5.1 ==================== */

pub const DEFAULT_COLONY_LUA: &str = r#"-- IA Autónoma de Colonia en Lua 5.5.1 (Sin control manual de colonos)
-- Los colonos pasean tranquilos cerca de donde aparecieron hasta que el jugador
-- designa almacén, paredes de troncos, cultivos, tala de árboles, minado o corte de arbustos.
-- Regla de herramientas: nunca picar piedra con hacha ni talar árbol con pico.

function on_world_init(seed)
  local stats = colony.get_stats()
  colony.log("Colonia Lua 5.5.1 · " .. tostring(stats.biome) .. " · Semilla " .. tostring(seed))
end

function on_tick(dt, tick)
  local stats = colony.get_stats()
  local list = colony.get_colonists()
  local okr, rid, rx, ry = colony.find_nearest(0, 0, "refuge")

  for i = 1, #list do
    local c = list[i]
    if not c.busy then
      local assigned = false

      -- 1. Si lleva madera y hay planos de pared libres, construir directamente
      if not assigned and c.carrying_wood and stats.free_wall_blueprints > 0 and (c.has_builder or stats.storage_cells == 0 or (c.id + tick) % 2 == 0) then
        local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "wall_blueprint")
        if okw then
          colony.command(c.id, "build_wall", wid, wx, wy)
          assigned = true
        end
      end

      -- 2. Si lleva un objeto en las manos y hay almacén, depositarlo allí
      if not assigned and c.carrying > 0 and stats.storage_cells > 0 then
        local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
        if ok then
          colony.command(c.id, "haul_to_storage", sid, sx, sy)
          assigned = true
        end
      end

      -- 3. Dormir para recuperar energías cuando el cansancio es alto
      if not assigned and c.energy < 0.22 then
        if okr then
          colony.command(c.id, "sleep", rid, rx + 22, ry + 16)
        else
          colony.command(c.id, "sleep", 0, c.home_x, c.home_y)
        end
        assigned = true
      end

      -- 4. Construir paredes de troncos con la madera del almacén
      if not assigned and stats.free_wall_blueprints > 0 and stats.wood >= stats.wood_wall_cost and (c.has_builder or (c.id + tick) % 2 == 0) then
        local okw, wid, wx, wy = colony.find_nearest(c.x, c.y, "wall_blueprint")
        if okw then
          colony.command(c.id, "build_wall", wid, wx, wy)
          assigned = true
        end
      end

      -- 5. Talar árboles designados (equipa Hacha o manos libres; nunca con pico)
      if not assigned and stats.designated_trees > 0 and (c.has_lumberjack or (c.id + tick) % 3 == 0) then
        if c.tool == "axe" then
          local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
          if ok then
            colony.command(c.id, "gather_wood", pid, px, py)
            assigned = true
          end
        elseif c.carrying == 0 then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "axe")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
            assigned = true
          elseif c.tool == "none" then
            local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
            if ok then
              colony.command(c.id, "gather_wood", pid, px, py)
              assigned = true
            end
          end
        end
      end

      -- 6. Minar menas de roca designadas (equipa Pico o manos libres; nunca con hacha)
      if not assigned and stats.designated_ores > 0 and (c.has_miner or (c.id + tick) % 3 == 1) then
        if c.tool == "pickaxe" then
          local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
          if ok then
            colony.command(c.id, "gather_stone", pid, px, py)
            assigned = true
          end
        elseif c.carrying == 0 then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "pickaxe")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
            assigned = true
          elseif c.tool == "none" then
            local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
            if ok then
              colony.command(c.id, "gather_stone", pid, px, py)
              assigned = true
            end
          end
        end
      end

      -- 7. Cortar arbustos designados para obtener Palos
      if not assigned and stats.designated_shrubs > 0 then
        if c.tool == "axe" or c.tool == "sword" or c.tool == "hoe" or c.tool == "none" then
          local oks, sid, sx, sy = colony.find_nearest(c.x, c.y, "designated_shrub")
          if oks then
            colony.command(c.id, "cut_shrub", sid, sx, sy)
            assigned = true
          end
        elseif c.carrying == 0 then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "axe")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
            assigned = true
          end
        end
      end

      -- 8. Sembrar y cosechar zonas de cultivo (Papas y Zanahorias)
      if not assigned and stats.free_farm_tasks > 0 and (c.has_farmer or (c.id + tick) % 3 == 2) then
        if c.tool == "hoe" or c.tool == "shovel" then
          local okf, fid, fx, fy = colony.find_nearest(c.x, c.y, "farm_task")
          if okf then
            colony.command(c.id, "tend_farm", fid, fx, fy)
            assigned = true
          end
        elseif c.carrying == 0 then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "hoe")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
            assigned = true
          elseif c.tool == "none" then
            local okf, fid, fx, fy = colony.find_nearest(c.x, c.y, "farm_task")
            if okf then
              colony.command(c.id, "tend_farm", fid, fx, fy)
              assigned = true
            end
          end
        end
      end

      -- 9. Acarrear objetos sueltos al almacén solo si existe una zona de almacenamiento
      if not assigned and stats.storage_cells > 0 and stats.free_loose_items > 0 and c.carrying == 0 and (c.has_hauler or (c.id + tick) % 2 == 0) then
        local ok, iid, ix, iy = colony.find_nearest(c.x, c.y, "loose_item")
        if ok then
          colony.command(c.id, "pickup_item", iid, ix, iy)
          assigned = true
        end
      end

      -- 10. Respaldo anti-bloqueo: pasear tranquilo cerca de su punto inicial de aparición
      if not assigned then
        local hx = c.home_x or rx
        local hy = c.home_y or ry
        if (tick + c.id * 3) % 6 ~= 0 then
          local ang = (tick * 0.34 + c.id * 2.1)
          local dist = 36 + ((c.id * 37 + tick * 17) % 105)
          colony.command(c.id, "wander", 0, hx + math.cos(ang) * dist, hy + math.sin(ang) * dist * 0.85)
        end
      end
    end
  end
end
"#;

pub struct LuaVm {
    state: *mut lua_State,
    pub last_error: Option<String>,
    pub script_source: String,
}

impl LuaVm {
    pub fn new() -> Self {
        let state = unsafe { luaL_newstate() };
        unsafe {
            rust_lua_open_safe_libs(state);
            register_colony_api(state);
        }
        Self {
            state,
            last_error: None,
            script_source: DEFAULT_COLONY_LUA.to_string(),
        }
    }

    pub fn version(&self) -> String {
        unsafe {
            let p = rust_lua_version_string();
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }

    pub fn load_script(&mut self, world: &mut World, source: &str) -> Result<(), String> {
        let cname = CString::new("colony_ai.lua").unwrap();
        let bytes = source.as_bytes();

        ACTIVE_WORLD.with(|c| c.set(world as *mut World));
        let res = unsafe {
            let load_rc = luaL_loadbufferx(
                self.state,
                bytes.as_ptr() as *const c_char,
                bytes.len(),
                cname.as_ptr(),
                std::ptr::null(),
            );
            if load_rc != LUA_OK {
                let err = get_str_arg(self.state, -1);
                rust_lua_pop(self.state, 1);
                Err(err)
            } else {
                let call_rc = rust_lua_do_pcall(self.state, 0, 0);
                if call_rc != LUA_OK {
                    let err = get_str_arg(self.state, -1);
                    rust_lua_pop(self.state, 1);
                    Err(err)
                } else {
                    Ok(())
                }
            }
        };
        ACTIVE_WORLD.with(|c| c.set(std::ptr::null_mut()));

        match res {
            Ok(()) => {
                self.script_source = source.to_string();
                self.last_error = None;
                self.call_init(world);
                Ok(())
            }
            Err(e) => {
                self.last_error = Some(e.clone());
                push_lua_log(format!("[Error Lua] {e}"));
                Err(e)
            }
        }
    }

    pub fn call_init(&mut self, world: &mut World) {
        let fn_name = CString::new("on_world_init").unwrap();
        ACTIVE_WORLD.with(|c| c.set(world as *mut World));
        unsafe {
            lua_getglobal(self.state, fn_name.as_ptr());
            if lua_type(self.state, -1) == LUA_TFUNCTION {
                lua_pushinteger(self.state, world.seed as i64);
                if rust_lua_do_pcall(self.state, 1, 0) != LUA_OK {
                    let err = get_str_arg(self.state, -1);
                    rust_lua_pop(self.state, 1);
                    self.last_error = Some(err);
                }
            } else {
                rust_lua_pop(self.state, 1);
            }
        }
        ACTIVE_WORLD.with(|c| c.set(std::ptr::null_mut()));
    }

    pub fn call_tick(&mut self, world: &mut World, dt: f32, tick: u64) {
        if self.last_error.is_some() {
            return;
        }
        let fn_name = CString::new("on_tick").unwrap();
        ACTIVE_WORLD.with(|c| c.set(world as *mut World));
        unsafe {
            lua_getglobal(self.state, fn_name.as_ptr());
            if lua_type(self.state, -1) == LUA_TFUNCTION {
                lua_pushnumber(self.state, dt as f64);
                lua_pushinteger(self.state, tick as i64);
                if rust_lua_do_pcall(self.state, 2, 0) != LUA_OK {
                    let err = get_str_arg(self.state, -1);
                    rust_lua_pop(self.state, 1);
                    self.last_error = Some(err.clone());
                    push_lua_log(format!("[Error Runtime Lua] {err}"));
                }
            } else {
                rust_lua_pop(self.state, 1);
            }
            lua_settop(self.state, 0);
        }
        ACTIVE_WORLD.with(|c| c.set(std::ptr::null_mut()));
    }

    pub fn take_logs(&self) -> Vec<String> {
        LUA_LOGS.with(|l| l.borrow().clone())
    }
}

impl Drop for LuaVm {
    fn drop(&mut self) {
        if !self.state.is_null() {
            unsafe { lua_close(self.state) };
        }
    }
}

unsafe fn register_colony_api(L: *mut lua_State) {
    unsafe {
        lua_createtable(L, 0, 7);

        let reg = |name: &str, f: LuaCFunction| {
            let cname = CString::new(name).unwrap();
            lua_pushcclosure(L, f, 0);
            lua_setfield(L, -2, cname.as_ptr());
        };

        reg("version", lua_colony_version);
        reg("log", lua_colony_log);
        reg("get_stats", lua_colony_get_stats);
        reg("get_colonists", lua_colony_get_colonists);
        reg("find_nearest", lua_colony_find_nearest);
        reg("command", lua_colony_command);
        reg("set_biome", lua_colony_set_biome);

        let gname = CString::new("colony").unwrap();
        lua_setglobal(L, gname.as_ptr());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lua_551_wanders_calmly_by_default_and_chops_only_when_designated() {
        let mut world = World::new(101, 320, 180);
        let mut vm = LuaVm::new();
        assert!(vm.version().contains("5.5"));

        vm.load_script(&mut world, DEFAULT_COLONY_LUA)
            .expect("default lua loads");
        vm.call_tick(&mut world, 0.05, 1);

        // Sin designaciones ni zonas, ningún colono tala ni mina automáticamente
        assert!(!world
            .colonists
            .iter()
            .any(|c| c.intent == ColonistIntent::GatherWood || c.intent == ColonistIntent::GatherStone));
        assert!(world
            .colonists
            .iter()
            .any(|c| c.intent == ColonistIntent::Wander || c.intent == ColonistIntent::Idle));

        // Al designar un árbol, responden a la designación
        let tree = world.props.iter().find(|p| p.kind == PropKind::Tree).unwrap().clone();
        world.designate_at_world(tree.x, tree.y - 10.0, 1);
        for c in &mut world.colonists {
            c.intent = ColonistIntent::Idle;
        }
        vm.call_tick(&mut world, 0.05, 2);
        assert!(world
            .colonists
            .iter()
            .any(|c| c.intent == ColonistIntent::GatherWood || c.intent == ColonistIntent::EquipTool));

        let bad = vm.load_script(&mut world, "function broken( end");
        assert!(bad.is_err());
    }

    #[test]
    fn lua_cannot_command_incompatible_tool_for_stone_or_wood() {
        let mut world = World::new(202, 320, 180);
        let mut vm = LuaVm::new();
        // Colono 1 con Hacha intenta picar piedra -> rechazado
        world.colonists[0].equipped_tool = ToolKind::Axe;
        world.colonists[0].intent = ColonistIntent::Idle;
        let script_mine = r#"
function on_tick(dt, tick)
  local list = colony.get_colonists()
  colony.command(list[1].id, "gather_stone", 1, 200, 200)
end
"#;
        vm.load_script(&mut world, script_mine).unwrap();
        vm.call_tick(&mut world, 0.05, 1);
        assert_eq!(world.colonists[0].intent, ColonistIntent::Idle);

        // Colono 1 con Pico intenta talar árbol -> rechazado
        world.colonists[0].equipped_tool = ToolKind::Pickaxe;
        world.colonists[0].intent = ColonistIntent::Idle;
        let script_chop = r#"
function on_tick(dt, tick)
  local list = colony.get_colonists()
  colony.command(list[1].id, "gather_wood", 1, 200, 200)
end
"#;
        vm.load_script(&mut world, script_chop).unwrap();
        vm.call_tick(&mut world, 0.05, 1);
        assert_eq!(world.colonists[0].intent, ColonistIntent::Idle);
    }

    #[test]
    fn lua_cut_shrub_drops_sticks_and_never_freezes_on_reserved_tasks() {
        let mut world = World::new(303, 320, 180);
        let mut vm = LuaVm::new();
        vm.load_script(&mut world, DEFAULT_COLONY_LUA).unwrap();

        // Colocar 1 solo plano de pared y 5 de madera: un colono construye, los demás NO deben congelarse
        let rx = (world.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry = (world.refuge_y / TILE_SIZE as f32).floor() as usize;
        assert!(world.set_storage_zone_tile(rx + 1, ry, true));
        world.spawn_floor_item(
            crate::world::FloorItemKind::WoodPine,
            (rx + 1) as f32 * TILE_SIZE as f32 + 32.0,
            ry as f32 * TILE_SIZE as f32 + 32.0,
            6,
            true,
        );
        world.recount_storage_totals();
        assert!(world.set_wall_blueprint_tile(rx + 2, ry));

        vm.call_tick(&mut world, 0.25, 1);
        assert!(world.colonists.iter().any(|c| c.intent == ColonistIntent::BuildWall));
        // Los demás colonos siguen paseando activos cerca de su punto inicial sin quedarse bloqueados
        assert!(world.colonists.iter().any(|c| c.intent == ColonistIntent::Wander));

        // Al designar un arbusto, Lua ordena cortarlo para obtener Palos
        let shrub = world.props.iter().find(|p| p.kind == PropKind::Shrub).unwrap().clone();
        assert!(world.designate_at_world(shrub.x, shrub.y - 10.0, 3));
        for c in &mut world.colonists {
            c.intent = ColonistIntent::Idle;
        }
        vm.call_tick(&mut world, 0.25, 2);
        assert!(world
            .colonists
            .iter()
            .any(|c| c.intent == ColonistIntent::CutShrub || c.intent == ColonistIntent::EquipTool));
    }
}

