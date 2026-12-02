// lua_vm.rs — Puente seguro entre Rust 1.100.1 y la máquina virtual real de Lua 5.5.1 (en C).
// Expone la librería global `colony` para que Lua 5.5.1 dirija de forma autónoma
// a los colonos: equipar herramientas (pala, pico, espada, hacha, azada), recoger objetos
// del piso y acarrearlos hacia las zonas de almacenamiento estilo RimWorld.

#![allow(non_snake_case)]
use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

use crate::pixel_art::ToolKind;
use crate::world::{ColonistIntent, ProfessionKind, PropKind, World};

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
    unsafe { lua_createtable(L, 0, 13) };
    with_world(|w| unsafe {
        set_kv_int(L, "seed", w.seed as i64);
        set_kv_str(L, "biome", w.biome.label_es());
        set_kv_int(L, "wood", w.wood as i64);
        set_kv_int(L, "stone", w.stone as i64);
        set_kv_int(L, "food", w.food as i64);
        set_kv_int(L, "loose_items", w.loose_items_count as i64);
        set_kv_int(L, "stored_items", w.stored_items_count as i64);
        set_kv_int(L, "storage_cells", w.storage_cells_count as i64);
        set_kv_int(L, "designated_trees", w.designated_trees_count as i64);
        set_kv_int(L, "designated_ores", w.designated_ores_count as i64);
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
            lua_createtable(L, 0, 17);
            set_kv_int(L, "id", col.id as i64);
            set_kv_str(L, "name", &col.name);
            set_kv_str(L, "role", &col.role);
            set_kv_num(L, "x", col.x as f64);
            set_kv_num(L, "y", col.y as f64);
            set_kv_num(L, "energy", col.energy as f64);
            set_kv_int(L, "carrying", col.carry_amount as i64);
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
        if kind == "tool" {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for item in &w.floor_items {
                if item.kind.to_tool().is_none() || item.reserved_by.is_some() {
                    continue;
                }
                let d2 = (item.x - x).powi(2) + (item.y - y).powi(2);
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, item.id, item.x, item.y));
                }
            }
            return best.map(|(_, id, ix, iy)| (id, ix, iy));
        }
        if kind == "loose_item" {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for item in &w.floor_items {
                if item.in_storage || item.reserved_by.is_some() {
                    continue;
                }
                let d2 = (item.x - x).powi(2) + (item.y - y).powi(2);
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, item.id, item.x, item.y));
                }
            }
            return best.map(|(_, id, ix, iy)| (id, ix, iy));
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
        // Reservar el ítem si la orden es equipar herramienta o recoger objeto del piso
        if action == "equip_tool" || action == "pickup_item" {
            if let Some(it) = w.floor_items.iter_mut().find(|i| i.id == target_id) {
                it.reserved_by = Some(cid);
            }
        }
        if let Some(col) = w.colonists.iter_mut().find(|c| c.id == cid) {
            col.intent = match action.as_str() {
                "gather_wood" => ColonistIntent::GatherWood,
                "gather_stone" => ColonistIntent::GatherStone,
                "gather_food" => ColonistIntent::GatherFood,
                "equip_tool" => ColonistIntent::EquipTool,
                "pickup_item" => ColonistIntent::PickupItem,
                "haul_to_storage" => ColonistIntent::HaulToStorage,
                "rest" => ColonistIntent::Rest,
                "wander" => ColonistIntent::Wander,
                _ => ColonistIntent::Idle,
            };
            if action == "equip_tool" || action == "pickup_item" {
                col.target_item_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_prop_id = None;
            } else {
                col.target_prop_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_item_id = None;
            }
            col.target_x = tx;
            col.target_y = ty;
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
-- Los colonos pasean tranquilos por la colonia hasta que el jugador designa
-- zonas de almacenamiento, árboles para talar o menas de roca para minar.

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
      -- 1. Si lleva un objeto en las manos y hay almacén, depositarlo allí
      if c.carrying > 0 and stats.storage_cells > 0 then
        local ok, sid, sx, sy = colony.find_nearest(c.x, c.y, "storage_slot")
        if ok then
          colony.command(c.id, "haul_to_storage", sid, sx, sy)
        end

      -- 2. Descansar cerca del refugio si la energía baja
      elseif c.energy < 0.28 and okr then
        colony.command(c.id, "rest", rid, rx + 18, ry + 14)

      -- 3. Atender árboles designados para Talar (prioridad Leñadores)
      elseif stats.designated_trees > 0 and (c.has_lumberjack or (c.id + tick) % 3 == 0) then
        if c.tool == "none" then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "tool")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
          else
            local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
            if ok then colony.command(c.id, "gather_wood", pid, px, py) end
          end
        else
          local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_tree")
          if ok then colony.command(c.id, "gather_wood", pid, px, py) end
        end

      -- 4. Atender menas de roca designadas para Minar (prioridad Mineros)
      elseif stats.designated_ores > 0 and (c.has_miner or (c.id + tick) % 3 == 1) then
        if c.tool == "none" then
          local okt, tid, tx, ty = colony.find_nearest(c.x, c.y, "tool")
          if okt then
            colony.command(c.id, "equip_tool", tid, tx, ty)
          else
            local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
            if ok then colony.command(c.id, "gather_stone", pid, px, py) end
          end
        else
          local ok, pid, px, py = colony.find_nearest(c.x, c.y, "designated_ore")
          if ok then colony.command(c.id, "gather_stone", pid, px, py) end
        end

      -- 5. Acarrear objetos sueltos al almacén solo si existe una zona de almacenamiento
      elseif stats.storage_cells > 0 and stats.loose_items > 0 and (c.has_hauler or (c.id + tick) % 2 == 0) then
        local ok, iid, ix, iy = colony.find_nearest(c.x, c.y, "loose_item")
        if ok then
          colony.command(c.id, "pickup_item", iid, ix, iy)
        end

      -- 6. Sin tareas designadas: andar tranquilos paseando cerca de la colonia
      else
        if (tick + c.id * 3) % 5 ~= 0 and okr then
          local ang = (tick * 0.28 + c.id * 2.1)
          local dist = 70 + ((c.id * 37 + tick * 13) % 130)
          colony.command(c.id, "wander", 0, rx + math.cos(ang) * dist, ry + math.sin(ang) * dist * 0.85)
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
}
