// lua_vm/colony_api/mod.rs — Puente modular de la API global `colony.*` expuesta a Lua 5.5.1:
// gestiona el puntero de mundo activo, buffer circular de logs, registro de funciones C y utilidades base.

#![allow(non_snake_case)]

mod commands;
mod queries;
mod stats;

use std::cell::{Cell, RefCell};
use std::ffi::CString;
use std::os::raw::c_int;

use crate::world::{CraftRecipe, StructureState, World};

use super::ffi::{
    get_str_arg, lua_State, lua_createtable, lua_pushcclosure, lua_pushstring, lua_setfield,
    lua_setglobal, lua_tonumberx, rust_lua_version_string, LuaCFunction,
};

use commands::lua_colony_command;
use queries::lua_colony_find_nearest;
use stats::{lua_colony_get_colonists, lua_colony_get_stats};

thread_local! {
    static ACTIVE_WORLD: Cell<*mut World> = const { Cell::new(std::ptr::null_mut()) };
    static LUA_LOGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Añade un mensaje al registro circular de logs de Lua visible en el editor.
pub fn push_lua_log(msg: String) {
    LUA_LOGS.with(|logs| {
        let mut b = logs.borrow_mut();
        if b.len() >= 32 {
            b.remove(0);
        }
        b.push(msg);
    });
}

/// Establece temporalmente el puntero al mundo activo durante una invocación a Lua.
pub(in crate::lua_vm) fn set_active_world(world: *mut World) {
    ACTIVE_WORLD.with(|c| c.set(world));
}

/// Devuelve una copia de los registros acumulados de Lua.
pub(in crate::lua_vm) fn read_lua_logs() -> Vec<String> {
    LUA_LOGS.with(|l| l.borrow().clone())
}

/// Ejecuta un cierre con acceso mutable seguro al mundo activo vinculado en `ACTIVE_WORLD`.
pub(super) fn with_world<F, R>(f: F) -> Option<R>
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

/// Comprueba si la colonia posee ingredientes suficientes en almacén para fabricar una receta.
pub(super) fn recipe_has_ingredients(w: &World, recipe: CraftRecipe) -> bool {
    let need = recipe.ingredient_cost();
    match recipe {
        CraftRecipe::Planks => w.wood >= need,
        CraftRecipe::StoneBricks => w.stone >= need,
        CraftRecipe::Furnace | CraftRecipe::Statue => w.stone_bricks >= need,
        _ => w.planks >= need,
    }
}

/// Comprueba si existe en almacén el objeto fabricado requerido por un plano de Horno o Estatua.
pub(super) fn structure_has_materials(w: &World, state: StructureState) -> bool {
    match state {
        StructureState::FurnaceBlueprint => w.crafted_furnaces >= 1,
        StructureState::StatueBlueprint => w.crafted_statues >= 1,
        _ => false,
    }
}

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

/// Registra la tabla global `colony` con todas las funciones disponibles para Lua 5.5.1.
pub(in crate::lua_vm) unsafe fn register_colony_api(L: *mut lua_State) {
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
