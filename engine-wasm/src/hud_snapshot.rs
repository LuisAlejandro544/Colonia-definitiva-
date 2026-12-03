// hud_snapshot.rs — Serialización JSON de la instantánea de estado del motor hacia el HUD React.
// Incluye estadísticas de colonos, inspector de Mesa del Carpintero, contadores de tablones,
// vasos, cubos, puertas, barriles y suelos construidos.

use crate::lua_vm::LuaVm;
use crate::pixel_art::ColonistAnim;
use crate::world::{
    map_dimensions_for_code, BenchState, ColonistIntent, LeaderCriterion, ProfessionEntry, World,
    FOCUS_NODES,
};

/// Construye la instantánea JSON completa de estado del mundo y la VM Lua para React.
pub fn build_hud_json(world: &World, lua: &LuaVm) -> String {
    let sel = world
        .selected_colonist_id
        .and_then(|id| world.colonists.iter().find(|c| c.id == id));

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
            ColonistIntent::BuildWall => "Construyendo",
            ColonistIntent::TendFarm => "Cultivando",
            ColonistIntent::CutShrub => "Cortando arbusto",
            ColonistIntent::BuildFloor => "Colocando suelo",
            ColonistIntent::BuildBench => "Montando carpintería",
            ColonistIntent::CraftCarpenter => "Carpintería",
            ColonistIntent::RelayOrder => "Transmitiendo orden",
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
        let stats_json = format!(
            r#"{{"strength":{},"speed":{},"dexterity":{},"endurance":{},"charisma":{},"carryCapacity":{},"movePct":{},"workPct":{},"craftPct":{},"moraleBonusPct":{}}}"#,
            c.stats.strength,
            c.stats.speed,
            c.stats.dexterity,
            c.stats.endurance,
            c.stats.charisma,
            c.stats.carry_capacity(),
            (c.stats.move_multiplier() * 100.0).round() as i32,
            (c.stats.physical_work_multiplier() * 100.0).round() as i32,
            (c.stats.craft_work_multiplier() * 100.0).round() as i32,
            (c.morale_bonus * 100.0).round() as i32
        );
        let is_leader = Some(c.id) == world.leader_id;
        let awaiting_order = !c.order_confirmed && !is_leader;
        let relaying_order = c.intent == ColonistIntent::RelayOrder;
        format!(
            r#"{{"id":{},"name":"{}","role":"{}","task":"{}","anim":"{}","tool":"{}","energy":{:.2},"carrying":{},"carryingLabel":{},"isLeader":{},"awaitingOrder":{},"relayingOrder":{},"maxProfessions":5,"stats":{},"professions":[{}]}}"#,
            c.id,
            c.name,
            c.role,
            task_label,
            anim_label,
            c.equipped_tool.label_es(),
            c.energy,
            c.carry_amount,
            carrying_label,
            is_leader,
            awaiting_order,
            relaying_order,
            stats_json,
            profs_json
        )
    } else {
        "null".to_string()
    };

    let sel_farm_json = if let Some(idx) = world.selected_farm_tile {
        if let Some(fc) = world.farm_plots.get(idx).filter(|f| f.active) {
            let zone_cells = world.count_connected_farm_cells(idx);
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

    let sel_bench_json = if let Some(bid) = world.selected_bench_id {
        if let Some(b) = world.benches.iter().find(|b| b.id == bid) {
            let built = b.state == BenchState::Built;
            let pct = if built {
                ((b.craft_progress / b.active_recipe.work_time()) * 100.0).round() as i32
            } else {
                ((b.build_progress / 1.5) * 100.0).round() as i32
            };
            format!(
                r#"{{"id":{},"built":{},"recipeCode":{},"recipeName":"{}","autoCraft":{},"queuedOrders":{},"progressPct":{}}}"#,
                b.id,
                built,
                b.active_recipe as u8,
                b.active_recipe.label_es(),
                b.auto_craft,
                b.queued_orders,
                pct.clamp(0, 100)
            )
        } else {
            "null".to_string()
        }
    } else {
        "null".to_string()
    };

    let logs = lua
        .take_logs()
        .into_iter()
        .map(|s| format!("\"{}\"", escape_json(&s)))
        .collect::<Vec<_>>()
        .join(",");

    let lua_err = match &lua.last_error {
        Some(e) => format!("\"{}\"", escape_json(e)),
        None => "null".to_string(),
    };

    let (_, _, map_size_label) = map_dimensions_for_code(world.map_size_code);
    let cname = escape_json(&world.colony_name);
    let biome_name = escape_json(world.biome.label_es());
    let camera_biome = escape_json(world.camera_biome_label());

    let leader_col = world
        .leader_id
        .and_then(|lid| world.colonists.iter().find(|c| c.id == lid))
        .or_else(|| world.colonists.first());
    let leader_json = if let Some(lc) = leader_col {
        let stat_val = match world.leader_criterion {
            LeaderCriterion::Strongest => lc.stats.strength,
            LeaderCriterion::Charismatic => lc.stats.charisma,
            LeaderCriterion::Enduring => lc.stats.endurance,
        };
        format!(
            r#"{{"id":{},"name":"{}","criterion":{},"criterionLabel":"{}","statValue":{},"ordersRelayed":{}}}"#,
            lc.id,
            escape_json(&lc.name),
            world.leader_criterion as u8,
            world.leader_criterion.label_es(),
            stat_val,
            world.focus_tree.orders_relayed
        )
    } else {
        r#"{"id":0,"name":"Sin líder","criterion":0,"criterionLabel":"Más Fuerte","statValue":0,"ordersRelayed":0}"#.to_string()
    };

    let active_focus_cost = world
        .focus_tree
        .active_node
        .and_then(|nid| FOCUS_NODES.get(nid as usize))
        .map_or(0.0, |d| d.cost);
    let active_node_json = match world.focus_tree.active_node {
        Some(id) => id.to_string(),
        None => "null".to_string(),
    };
    let nodes_json = FOCUS_NODES
        .iter()
        .map(|node| {
            let prereq_json = match node.prereq {
                Some(p) => p.to_string(),
                None => "null".to_string(),
            };
            format!(
                r#"{{"id":{},"name":"{}","desc":"{}","cost":{:.1},"prereq":{},"unlocked":{},"available":{},"active":{}}}"#,
                node.id,
                escape_json(node.name),
                escape_json(node.desc),
                node.cost,
                prereq_json,
                world.focus_tree.is_unlocked(node.id),
                world.focus_tree.can_select(node.id),
                world.focus_tree.active_node == Some(node.id)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let focus_json = format!(
        r#"{{"activeNodeId":{},"unlockedMask":{},"progress":{:.1},"cost":{:.1},"totalXp":{},"autoEnabled":{},"nodes":[{}]}}"#,
        active_node_json,
        world.focus_tree.unlocked_mask,
        world.focus_tree.progress,
        active_focus_cost,
        world.focus_tree.total_xp,
        world.focus_tree.auto_enabled,
        nodes_json
    );

    format!(
        r#"{{"seed":{},"colonyName":"{}","biomeName":"{}","cameraBiome":"{}","mapSizeCode":{},"mapSizeLabel":"{}","gridW":{},"gridH":{},"wood":{},"woodOak":{},"woodPine":{},"woodWillow":{},"woodPalm":{},"sticks":{},"stone":{},"food":{},"potatoes":{},"carrots":{},"potatoSeeds":{},"carrotSeeds":{},"planks":{},"cups":{},"buckets":{},"craftedDoors":{},"barrels":{},"looseItems":{},"storedItems":{},"storageCells":{},"designatedTrees":{},"designatedOres":{},"designatedShrubs":{},"wallBlueprints":{},"builtWalls":{},"doorBlueprints":{},"builtDoors":{},"floorBlueprints":{},"builtFloors":{},"benchBlueprints":{},"builtBenches":{},"farmCells":{},"farmTasks":{},"cycle":{},"timeOfDay":{:.3},"colonists":{},"refugeX":{:.1},"refugeY":{:.1},"camX":{:.1},"camY":{:.1},"zoom":{:.2},"leader":{},"focusTree":{},"selected":{},"selectedFarm":{},"selectedBench":{},"luaLogs":[{}],"luaError":{}}}"#,
        world.seed,
        cname,
        biome_name,
        camera_biome,
        world.map_size_code,
        map_size_label,
        world.grid_w,
        world.grid_h,
        world.wood,
        world.wood_oak,
        world.wood_pine,
        world.wood_willow,
        world.wood_palm,
        world.sticks,
        world.stone,
        world.food,
        world.potatoes,
        world.carrots,
        world.potato_seeds,
        world.carrot_seeds,
        world.planks,
        world.cups,
        world.buckets,
        world.crafted_doors,
        world.barrels,
        world.loose_items_count,
        world.stored_items_count,
        world.storage_cells_count,
        world.designated_trees_count,
        world.designated_ores_count,
        world.designated_shrubs_count,
        world.wall_blueprints_count,
        world.built_walls_count,
        world.door_blueprints_count,
        world.built_doors_count,
        world.floor_blueprints_count,
        world.built_floors_count,
        world.bench_blueprints_count,
        world.built_benches_count,
        world.farm_cells_count,
        world.farm_tasks_count,
        world.cycle,
        world.time_of_day,
        world.colonists.len(),
        world.refuge_x,
        world.refuge_y,
        world.cam_x,
        world.cam_y,
        world.zoom,
        leader_json,
        focus_json,
        sel_json,
        sel_farm_json,
        sel_bench_json,
        logs,
        lua_err
    )
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
