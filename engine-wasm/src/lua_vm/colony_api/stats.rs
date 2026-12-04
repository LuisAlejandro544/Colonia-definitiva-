// lua_vm/colony_api/stats.rs — Lectura de estadísticas globales y lista de colonos para Lua 5.5.1:
// implementa `colony.get_stats()` y `colony.get_colonists()` con stock, hidratación, suministros y profesiones.

#![allow(non_snake_case)]

use std::os::raw::c_int;

use crate::pixel_art::ToolKind;
use crate::world::{
    BenchKind, BenchState, ColonistIntent, CropStage, FloorItemKind, FloorState, ProfessionKind,
    WallState, FURNACE_BRICK_COST, FURNACE_COAL_COST, MASON_BENCH_STONE_COST, PLANK_FLOOR_COST,
    STATUE_BRICK_COST, WOOD_BENCH_COST, WOOD_DOOR_PLANK_COST, WOOD_WALL_COST,
};

use super::super::ffi::{
    lua_State, lua_createtable, lua_seti, set_kv_bool, set_kv_int, set_kv_num, set_kv_str,
};
use super::{bench_craft_inputs_ready, pick_best_supply_job, with_world};

/// Expone a Lua la tabla de estadísticas en tiempo real de recursos, tareas listas y sed/hidratación.
pub(super) unsafe extern "C" fn lua_colony_get_stats(L: *mut lua_State) -> c_int {
    unsafe { lua_createtable(L, 0, 72) };
    with_world(|w| unsafe {
        let free_walls = w
            .walls
            .iter()
            .filter(|wc| {
                wc.state == WallState::WoodBlueprint
                    && wc.reserved_by.is_none()
                    && wc.is_material_ready()
            })
            .count() as i64;
        let free_doors = w
            .walls
            .iter()
            .filter(|wc| {
                wc.state == WallState::DoorBlueprint
                    && wc.reserved_by.is_none()
                    && wc.is_material_ready()
            })
            .count() as i64;
        let free_floors = w
            .floors
            .iter()
            .filter(|fc| {
                fc.state == FloorState::WoodPlankBlueprint
                    && fc.reserved_by.is_none()
                    && fc.is_material_ready()
            })
            .count() as i64;
        let free_carpenter_bench_bps = w
            .benches
            .iter()
            .filter(|b| {
                b.kind == BenchKind::Carpenter
                    && b.state == BenchState::Blueprint
                    && b.reserved_by.is_none()
                    && b.is_build_material_ready()
            })
            .count() as i64;
        let free_mason_bench_bps = w
            .benches
            .iter()
            .filter(|b| {
                b.kind == BenchKind::Mason
                    && b.state == BenchState::Blueprint
                    && b.reserved_by.is_none()
                    && b.is_build_material_ready()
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
                    && bench_craft_inputs_ready(b)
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
                    && bench_craft_inputs_ready(b)
            })
            .count() as i64;
        let free_craft_benches = free_carpenter_craft_benches + free_mason_craft_benches;
        let free_structure_bps = w
            .structures
            .iter()
            .filter(|sc| sc.reserved_by.is_none() && sc.is_material_ready())
            .count() as i64;
        let free_supply_build_jobs =
            if pick_best_supply_job(w, w.refuge_x, w.refuge_y, "build").is_some() {
                1
            } else {
                0
            };
        let free_supply_bench_jobs =
            if pick_best_supply_job(w, w.refuge_x, w.refuge_y, "bench").is_some() {
                1
            } else {
                0
            };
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
                            | ColonistIntent::SupplyBuild
                            | ColonistIntent::SupplyBench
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
        let mut workers_supply_build = 0i64;
        let mut workers_supply_bench = 0i64;
        let mut workers_drink = 0i64;
        let mut thirsty_colonists = 0i64;
        for c in &w.colonists {
            if c.hydration < 0.36 {
                thirsty_colonists += 1;
            }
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
                ColonistIntent::SupplyBuild => workers_supply_build += 1,
                ColonistIntent::SupplyBench => workers_supply_bench += 1,
                ColonistIntent::DrinkWater => workers_drink += 1,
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
        set_kv_int(L, "free_supply_build_jobs", free_supply_build_jobs);
        set_kv_int(L, "free_supply_bench_jobs", free_supply_bench_jobs);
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
        set_kv_int(L, "workers_supply_build", workers_supply_build);
        set_kv_int(L, "workers_supply_bench", workers_supply_bench);
        set_kv_int(L, "workers_drink", workers_drink);
        set_kv_int(L, "thirsty_colonists", thirsty_colonists);
        set_kv_int(L, "cycle", w.cycle as i64);
        set_kv_num(L, "time_of_day", w.time_of_day as f64);
        set_kv_int(L, "colonist_count", w.colonists.len() as i64);
    });
    1
}

/// Expone a Lua la lista completa de colonos con sus atributos, carga, hidratación, herramienta y estado.
pub(super) unsafe extern "C" fn lua_colony_get_colonists(L: *mut lua_State) -> c_int {
    with_world(|w| unsafe {
        lua_createtable(L, w.colonists.len() as c_int, 0);
        for (i, col) in w.colonists.iter().enumerate() {
            lua_createtable(L, 0, 40);
            set_kv_int(L, "id", col.id as i64);
            set_kv_str(L, "name", &col.name);
            set_kv_str(L, "role", &col.role);
            set_kv_num(L, "x", col.x as f64);
            set_kv_num(L, "y", col.y as f64);
            set_kv_num(L, "home_x", col.home_x as f64);
            set_kv_num(L, "home_y", col.home_y as f64);
            set_kv_num(L, "energy", col.energy as f64);
            set_kv_num(L, "hydration", col.hydration as f64);
            set_kv_int(L, "carrying", col.carry_amount as i64);
            set_kv_bool(
                L,
                "carrying_wood",
                col.carry_amount > 0 && col.carrying_item.is_some_and(|k| k.is_wood()),
            );
            set_kv_bool(
                L,
                "carrying_planks",
                col.carry_amount > 0 && col.carrying_item.is_some_and(|k| k.is_plank()),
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
                ColonistIntent::DrinkWater => "drink_water",
                ColonistIntent::SupplyBuild => "supply_build",
                ColonistIntent::SupplyBench => "supply_bench",
            };
            set_kv_str(L, "state", st);
            lua_seti(L, -2, (i + 1) as i64);
        }
    })
    .unwrap_or_else(|| unsafe { lua_createtable(L, 0, 0) });
    1
}
