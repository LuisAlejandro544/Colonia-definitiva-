// lua_vm/mod.rs — Máquina virtual embebida Lua 5.5.1 (en C) para dirigir la colonia autónoma.
// Coordina el ciclo de vida de `LuaVm`, la carga de scripts mediante `pcall`,
// la ejecución periódica de `on_world_init` / `on_tick` y las pruebas unitarias del puente.

#![allow(non_snake_case)]

mod colony_api;
mod ffi;

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use crate::world::World;

pub use colony_api::push_lua_log;
pub use ffi::lua_State;

use colony_api::{read_lua_logs, register_colony_api, set_active_world};
use ffi::{
    get_str_arg, luaL_loadbufferx, luaL_newstate, lua_close, lua_getglobal, lua_pushinteger,
    lua_pushnumber, lua_settop, lua_type, rust_lua_do_pcall, rust_lua_open_safe_libs,
    rust_lua_pop, rust_lua_version_string, LUA_OK, LUA_TFUNCTION,
};

/// Script autónomo por defecto embebido en tiempo de compilación desde `default_colony.lua`.
pub const DEFAULT_COLONY_LUA: &str = include_str!("default_colony.lua");

/// Envoltorio seguro sobre un estado `lua_State` de Lua 5.5.1.
pub struct LuaVm {
    state: *mut lua_State,
    pub last_error: Option<String>,
    pub script_source: String,
}

impl LuaVm {
    /// Inicializa una VM Lua 5.5.1 con librerías seguras y registra `colony.*`.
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

    /// Devuelve la cadena de versión reportada por el intérprete C de Lua 5.5.1.
    pub fn version(&self) -> String {
        unsafe {
            let p = rust_lua_version_string();
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }

    /// Compila, evalúa y activa un nuevo script de IA de colonia en Lua 5.5.1.
    pub fn load_script(&mut self, world: &mut World, source: &str) -> Result<(), String> {
        let cname = CString::new("colony_ai.lua").unwrap();
        let bytes = source.as_bytes();

        set_active_world(world as *mut World);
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
        set_active_world(std::ptr::null_mut());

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

    /// Invoca `on_world_init(seed)` si está definida en el script activo.
    pub fn call_init(&mut self, world: &mut World) {
        let fn_name = CString::new("on_world_init").unwrap();
        set_active_world(world as *mut World);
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
        set_active_world(std::ptr::null_mut());
    }

    /// Invoca `on_tick(dt, tick)` periódicamente cuando no existe error pendiente.
    pub fn call_tick(&mut self, world: &mut World, dt: f32, tick: u64) {
        if self.last_error.is_some() {
            return;
        }
        let fn_name = CString::new("on_tick").unwrap();
        set_active_world(world as *mut World);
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
        set_active_world(std::ptr::null_mut());
    }

    /// Devuelve los mensajes recientes generados por `colony.log` o errores de Lua.
    pub fn take_logs(&self) -> Vec<String> {
        read_lua_logs()
    }
}

impl Default for LuaVm {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for LuaVm {
    fn drop(&mut self) {
        if !self.state.is_null() {
            unsafe { lua_close(self.state) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel_art::ToolKind;
    use crate::world::{ColonistIntent, PropKind, TILE_SIZE};

    #[test]
    fn lua_551_wanders_calmly_by_default_and_chops_only_when_designated() {
        let mut world = World::new(101, 320, 180);
        let mut vm = LuaVm::new();
        assert!(vm.version().contains("5.5"));

        vm.load_script(&mut world, DEFAULT_COLONY_LUA)
            .expect("default lua loads");
        vm.call_tick(&mut world, 0.05, 1);

        assert!(!world
            .colonists
            .iter()
            .any(|c| c.intent == ColonistIntent::GatherWood || c.intent == ColonistIntent::GatherStone));
        assert!(world
            .colonists
            .iter()
            .any(|c| c.intent == ColonistIntent::Wander || c.intent == ColonistIntent::Idle));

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
        assert!(world
            .colonists
            .iter()
            .any(|c| matches!(c.intent, ColonistIntent::SupplyBuild | ColonistIntent::BuildWall)));
        assert!(world.colonists.iter().any(|c| {
            matches!(
                c.intent,
                ColonistIntent::Wander
                    | ColonistIntent::PickupItem
                    | ColonistIntent::HaulToStorage
                    | ColonistIntent::SupplyBuild
            )
        }));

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

    #[test]
    fn lua_dynamically_balances_colonists_across_multiple_simultaneous_tasks() {
        let mut world = World::new(707, 320, 180);
        let mut vm = LuaVm::new();
        vm.load_script(&mut world, DEFAULT_COLONY_LUA).unwrap();

        let rx = (world.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry = (world.refuge_y / TILE_SIZE as f32).floor() as usize;
        assert!(world.set_storage_zone_tile(rx - 1, ry, true));
        world.spawn_floor_item(
            crate::world::FloorItemKind::Wood,
            (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
            ry as f32 * TILE_SIZE as f32 + 32.0,
            16,
            true,
        );
        world.recount_storage_totals();

        // Designar simultáneamente: 3 árboles, 2 parcelas de cultivo y 1 mesa del carpintero
        let mut trees_marked = 0;
        for prop in &world.props.clone() {
            if prop.kind == PropKind::Tree
                && trees_marked < 3
                && world.designate_at_world(prop.x, prop.y - 10.0, 1)
            {
                trees_marked += 1;
            }
        }
        assert!(world.set_farm_zone_tile(rx + 1, ry, crate::world::CropKind::Potato));
        assert!(world.set_farm_zone_tile(rx + 2, ry, crate::world::CropKind::Potato));
        assert!(world.set_carpenter_bench_tile(rx, ry + 1).is_some());
        world.recount_storage_totals();

        for c in &mut world.colonists {
            c.intent = ColonistIntent::Idle;
        }
        vm.call_tick(&mut world, 0.25, 1);

        // Los colonos deben repartirse en al menos 2 tipos distintos de tareas activas a la vez
        let distinct_tasks: std::collections::HashSet<u8> = world
            .colonists
            .iter()
            .filter(|c| !matches!(c.intent, ColonistIntent::Idle | ColonistIntent::Wander))
            .map(|c| c.intent as u8)
            .collect();
        assert!(distinct_tasks.len() >= 2);
    }

    #[test]
    fn lua_leader_personally_relays_pending_orders_to_colonists() {
        let mut world = World::new(808, 320, 180);
        let mut vm = LuaVm::new();
        vm.load_script(&mut world, DEFAULT_COLONY_LUA).unwrap();

        let leader_id = world.leader_id.expect("leader elected");
        let tree = world
            .props
            .iter()
            .find(|p| p.kind == PropKind::Tree)
            .unwrap()
            .clone();
        assert!(world.designate_at_world(tree.x, tree.y - 10.0, 1));

        for c in &mut world.colonists {
            c.intent = ColonistIntent::Idle;
            c.order_confirmed = true;
        }
        vm.call_tick(&mut world, 0.25, 1);

        // Algún colono no-líder debe quedar esperando orden personal y el Líder acudir hacia él
        let worker_waiting = world
            .colonists
            .iter()
            .any(|c| c.id != leader_id && !c.order_confirmed);
        let leader = world.colonists.iter().find(|c| c.id == leader_id).unwrap();
        assert!(worker_waiting);
        assert_eq!(leader.intent, ColonistIntent::RelayOrder);
    }

    #[test]
    fn lua_supports_masonry_structures_and_sapling_reforestation() {
        let mut world = World::new(919, 320, 180);
        let mut vm = LuaVm::new();
        vm.load_script(&mut world, DEFAULT_COLONY_LUA).unwrap();

        let rx = (world.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry = (world.refuge_y / TILE_SIZE as f32).floor() as usize;
        assert!(world.set_storage_zone_tile(rx - 1, ry, true));
        world.spawn_floor_item(
            crate::world::FloorItemKind::StoneBrick,
            (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
            ry as f32 * TILE_SIZE as f32 + 32.0,
            8,
            true,
        );
        world.spawn_floor_item(
            crate::world::FloorItemKind::TreeSapling,
            (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
            ry as f32 * TILE_SIZE as f32 + 32.0,
            2,
            true,
        );
        assert!(world.set_structure_blueprint_tile(rx + 1, ry, false));
        assert!(world.set_sapling_zone_tile(rx + 2, ry, 0));
        world.recount_storage_totals();

        for c in &mut world.colonists {
            c.intent = ColonistIntent::Idle;
        }
        vm.call_tick(&mut world, 0.25, 1);
        // Sin Horno portátil fabricado en almacén, los ladrillos sueltos no disparan BuildStructure
        assert!(!world
            .colonists
            .iter()
            .any(|c| c.intent == ColonistIntent::BuildStructure));

        world.spawn_floor_item(
            crate::world::FloorItemKind::FurnaceItem,
            (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
            ry as f32 * TILE_SIZE as f32 + 32.0,
            1,
            true,
        );
        world.recount_storage_totals();
        for i in 0..world.colonists.len() {
            world.release_colonist_reservations(i);
            world.colonists[i].intent = ColonistIntent::Idle;
        }
        vm.call_tick(&mut world, 0.25, 2);

        assert!(world
            .colonists
            .iter()
            .any(|c| matches!(c.intent, ColonistIntent::SupplyBuild | ColonistIntent::BuildStructure)));
        assert!(world
            .colonists
            .iter()
            .any(|c| c.intent == ColonistIntent::PlantTree || c.intent == ColonistIntent::EquipTool));
    }

    #[test]
    fn lua_sends_thirsty_colonists_to_drink_from_nearest_river() {
        let mut world = World::new(4242, 320, 180);
        let mut vm = LuaVm::new();
        vm.load_script(&mut world, DEFAULT_COLONY_LUA).unwrap();

        world.colonists[0].hydration = 0.12;
        world.colonists[0].intent = ColonistIntent::Idle;
        vm.call_tick(&mut world, 0.25, 1);
        assert_eq!(world.colonists[0].intent, ColonistIntent::DrinkWater);
        assert!(world.colonists[0].order_confirmed);
    }
}
