// lua_vm/colony_api.rs — Implementación de la API global `colony.*` expuesta a Lua 5.5.1.
// Expone métricas de carga laboral en tiempo real, estadísticas individuales de los colonos,
// reparto anti-aglomeración sobre objetivos cercanos y soporte para carpintería, puertas y suelos.

#![allow(non_snake_case)]

use std::cell::{Cell, RefCell};
use std::ffi::CString;
use std::os::raw::c_int;

use crate::pixel_art::ToolKind;
use crate::world::{
    tool_compatible_with_intent, BenchKind, BenchState, ColonistIntent, CraftRecipe, CropStage,
    FloorItemKind, FloorState, ProfessionKind, PropKind, StructureState, WallState, World,
    COLONIST_AUTONOMOUS_SEARCH_RADIUS, COLONIST_WANDER_RADIUS, FURNACE_BRICK_COST,
    FURNACE_COAL_COST, MASON_BENCH_STONE_COST, PLANK_FLOOR_COST, STATUE_BRICK_COST, TILE_SIZE,
    WOOD_BENCH_COST, WOOD_DOOR_PLANK_COST, WOOD_WALL_COST,
};

use super::ffi::{
    get_str_arg, lua_State, lua_createtable, lua_pushboolean, lua_pushcclosure, lua_pushinteger,
    lua_pushnumber, lua_pushstring, lua_setfield, lua_setglobal, lua_seti, lua_tointegerx,
    lua_tonumberx, rust_lua_version_string, set_kv_bool, set_kv_int, set_kv_num, set_kv_str,
    LuaCFunction,
};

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
pub(super) fn set_active_world(world: *mut World) {
    ACTIVE_WORLD.with(|c| c.set(world));
}

/// Devuelve una copia de los registros acumulados de Lua.
pub(super) fn read_lua_logs() -> Vec<String> {
    LUA_LOGS.with(|l| l.borrow().clone())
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

fn recipe_has_ingredients(w: &World, recipe: CraftRecipe) -> bool {
    let need = recipe.ingredient_cost();
    match recipe {
        CraftRecipe::Planks => w.wood >= need,
        CraftRecipe::StoneBricks => w.stone >= need,
        CraftRecipe::Furnace | CraftRecipe::Statue => w.stone_bricks >= need,
        _ => w.planks >= need,
    }
}

fn structure_has_materials(w: &World, state: StructureState) -> bool {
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

unsafe extern "C" fn lua_colony_get_stats(L: *mut lua_State) -> c_int {
    unsafe { lua_createtable(L, 0, 64) };
    with_world(|w| unsafe {
        let free_walls = w
            .walls
            .iter()
            .filter(|wc| wc.state == WallState::WoodBlueprint && wc.reserved_by.is_none())
            .count() as i64;
        let free_doors = w
            .walls
            .iter()
            .filter(|wc| wc.state == WallState::DoorBlueprint && wc.reserved_by.is_none())
            .count() as i64;
        let free_floors = w
            .floors
            .iter()
            .filter(|fc| fc.state == FloorState::WoodPlankBlueprint && fc.reserved_by.is_none())
            .count() as i64;
        let free_carpenter_bench_bps = w
            .benches
            .iter()
            .filter(|b| {
                b.kind == BenchKind::Carpenter
                    && b.state == BenchState::Blueprint
                    && b.reserved_by.is_none()
                    && w.wood >= WOOD_BENCH_COST
            })
            .count() as i64;
        let free_mason_bench_bps = w
            .benches
            .iter()
            .filter(|b| {
                b.kind == BenchKind::Mason
                    && b.state == BenchState::Blueprint
                    && b.reserved_by.is_none()
                    && w.stone >= MASON_BENCH_STONE_COST
            })
            .count() as i64;
        let free_bench_bps = free_carpenter_bench_bps + free_mason_bench_bps;
        let free_carpenter_craft_benches = w
            .benches
            .iter()
            .filter(|b| {
                b.kind == BenchKind::Carpenter
                    && b.state == BenchState::Built
                    && b.reserved_by.is_none()
                    && (b.auto_craft || b.queued_orders > 0)
                    && recipe_has_ingredients(w, b.active_recipe)
            })
            .count() as i64;
        let free_mason_craft_benches = w
            .benches
            .iter()
            .filter(|b| {
                b.kind == BenchKind::Mason
                    && b.state == BenchState::Built
                    && b.reserved_by.is_none()
                    && (b.auto_craft || b.queued_orders > 0)
                    && recipe_has_ingredients(w, b.active_recipe)
            })
            .count() as i64;
        let free_craft_benches = free_carpenter_craft_benches + free_mason_craft_benches;
        let free_structure_bps = w
            .structures
            .iter()
            .filter(|sc| sc.reserved_by.is_none() && structure_has_materials(w, sc.state))
            .count() as i64;
        let free_farms = w
            .farm_plots
            .iter()
            .filter(|fc| {
                fc.active
                    && fc.reserved_by.is_none()
                    && (fc.stage == CropStage::Mature
                        || (fc.stage == CropStage::Untilled && w.seed_count_for(fc.crop) > 0))
            })
            .count() as i64;
        let free_sapling_tasks = if w.tree_saplings > 0 {
            w.sapling_plots
                .iter()
                .enumerate()
                .filter(|(idx, sp)| {
                    sp.active
                        && !sp.planted
                        && sp.reserved_by.is_none()
                        && !w.has_tree_on_tile(idx % w.grid_w, idx / w.grid_w)
                })
                .count() as i64
        } else {
            0
        };
        let free_loose = w
            .floor_items
            .iter()
            .filter(|it| !it.in_storage && it.reserved_by.is_none())
            .count() as i64;
        let free_order_targets = w
            .colonists
            .iter()
            .filter(|c| {
                Some(c.id) != w.leader_id
                    && !c.order_confirmed
                    && matches!(
                        c.intent,
                        ColonistIntent::GatherWood
                            | ColonistIntent::GatherStone
                            | ColonistIntent::GatherFood
                            | ColonistIntent::CutShrub
                            | ColonistIntent::BuildWall
                            | ColonistIntent::BuildFloor
                            | ColonistIntent::BuildBench
                            | ColonistIntent::CraftCarpenter
                            | ColonistIntent::TendFarm
                            | ColonistIntent::BuildStructure
                            | ColonistIntent::PlantTree
                            | ColonistIntent::EquipTool
                            | ColonistIntent::PickupItem
                    )
                    && !w.colonists.iter().any(|l| {
                        l.intent == ColonistIntent::RelayOrder
                            && l.target_colonist_id == Some(c.id)
                    })
            })
            .count() as i64;

        let mut workers_chop = 0i64;
        let mut workers_mine = 0i64;
        let mut workers_cut = 0i64;
        let mut workers_build = 0i64;
        let mut workers_floor = 0i64;
        let mut workers_bench = 0i64;
        let mut workers_craft = 0i64;
        let mut workers_farm = 0i64;
        let mut workers_haul = 0i64;
        let mut workers_structure = 0i64;
        let mut workers_plant = 0i64;
        for c in &w.colonists {
            match c.intent {
                ColonistIntent::GatherWood => workers_chop += 1,
                ColonistIntent::GatherStone => workers_mine += 1,
                ColonistIntent::CutShrub => workers_cut += 1,
                ColonistIntent::BuildWall => workers_build += 1,
                ColonistIntent::BuildFloor => workers_floor += 1,
                ColonistIntent::BuildBench => workers_bench += 1,
                ColonistIntent::CraftCarpenter => workers_craft += 1,
                ColonistIntent::TendFarm => workers_farm += 1,
                ColonistIntent::BuildStructure => workers_structure += 1,
                ColonistIntent::PlantTree => workers_plant += 1,
                ColonistIntent::PickupItem | ColonistIntent::HaulToStorage => workers_haul += 1,
                _ => {}
            }
        }

        set_kv_int(L, "seed", w.seed as i64);
        set_kv_str(L, "biome", w.camera_biome_label());
        set_kv_int(L, "wood", w.wood as i64);
        set_kv_int(L, "wood_oak", w.wood_oak as i64);
        set_kv_int(L, "wood_pine", w.wood_pine as i64);
        set_kv_int(L, "wood_willow", w.wood_willow as i64);
        set_kv_int(L, "wood_palm", w.wood_palm as i64);
        set_kv_int(L, "sticks", w.sticks as i64);
        set_kv_int(L, "stone", w.stone as i64);
        set_kv_int(L, "coal", w.coal as i64);
        set_kv_int(L, "food", w.food as i64);
        set_kv_int(L, "potatoes", w.potatoes as i64);
        set_kv_int(L, "carrots", w.carrots as i64);
        set_kv_int(L, "potato_seeds", w.potato_seeds as i64);
        set_kv_int(L, "carrot_seeds", w.carrot_seeds as i64);
        set_kv_int(L, "tree_saplings", w.tree_saplings as i64);
        set_kv_int(L, "planks", w.planks as i64);
        set_kv_int(L, "stone_bricks", w.stone_bricks as i64);
        set_kv_int(L, "cups", w.cups as i64);
        set_kv_int(L, "buckets", w.buckets as i64);
        set_kv_int(L, "crafted_doors", w.crafted_doors as i64);
        set_kv_int(L, "barrels", w.barrels as i64);
        set_kv_int(L, "crafted_furnaces", w.crafted_furnaces as i64);
        set_kv_int(L, "crafted_statues", w.crafted_statues as i64);
        set_kv_int(L, "loose_items", w.loose_items_count as i64);
        set_kv_int(L, "free_loose_items", free_loose);
        set_kv_int(L, "free_order_targets", free_order_targets);
        set_kv_int(L, "leader_id", w.leader_id.unwrap_or(0) as i64);
        set_kv_int(L, "leader_criterion", w.leader_criterion as i64);
        set_kv_int(L, "stored_items", w.stored_items_count as i64);
        set_kv_int(L, "storage_cells", w.storage_cells_count as i64);
        set_kv_int(L, "designated_trees", w.designated_trees_count as i64);
        set_kv_int(L, "designated_ores", w.designated_ores_count as i64);
        set_kv_int(L, "designated_shrubs", w.designated_shrubs_count as i64);
        set_kv_int(L, "wall_blueprints", w.wall_blueprints_count as i64);
        set_kv_int(L, "free_wall_blueprints", free_walls);
        set_kv_int(L, "built_walls", w.built_walls_count as i64);
        set_kv_int(L, "door_blueprints", w.door_blueprints_count as i64);
        set_kv_int(L, "free_door_blueprints", free_doors);
        set_kv_int(L, "built_doors", w.built_doors_count as i64);
        set_kv_int(L, "floor_blueprints", w.floor_blueprints_count as i64);
        set_kv_int(L, "free_floor_blueprints", free_floors);
        set_kv_int(L, "built_floors", w.built_floors_count as i64);
        set_kv_int(L, "bench_blueprints", w.bench_blueprints_count as i64);
        set_kv_int(L, "free_bench_blueprints", free_bench_bps);
        set_kv_int(L, "free_carpenter_bench_blueprints", free_carpenter_bench_bps);
        set_kv_int(L, "free_mason_bench_blueprints", free_mason_bench_bps);
        set_kv_int(L, "built_benches", w.built_benches_count as i64);
        set_kv_int(L, "mason_bench_blueprints", w.mason_bench_blueprints_count as i64);
        set_kv_int(L, "built_mason_benches", w.built_mason_benches_count as i64);
        set_kv_int(L, "free_craft_benches", free_craft_benches);
        set_kv_int(L, "free_carpenter_craft_benches", free_carpenter_craft_benches);
        set_kv_int(L, "free_mason_craft_benches", free_mason_craft_benches);
        set_kv_int(L, "furnace_blueprints", w.furnace_blueprints_count as i64);
        set_kv_int(L, "built_furnaces", w.built_furnaces_count as i64);
        set_kv_int(L, "statue_blueprints", w.statue_blueprints_count as i64);
        set_kv_int(L, "built_statues", w.built_statues_count as i64);
        set_kv_int(L, "free_structure_blueprints", free_structure_bps);
        set_kv_int(L, "farm_cells", w.farm_cells_count as i64);
        set_kv_int(L, "farm_tasks", w.farm_tasks_count as i64);
        set_kv_int(L, "free_farm_tasks", free_farms);
        set_kv_int(L, "sapling_tasks", w.sapling_tasks_count as i64);
        set_kv_int(L, "planted_saplings", w.planted_saplings_count as i64);
        set_kv_int(L, "free_sapling_tasks", free_sapling_tasks);
        set_kv_int(L, "wood_wall_cost", WOOD_WALL_COST as i64);
        set_kv_int(L, "wood_bench_cost", WOOD_BENCH_COST as i64);
        set_kv_int(L, "mason_bench_stone_cost", MASON_BENCH_STONE_COST as i64);
        set_kv_int(L, "plank_floor_cost", PLANK_FLOOR_COST as i64);
        set_kv_int(L, "door_plank_cost", WOOD_DOOR_PLANK_COST as i64);
        set_kv_int(L, "furnace_brick_cost", FURNACE_BRICK_COST as i64);
        set_kv_int(L, "furnace_coal_cost", FURNACE_COAL_COST as i64);
        set_kv_int(L, "statue_brick_cost", STATUE_BRICK_COST as i64);
        set_kv_int(L, "workers_chop", workers_chop);
        set_kv_int(L, "workers_mine", workers_mine);
        set_kv_int(L, "workers_cut", workers_cut);
        set_kv_int(L, "workers_build", workers_build);
        set_kv_int(L, "workers_floor", workers_floor);
        set_kv_int(L, "workers_bench", workers_bench);
        set_kv_int(L, "workers_craft", workers_craft);
        set_kv_int(L, "workers_farm", workers_farm);
        set_kv_int(L, "workers_haul", workers_haul);
        set_kv_int(L, "workers_structure", workers_structure);
        set_kv_int(L, "workers_plant", workers_plant);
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
            lua_createtable(L, 0, 38);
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
            set_kv_bool(
                L,
                "carrying_planks",
                col.carry_amount > 0 && col.carrying_item.map_or(false, |k| k.is_plank()),
            );
            set_kv_bool(
                L,
                "carrying_stone",
                col.carry_amount > 0 && col.carrying_item == Some(FloorItemKind::Stone),
            );
            set_kv_bool(
                L,
                "carrying_bricks",
                col.carry_amount > 0 && col.carrying_item == Some(FloorItemKind::StoneBrick),
            );
            set_kv_bool(
                L,
                "carrying_door",
                col.carry_amount > 0 && col.carrying_item == Some(FloorItemKind::WoodenDoor),
            );
            set_kv_bool(
                L,
                "carrying_furnace",
                col.carry_amount > 0 && col.carrying_item == Some(FloorItemKind::FurnaceItem),
            );
            set_kv_bool(
                L,
                "carrying_statue",
                col.carry_amount > 0 && col.carrying_item == Some(FloorItemKind::StatueItem),
            );
            set_kv_bool(
                L,
                "carrying_sapling",
                col.carry_amount > 0 && col.carrying_item == Some(FloorItemKind::TreeSapling),
            );
            set_kv_int(L, "strength", col.stats.strength as i64);
            set_kv_int(L, "speed", col.stats.speed as i64);
            set_kv_int(L, "dexterity", col.stats.dexterity as i64);
            set_kv_int(L, "endurance", col.stats.endurance as i64);
            set_kv_int(L, "charisma", col.stats.charisma as i64);
            set_kv_int(L, "carry_capacity", col.stats.carry_capacity() as i64);
            set_kv_num(L, "morale_bonus", col.morale_bonus as f64);
            set_kv_bool(L, "has_lumberjack", col.has_profession(ProfessionKind::Lumberjack));
            set_kv_bool(L, "has_miner", col.has_profession(ProfessionKind::Miner));
            set_kv_bool(L, "has_farmer", col.has_profession(ProfessionKind::Farmer));
            set_kv_bool(L, "has_doctor", col.has_profession(ProfessionKind::Doctor));
            set_kv_bool(L, "has_hauler", col.has_profession(ProfessionKind::Hauler));
            set_kv_bool(L, "has_builder", col.has_profession(ProfessionKind::Builder));
            set_kv_bool(L, "has_cook", col.has_profession(ProfessionKind::Cook));
            set_kv_bool(L, "has_mason", col.has_profession(ProfessionKind::Mason));
            let tool_name = match col.equipped_tool {
                ToolKind::None => "none",
                ToolKind::Shovel => "shovel",
                ToolKind::Pickaxe => "pickaxe",
                ToolKind::Sword => "sword",
                ToolKind::Axe => "axe",
                ToolKind::Hoe => "hoe",
                ToolKind::Chisel => "chisel",
            };
            set_kv_str(L, "tool", tool_name);
            set_kv_bool(L, "is_leader", Some(col.id) == w.leader_id);
            set_kv_bool(L, "awaiting_order", !col.order_confirmed && Some(col.id) != w.leader_id);
            set_kv_bool(L, "relaying_order", col.intent == ColonistIntent::RelayOrder);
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
                ColonistIntent::BuildFloor => "build_floor",
                ColonistIntent::BuildBench => "build_bench",
                ColonistIntent::CraftCarpenter => "craft_carpenter",
                ColonistIntent::RelayOrder => "relay_order",
                ColonistIntent::BuildStructure => "build_structure",
                ColonistIntent::PlantTree => "plant_tree",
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
            "tool" | "axe" | "pickaxe" | "hoe" | "shovel" | "sword" | "chisel"
        ) {
            let wanted_tool = match kind.as_str() {
                "axe" => Some(ToolKind::Axe),
                "pickaxe" => Some(ToolKind::Pickaxe),
                "hoe" => Some(ToolKind::Hoe),
                "shovel" => Some(ToolKind::Shovel),
                "sword" => Some(ToolKind::Sword),
                "chisel" => Some(ToolKind::Chisel),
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
        if kind == "wall_blueprint" || kind == "door_blueprint" {
            let target_state = if kind == "door_blueprint" {
                WallState::DoorBlueprint
            } else {
                WallState::WoodBlueprint
            };
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, wc) in w.walls.iter().enumerate() {
                if wc.state != target_state || wc.reserved_by.is_some() {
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
        if kind == "floor_blueprint" {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, fc) in w.floors.iter().enumerate() {
                if fc.state != FloorState::WoodPlankBlueprint || fc.reserved_by.is_some() {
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
        if matches!(
            kind.as_str(),
            "bench_blueprint" | "carpenter_bench_blueprint" | "mason_bench_blueprint"
        ) {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for b in &w.benches {
                if b.state != BenchState::Blueprint || b.reserved_by.is_some() {
                    continue;
                }
                if kind == "carpenter_bench_blueprint"
                    && (b.kind != BenchKind::Carpenter || w.wood < WOOD_BENCH_COST)
                {
                    continue;
                }
                if kind == "mason_bench_blueprint"
                    && (b.kind != BenchKind::Mason || w.stone < MASON_BENCH_STONE_COST)
                {
                    continue;
                }
                if kind == "bench_blueprint" {
                    let ok_mat = match b.kind {
                        BenchKind::Carpenter => w.wood >= WOOD_BENCH_COST,
                        BenchKind::Mason => w.stone >= MASON_BENCH_STONE_COST,
                    };
                    if !ok_mat {
                        continue;
                    }
                }
                let d2 = (b.x - x).powi(2) + (b.y - y).powi(2);
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, b.id, b.x, b.y));
                }
            }
            return best.map(|(_, id, bx, by)| (id, bx, by));
        }
        if matches!(
            kind.as_str(),
            "craft_bench" | "carpenter_craft_bench" | "mason_craft_bench"
        ) {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for b in &w.benches {
                if b.state != BenchState::Built
                    || b.reserved_by.is_some()
                    || (!b.auto_craft && b.queued_orders <= 0)
                {
                    continue;
                }
                if kind == "carpenter_craft_bench" && b.kind != BenchKind::Carpenter {
                    continue;
                }
                if kind == "mason_craft_bench" && b.kind != BenchKind::Mason {
                    continue;
                }
                if !recipe_has_ingredients(w, b.active_recipe) {
                    continue;
                }
                let d2 = (b.x - x).powi(2) + (b.y - y).powi(2);
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, b.id, b.x, b.y));
                }
            }
            return best.map(|(_, id, bx, by)| (id, bx, by));
        }
        if matches!(
            kind.as_str(),
            "structure_blueprint" | "furnace_blueprint" | "statue_blueprint"
        ) {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, sc) in w.structures.iter().enumerate() {
                if sc.reserved_by.is_some() {
                    continue;
                }
                let match_kind = match kind.as_str() {
                    "furnace_blueprint" => sc.state == StructureState::FurnaceBlueprint,
                    "statue_blueprint" => sc.state == StructureState::StatueBlueprint,
                    _ => matches!(
                        sc.state,
                        StructureState::FurnaceBlueprint | StructureState::StatueBlueprint
                    ),
                };
                if !match_kind || !structure_has_materials(w, sc.state) {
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
        if kind == "sapling_task" {
            if w.tree_saplings <= 0 {
                return None;
            }
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, sp) in w.sapling_plots.iter().enumerate() {
                if !sp.active || sp.planted || sp.reserved_by.is_some() {
                    continue;
                }
                let gx = idx % w.grid_w;
                let gy = idx / w.grid_w;
                if w.has_tree_on_tile(gx, gy) {
                    continue;
                }
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let d2 = (wx - x).powi(2) + (wy - y).powi(2);
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, (idx + 1) as u32, wx, wy));
                }
            }
            return best.map(|(_, id, wx, wy)| (id, wx, wy));
        }
        if kind == "order_target" {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for c in &w.colonists {
                if Some(c.id) == w.leader_id || c.order_confirmed {
                    continue;
                }
                let is_work_intent = matches!(
                    c.intent,
                    ColonistIntent::GatherWood
                        | ColonistIntent::GatherStone
                        | ColonistIntent::GatherFood
                        | ColonistIntent::CutShrub
                        | ColonistIntent::BuildWall
                        | ColonistIntent::BuildFloor
                        | ColonistIntent::BuildBench
                        | ColonistIntent::CraftCarpenter
                        | ColonistIntent::TendFarm
                        | ColonistIntent::BuildStructure
                        | ColonistIntent::PlantTree
                        | ColonistIntent::EquipTool
                        | ColonistIntent::PickupItem
                );
                if !is_work_intent {
                    continue;
                }
                let already_targeted = w.colonists.iter().any(|l| {
                    l.intent == ColonistIntent::RelayOrder && l.target_colonist_id == Some(c.id)
                });
                if already_targeted {
                    continue;
                }
                let d2 = (c.x - x).powi(2) + (c.y - y).powi(2);
                if best.map_or(true, |(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, c.id, c.x, c.y));
                }
            }
            return best.map(|(_, id, cx, cy)| (id, cx, cy));
        }
        if kind == "farm_task" {
            let mut best: Option<(u8, f32, u32, f32, f32)> = None;
            for (idx, fc) in w.farm_plots.iter().enumerate() {
                if !fc.active || fc.reserved_by.is_some() {
                    continue;
                }
                let priority = match fc.stage {
                    CropStage::Mature => 0u8,
                    CropStage::Untilled => {
                        if w.seed_count_for(fc.crop) <= 0 {
                            continue;
                        }
                        1u8
                    }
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

        // Reparto inteligente anti-aglomeración sobre árboles/menas/arbustos ya atendidos
        let mut best: Option<(f32, u32, f32, f32)> = None;
        for prop in &w.props {
            let matches = match kind.as_str() {
                "tree" | "designated_tree" | "wood" => {
                    prop.kind == PropKind::Tree && prop.designated
                }
                "ore" | "stone" | "designated_ore" => {
                    (prop.kind == PropKind::OreVein
                        || (prop.kind == PropKind::Resource && prop.subtype == 1))
                        && prop.designated
                }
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
            let targeted_by = w
                .colonists
                .iter()
                .filter(|c| c.target_prop_id == Some(prop.id))
                .count() as f32;
            let crowd_penalty = (1.0 + targeted_by * 5.0).powi(2);
            let score = ((prop.x - x).powi(2) + (prop.y - y).powi(2)) * crowd_penalty;
            if best.map_or(true, |(bd2, _, _, _)| score < bd2) {
                best = Some((score, prop.id, prop.x, prop.y));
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
            "build_floor" => ColonistIntent::BuildFloor,
            "build_bench" => ColonistIntent::BuildBench,
            "craft_carpenter" => ColonistIntent::CraftCarpenter,
            "tend_farm" => ColonistIntent::TendFarm,
            "build_structure" => ColonistIntent::BuildStructure,
            "plant_tree" => ColonistIntent::PlantTree,
            "relay_order" => ColonistIntent::RelayOrder,
            "wander" => ColonistIntent::Wander,
            _ => ColonistIntent::Idle,
        };

        let Some(col_idx) = w.colonists.iter().position(|c| c.id == cid) else {
            return;
        };

        if !tool_compatible_with_intent(w.colonists[col_idx].equipped_tool, intended) {
            return;
        }

        // Liberación unificada de cualquier reserva previa del colono
        w.release_colonist_reservations(col_idx);

        // Las órdenes de trabajo asignadas a no-líderes esperan entrega personal del Líder
        let is_leader = Some(cid) == w.leader_id;
        let requires_leader_relay = !is_leader
            && matches!(
                intended,
                ColonistIntent::GatherWood
                    | ColonistIntent::GatherStone
                    | ColonistIntent::GatherFood
                    | ColonistIntent::CutShrub
                    | ColonistIntent::BuildWall
                    | ColonistIntent::BuildFloor
                    | ColonistIntent::BuildBench
                    | ColonistIntent::CraftCarpenter
                    | ColonistIntent::TendFarm
                    | ColonistIntent::BuildStructure
                    | ColonistIntent::PlantTree
                    | ColonistIntent::EquipTool
                    | ColonistIntent::PickupItem
            );

        match intended {
            ColonistIntent::RelayOrder => {
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_colonist_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = true;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::EquipTool | ColonistIntent::PickupItem => {
                if let Some(it) = w.floor_items.iter_mut().find(|i| i.id == target_id) {
                    it.reserved_by = Some(cid);
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_item_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_prop_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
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
                let ok = w.walls.get_mut(widx).map_or(false, |wc| {
                    if matches!(
                        wc.state,
                        WallState::WoodBlueprint | WallState::DoorBlueprint
                    ) && wc.reserved_by.is_none()
                    {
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
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::BuildFloor => {
                if target_id == 0 {
                    return;
                }
                let flidx = (target_id - 1) as usize;
                let ok = w.floors.get_mut(flidx).map_or(false, |fc| {
                    if fc.state == FloorState::WoodPlankBlueprint && fc.reserved_by.is_none() {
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
                col.target_floor_tile = Some(flidx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::BuildBench | ColonistIntent::CraftCarpenter => {
                if target_id == 0 {
                    return;
                }
                let wanted_state = if intended == ColonistIntent::BuildBench {
                    BenchState::Blueprint
                } else {
                    BenchState::Built
                };
                let ok = w
                    .benches
                    .iter_mut()
                    .find(|b| b.id == target_id)
                    .map_or(false, |b| {
                        if b.state == wanted_state && b.reserved_by.is_none() {
                            b.reserved_by = Some(cid);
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
                col.target_bench_id = Some(target_id);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::BuildStructure => {
                if target_id == 0 {
                    return;
                }
                let sidx = (target_id - 1) as usize;
                let ok = w.structures.get_mut(sidx).map_or(false, |sc| {
                    if matches!(
                        sc.state,
                        StructureState::FurnaceBlueprint | StructureState::StatueBlueprint
                    ) && sc.reserved_by.is_none()
                    {
                        sc.reserved_by = Some(cid);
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
                col.target_structure_tile = Some(sidx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::PlantTree => {
                if target_id == 0 {
                    return;
                }
                let spidx = (target_id - 1) as usize;
                let ok = w.sapling_plots.get_mut(spidx).map_or(false, |sp| {
                    if sp.active && !sp.planted && sp.reserved_by.is_none() {
                        sp.reserved_by = Some(cid);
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
                col.target_sapling_tile = Some(spidx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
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
                let ok = w.farm_plots.get_mut(fidx).map_or(false, |fc| {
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
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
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
                col.order_confirmed = true;
                col.order_wait_timer = 0.0;
                col.target_x = land_x;
                col.target_y = land_y;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target =
                    ((land_x - col.x).powi(2) + (land_y - col.y).powi(2)).sqrt();
            }
            _ => {
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_prop_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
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

/// Registra la tabla global `colony` con todas las funciones disponibles para Lua 5.5.1.
pub(super) unsafe fn register_colony_api(L: *mut lua_State) {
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
