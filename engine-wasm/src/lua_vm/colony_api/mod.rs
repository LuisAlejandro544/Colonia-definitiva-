// lua_vm/colony_api/mod.rs — Puente modular de la API global `colony.*` expuesta a Lua 5.5.1:
// gestiona el puntero de mundo activo, buffer circular de logs, cálculo de abastecimiento en tránsito y registro C.

#![allow(non_snake_case)]

mod commands;
mod queries;
mod stats;

use std::cell::{Cell, RefCell};
use std::ffi::CString;
use std::os::raw::c_int;

use crate::world::{
    BenchKind, BenchState, ColonistIntent, FloorItemKind, FloorState, StructureState, WallState,
    World, PLANK_FLOOR_COST, WOOD_DOOR_PLANK_COST, WOOD_WALL_COST,
};

use super::ffi::{
    get_str_arg, lua_State, lua_createtable, lua_pushcclosure, lua_pushstring, lua_setfield,
    lua_setglobal, lua_tonumberx, rust_lua_version_string, LuaCFunction,
};

use commands::{
    lua_colony_command, lua_colony_command_supply, lua_colony_try_deliver_carrying,
};
use queries::{lua_colony_find_nearest, lua_colony_find_supply_job};
use stats::{lua_colony_get_colonists, lua_colony_get_stats};

/// Códigos de tipo de destino usados entre Lua y Rust para trabajos de suministro físico.
pub(super) const SITE_KIND_WALL: u8 = 1;
pub(super) const SITE_KIND_FLOOR: u8 = 2;
pub(super) const SITE_KIND_BENCH_BUILD: u8 = 3;
pub(super) const SITE_KIND_STRUCTURE: u8 = 4;
pub(super) const SITE_KIND_BENCH_CRAFT: u8 = 5;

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

/// Calcula cuántas unidades ya van en camino hacia una obra o mesa para evitar duplicar acarreos.
pub(super) fn in_flight_supply_for(w: &World, site_kind: u8, site_id: u32) -> i32 {
    let mut total = 0i32;
    for c in &w.colonists {
        let matches = match site_kind {
            SITE_KIND_WALL => {
                c.intent == ColonistIntent::SupplyBuild
                    && c.target_wall_tile == Some(site_id.saturating_sub(1) as usize)
            }
            SITE_KIND_FLOOR => {
                c.intent == ColonistIntent::SupplyBuild
                    && c.target_floor_tile == Some(site_id.saturating_sub(1) as usize)
            }
            SITE_KIND_BENCH_BUILD => {
                c.intent == ColonistIntent::SupplyBuild && c.target_bench_id == Some(site_id)
            }
            SITE_KIND_STRUCTURE => {
                c.intent == ColonistIntent::SupplyBuild
                    && c.target_structure_tile == Some(site_id.saturating_sub(1) as usize)
            }
            SITE_KIND_BENCH_CRAFT => {
                c.intent == ColonistIntent::SupplyBench && c.target_bench_id == Some(site_id)
            }
            _ => false,
        };
        if matches {
            let qty = if c.carrying_item.is_some() {
                c.carry_amount.max(1)
            } else {
                c.stats.carry_capacity().max(1)
            };
            total += qty;
        }
    }
    total
}

/// Busca si un ítem del suelo disponible coincide con la materia requerida por la obra o mesa indicada.
pub(super) fn find_matching_supply_item(
    w: &World,
    cx: f32,
    cy: f32,
    sx: f32,
    sy: f32,
    matcher: impl Fn(FloorItemKind) -> bool,
) -> Option<(u32, f32, f32, f32)> {
    let mut best: Option<(f32, u32, f32, f32)> = None;
    for it in &w.floor_items {
        if it.reserved_by.is_some() || it.amount <= 0 || !matcher(it.kind) {
            continue;
        }
        let d_col = ((it.x - cx).powi(2) + (it.y - cy).powi(2)).sqrt();
        let d_site = ((it.x - sx).powi(2) + (it.y - sy).powi(2)).sqrt();
        let score = d_col + d_site;
        if best.is_none_or(|(bs, _, _, _)| score < bs) {
            best = Some((score, it.id, it.x, it.y));
        }
    }
    best.map(|(score, id, ix, iy)| (id, ix, iy, score))
}

/// Comprueba si la mesa ya dispone físicamente en su mesa de todos los insumos para la receta activa.
pub(super) fn bench_craft_inputs_ready(b: &crate::world::CarpenterBench) -> bool {
    let cost = b.active_recipe.ingredient_cost();
    b.craft_input_stock >= cost
        && b.craft_input_kind
            .is_none_or(|k| b.active_recipe.matches_ingredient(k))
}

/// Representa un trabajo pendiente de entrega física de materiales hacia obra o taller.
#[derive(Clone, Copy)]
pub(super) struct SupplyJob {
    pub site_kind: u8,
    pub site_id: u32,
    pub item_id: u32,
    pub item_x: f32,
    pub item_y: f32,
    pub score: f32,
}

/// Busca el mejor trabajo de suministro pendiente (`mode`: `"build"`, `"bench"` o `"any"`).
pub(super) fn pick_best_supply_job(w: &World, cx: f32, cy: f32, mode: &str) -> Option<SupplyJob> {
    let mut best: Option<SupplyJob> = None;
    let consider = |best: &mut Option<SupplyJob>, cand: SupplyJob| {
        if best.is_none_or(|b| cand.score < b.score) {
            *best = Some(cand);
        }
    };
    let ts = crate::world::TILE_SIZE as f32;

    if mode != "bench" {
        // 1. Planos de paredes y puertas
        for (idx, wc) in w.walls.iter().enumerate() {
            if wc.is_material_ready() {
                continue;
            }
            let site_id = (idx + 1) as u32;
            let in_flight = in_flight_supply_for(w, SITE_KIND_WALL, site_id);
            let gx = idx % w.grid_w;
            let gy = idx / w.grid_w;
            let sx = (gx as f32 + 0.5) * ts;
            let sy = (gy as f32 + 0.5) * ts;
            match wc.state {
                WallState::WoodBlueprint => {
                    if WOOD_WALL_COST - wc.delivered_materials - in_flight <= 0 {
                        continue;
                    }
                    if let Some((iid, ix, iy, d)) =
                        find_matching_supply_item(w, cx, cy, sx, sy, |k| k.is_wood())
                    {
                        consider(
                            &mut best,
                            SupplyJob {
                                site_kind: SITE_KIND_WALL,
                                site_id,
                                item_id: iid,
                                item_x: ix,
                                item_y: iy,
                                score: d,
                            },
                        );
                    }
                }
                WallState::DoorBlueprint => {
                    if wc.delivered_door
                        || WOOD_DOOR_PLANK_COST - wc.delivered_materials - in_flight <= 0
                    {
                        continue;
                    }
                    let item_opt = if wc.delivered_materials == 0 && in_flight == 0 {
                        find_matching_supply_item(w, cx, cy, sx, sy, |k| {
                            k == FloorItemKind::WoodenDoor
                        })
                        .or_else(|| {
                            find_matching_supply_item(w, cx, cy, sx, sy, |k| k.is_plank())
                        })
                    } else {
                        find_matching_supply_item(w, cx, cy, sx, sy, |k| k.is_plank())
                    };
                    if let Some((iid, ix, iy, d)) = item_opt {
                        consider(
                            &mut best,
                            SupplyJob {
                                site_kind: SITE_KIND_WALL,
                                site_id,
                                item_id: iid,
                                item_x: ix,
                                item_y: iy,
                                score: d,
                            },
                        );
                    }
                }
                _ => {}
            }
        }

        // 2. Planos de suelos de tablones
        for (idx, fc) in w.floors.iter().enumerate() {
            if fc.state != FloorState::WoodPlankBlueprint || fc.is_material_ready() {
                continue;
            }
            let site_id = (idx + 1) as u32;
            let in_flight = in_flight_supply_for(w, SITE_KIND_FLOOR, site_id);
            if PLANK_FLOOR_COST - fc.delivered_materials - in_flight <= 0 {
                continue;
            }
            let gx = idx % w.grid_w;
            let gy = idx / w.grid_w;
            let sx = (gx as f32 + 0.5) * ts;
            let sy = (gy as f32 + 0.5) * ts;
            if let Some((iid, ix, iy, d)) =
                find_matching_supply_item(w, cx, cy, sx, sy, |k| k.is_plank())
            {
                consider(
                    &mut best,
                    SupplyJob {
                        site_kind: SITE_KIND_FLOOR,
                        site_id,
                        item_id: iid,
                        item_x: ix,
                        item_y: iy,
                        score: d + 12.0,
                    },
                );
            }
        }

        // 3. Planos de mesas de Carpintero / Cantero
        for b in &w.benches {
            if b.state != BenchState::Blueprint || b.is_build_material_ready() {
                continue;
            }
            let in_flight = in_flight_supply_for(w, SITE_KIND_BENCH_BUILD, b.id);
            if b.build_required() - b.build_delivered - in_flight <= 0 {
                continue;
            }
            let item_opt = match b.kind {
                BenchKind::Carpenter => {
                    find_matching_supply_item(w, cx, cy, b.x, b.y, |k| k.is_wood())
                }
                BenchKind::Mason => {
                    find_matching_supply_item(w, cx, cy, b.x, b.y, |k| k == FloorItemKind::Stone)
                }
            };
            if let Some((iid, ix, iy, d)) = item_opt {
                consider(
                    &mut best,
                    SupplyJob {
                        site_kind: SITE_KIND_BENCH_BUILD,
                        site_id: b.id,
                        item_id: iid,
                        item_x: ix,
                        item_y: iy,
                        score: d - 16.0,
                    },
                );
            }
        }

        // 4. Planos de Hornos y Estatuas
        for (idx, sc) in w.structures.iter().enumerate() {
            if sc.is_material_ready() {
                continue;
            }
            let site_id = (idx + 1) as u32;
            let in_flight = in_flight_supply_for(w, SITE_KIND_STRUCTURE, site_id);
            if sc.required_materials() - sc.delivered_materials - in_flight <= 0 {
                continue;
            }
            let gx = idx % w.grid_w;
            let gy = idx / w.grid_w;
            let sx = (gx as f32 + 0.5) * ts;
            let sy = (gy as f32 + 0.5) * ts;
            let item_opt = match sc.state {
                StructureState::FurnaceBlueprint => find_matching_supply_item(w, cx, cy, sx, sy, |k| {
                    k == FloorItemKind::FurnaceItem
                }),
                StructureState::StatueBlueprint => find_matching_supply_item(w, cx, cy, sx, sy, |k| {
                    k == FloorItemKind::StatueItem
                }),
                _ => None,
            };
            if let Some((iid, ix, iy, d)) = item_opt {
                consider(
                    &mut best,
                    SupplyJob {
                        site_kind: SITE_KIND_STRUCTURE,
                        site_id,
                        item_id: iid,
                        item_x: ix,
                        item_y: iy,
                        score: d - 8.0,
                    },
                );
            }
        }
    }

    if mode != "build" {
        // 5. Mesas construidas activas que necesitan materia prima para fabricar la receta elegida
        for b in &w.benches {
            if b.state != BenchState::Built || (!b.auto_craft && b.queued_orders <= 0) {
                continue;
            }
            let cost = b.active_recipe.ingredient_cost();
            let in_flight = in_flight_supply_for(w, SITE_KIND_BENCH_CRAFT, b.id);
            if cost - b.craft_input_stock - in_flight <= 0 {
                continue;
            }
            let recipe = b.active_recipe;
            if let Some((iid, ix, iy, d)) =
                find_matching_supply_item(w, cx, cy, b.x, b.y, |k| recipe.matches_ingredient(k))
            {
                consider(
                    &mut best,
                    SupplyJob {
                        site_kind: SITE_KIND_BENCH_CRAFT,
                        site_id: b.id,
                        item_id: iid,
                        item_x: ix,
                        item_y: iy,
                        score: d,
                    },
                );
            }
        }
    }

    best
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
        lua_createtable(L, 0, 10);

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
        reg("find_supply_job", lua_colony_find_supply_job);
        reg("command", lua_colony_command);
        reg("command_supply", lua_colony_command_supply);
        reg("try_deliver_carrying", lua_colony_try_deliver_carrying);
        reg("set_biome", lua_colony_set_biome);

        let gname = CString::new("colony").unwrap();
        lua_setglobal(L, gname.as_ptr());
    }
}
