// hud_snapshot.rs — Serialización JSON de la instantánea de estado del motor hacia el HUD React.
// Incluye estadísticas de colonos, inspector de Mesa del Carpintero, contadores de tablones,
// vasos, cubos, puertas, barriles y suelos construidos.

use crate::lua_vm::LuaVm;
use crate::pixel_art::ColonistAnim;
use crate::world::{
    map_dimensions_for_code, BenchKind, BenchState, ColonistIntent, FloorState, LeaderCriterion,
    ProfessionEntry, PropKind, StructureState, TileKind, WallState, World, FOCUS_NODES,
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
            ColonistIntent::BuildBench => "Montando taller",
            ColonistIntent::CraftCarpenter => "En el taller",
            ColonistIntent::RelayOrder => "Transmitiendo orden",
            ColonistIntent::BuildStructure => "Erigiendo mampostería",
            ColonistIntent::PlantTree => "Plantando brote",
            ColonistIntent::DrinkWater => "Bebiendo agua",
            ColonistIntent::SupplyBuild => "Abasteciendo obra",
            ColonistIntent::SupplyBench => "Llevando insumos",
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
            r#"{{"id":{},"name":"{}","role":"{}","task":"{}","anim":"{}","tool":"{}","energy":{:.2},"hydration":{:.2},"carrying":{},"carryingLabel":{},"isLeader":{},"awaitingOrder":{},"relayingOrder":{},"maxProfessions":5,"stats":{},"professions":[{}]}}"#,
            c.id,
            c.name,
            c.role,
            task_label,
            anim_label,
            c.equipped_tool.label_es(),
            c.energy,
            c.hydration,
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
                let total_build = match b.kind {
                    BenchKind::Carpenter => 1.5,
                    BenchKind::Mason => 1.6,
                };
                ((b.build_progress / total_build) * 100.0).round() as i32
            };
            let rot = b.rotation % 4;
            let rot_label = match rot {
                0 => "Sur",
                1 => "Este",
                2 => "Norte",
                _ => "Oeste",
            };
            format!(
                r#"{{"id":{},"kind":{},"built":{},"rotation":{},"rotationLabel":"{}","buildDelivered":{},"buildRequired":{},"craftInputStock":{},"craftInputRequired":{},"craftInputLabel":"{}","recipeCode":{},"recipeName":"{}","autoCraft":{},"queuedOrders":{},"progressPct":{},"durability":{},"maxDurability":{}}}"#,
                b.id,
                b.kind as u8,
                built,
                rot,
                rot_label,
                b.build_delivered,
                b.build_required(),
                b.craft_input_stock,
                b.active_recipe.ingredient_cost(),
                escape_json(b.active_recipe.ingredient_kind().label_es()),
                b.active_recipe as u8,
                b.active_recipe.label_es(),
                b.auto_craft,
                b.queued_orders,
                pct.clamp(0, 100),
                b.durability,
                b.max_durability
            )
        } else {
            "null".to_string()
        }
    } else {
        "null".to_string()
    };

    let sel_object_json = if let Some(iid) = world.selected_item_id {
        if let Some(it) = world.floor_items.iter().find(|i| i.id == iid) {
            format!(
                r#"{{"name":"{}","category":"{}","durability":{},"maxDurability":{},"usage":"{}","recipeHint":"{}","amount":{},"inStorage":{},"materialStatus":null}}"#,
                escape_json(it.kind.label_es()),
                escape_json(it.kind.category_es()),
                it.durability,
                it.max_durability,
                escape_json(it.kind.usage_es()),
                escape_json(it.kind.recipe_hint_es()),
                it.amount,
                it.in_storage
            )
        } else {
            "null".to_string()
        }
    } else if let Some(sidx) = world.selected_structure_tile {
        match world
            .structures
            .get(sidx)
            .map(|s| (s.state, s.durability, s.max_durability, s.delivered_materials))
        {
            Some((StructureState::Furnace, dur, max_d, _)) => format!(
                r#"{{"name":"Horno de piedra","category":"Estructura utilitaria","durability":{},"maxDurability":{},"usage":"Emite calor y chispas que aumentan el confort de la colonia (+10% recuperación al dormir por horno).","recipeHint":"Mesa de Cantero: 4 Ladrillos → Horno portátil + emplazar con Horno","amount":1,"inStorage":false,"materialStatus":null}}"#,
                dur,
                max_d.max(400)
            ),
            Some((StructureState::FurnaceBlueprint, _, max_d, deliv)) => format!(
                r#"{{"name":"Plano de Horno de piedra","category":"Plano de estructura","durability":0,"maxDurability":{},"usage":"Los transportistas deben llevar 1 Horno portátil fabricado en la Mesa de Cantero antes de instalarlo.","recipeHint":"Mesa de Cantero: 4 Ladrillos → 1 Horno portátil","amount":1,"inStorage":false,"materialStatus":"{} / 1 Horno portátil"}}"#,
                max_d.max(400),
                deliv
            ),
            Some((StructureState::Statue, dur, max_d, _)) => format!(
                r#"{{"name":"Estatua tallada","category":"Monumento cultural","durability":{},"maxDurability":{},"usage":"Irradia un aura moral positiva (+12%) que inspira y acelera a los colonos cercanos (<160 px).","recipeHint":"Mesa de Cantero: 5 Ladrillos → Estatua portátil + emplazar con Estatua","amount":1,"inStorage":false,"materialStatus":null}}"#,
                dur,
                max_d.max(500)
            ),
            Some((StructureState::StatueBlueprint, _, max_d, deliv)) => format!(
                r#"{{"name":"Plano de Estatua tallada","category":"Plano de estructura","durability":0,"maxDurability":{},"usage":"Los transportistas deben llevar 1 Estatua portátil tallada en la Mesa de Cantero antes de erigirla.","recipeHint":"Mesa de Cantero: 5 Ladrillos → 1 Estatua portátil","amount":1,"inStorage":false,"materialStatus":"{} / 1 Estatua portátil"}}"#,
                max_d.max(500),
                deliv
            ),
            _ => "null".to_string(),
        }
    } else if let Some(widx) = world.selected_wall_tile {
        match world.walls.get(widx).map(|w| {
            (
                w.state,
                w.durability,
                w.max_durability,
                w.delivered_materials,
                w.delivered_door,
                w.required_materials(),
            )
        }) {
            Some((WallState::WoodWall, dur, max_d, _, _, _)) => format!(
                r#"{{"name":"Pared de troncos","category":"Construcción defensiva","durability":{},"maxDurability":{},"usage":"Cierra habitaciones, protege contra intrusiones y encauza rutas alrededor de la colonia.","recipeHint":"Construcción directa: 3 Madera por segmento","amount":1,"inStorage":false,"materialStatus":null}}"#,
                dur,
                max_d.max(260)
            ),
            Some((WallState::WoodBlueprint, _, max_d, deliv, _, req)) => format!(
                r#"{{"name":"Plano de Pared de troncos","category":"Plano de construcción","durability":0,"maxDurability":{},"usage":"Los transportistas llevarán 3 de Madera a pie de obra para que el constructor levante este muro.","recipeHint":"3 Madera por segmento","amount":1,"inStorage":false,"materialStatus":"{} / {} Madera"}}"#,
                max_d.max(260),
                deliv,
                req
            ),
            Some((WallState::WoodDoor, dur, max_d, _, _, _)) => format!(
                r#"{{"name":"Puerta de madera","category":"Acceso y paso","durability":{},"maxDurability":{},"usage":"Se integra en muros de troncos y se abre automáticamente cuando se acerca un colono.","recipeHint":"1 Puerta portátil de carpintería o 3 Tablones","amount":1,"inStorage":false,"materialStatus":null}}"#,
                dur,
                max_d.max(220)
            ),
            Some((WallState::DoorBlueprint, _, max_d, deliv, deliv_door, req)) => {
                let mat_s = if deliv_door {
                    "1 / 1 Puerta portátil".to_string()
                } else {
                    format!("{deliv} / {req} Tablones o 1 Puerta")
                };
                format!(
                    r#"{{"name":"Plano de Puerta de madera","category":"Plano de construcción","durability":0,"maxDurability":{},"usage":"Puerta en obra; los transportistas traerán 1 Puerta portátil o 3 Tablones antes del montaje.","recipeHint":"1 Puerta portátil o 3 Tablones","amount":1,"inStorage":false,"materialStatus":"{}"}}"#,
                    max_d.max(220),
                    mat_s
                )
            }
            _ => "null".to_string(),
        }
    } else if let Some(pid) = world.selected_prop_id {
        if let Some(p) = world.props.iter().find(|p| p.id == pid) {
            let (pname, pcat, pdur, pmax, pusage, phint) = match p.kind {
                PropKind::Tree => (
                    "Árbol maduro",
                    "Flora silvestre",
                    (p.amount.max(0) * 25).min(100),
                    100,
                    "Aporta madera según el bioma y suelta 1 brote replantable al terminar la tala.",
                    "Designar con Talar (Hacha recomendada)",
                ),
                PropKind::OreVein if p.subtype == 0 => (
                    "Veta de carbón",
                    "Recurso mineral",
                    (p.amount.max(0) * 20).min(100),
                    100,
                    "Depósito mineral oscuro que entrega carbón al minarse con Pico o Cincel.",
                    "Designar con Minar (Pico o Cincel)",
                ),
                PropKind::OreVein => (
                    "Veta rocosa",
                    "Recurso mineral",
                    (p.amount.max(0) * 20).min(100),
                    100,
                    "Afloramiento rocoso que provee piedra para mesas de cantero y ladrillos.",
                    "Designar con Minar (Pico recomendado)",
                ),
                PropKind::Shrub => (
                    "Arbusto silvestre",
                    "Flora silvestre",
                    (p.amount.max(0) * 15).min(100),
                    100,
                    "Entrega bayas alimenticias, palos secos y semillas o brotes al cortarlo.",
                    "Designar con Cortar",
                ),
                PropKind::Resource => (
                    "Depósito natural",
                    "Recurso del entorno",
                    (p.amount.max(0) * 20).min(100),
                    100,
                    "Material natural recolectable presente en la superficie del bioma.",
                    "Designar para recolección",
                ),
                PropKind::Refuge => (
                    "Hoguera del Refugio",
                    "Núcleo de la colonia",
                    500,
                    500,
                    "Punto central de abrigo donde los colonos duermen para recuperar energía.",
                    "Estructura fundacional del asentamiento",
                ),
            };
            format!(
                r#"{{"name":"{}","category":"{}","durability":{},"maxDurability":{},"usage":"{}","recipeHint":"{}","amount":{},"inStorage":false,"materialStatus":null}}"#,
                pname,
                pcat,
                pdur,
                pmax,
                escape_json(pusage),
                escape_json(phint),
                p.amount.max(1)
            )
        } else {
            "null".to_string()
        }
    } else if let Some(flidx) = world.selected_floor_tile {
        match world
            .floors
            .get(flidx)
            .map(|f| (f.state, f.durability, f.max_durability, f.delivered_materials, f.required_materials()))
        {
            Some((FloorState::WoodPlank, dur, max_d, _, _)) => format!(
                r#"{{"name":"Suelo de tablones","category":"Pavimento interior","durability":{},"maxDurability":{},"usage":"Acelera un +25% el paso de los colonos y evita la ralentización sobre barro.","recipeHint":"Construcción directa: 2 Tablones por loseta","amount":1,"inStorage":false,"materialStatus":null}}"#,
                dur,
                max_d.max(180)
            ),
            Some((FloorState::WoodPlankBlueprint, _, max_d, deliv, req)) => format!(
                r#"{{"name":"Plano de Suelo de tablones","category":"Plano de pavimento","durability":0,"maxDurability":{},"usage":"Pavimento planificado; los transportistas depositarán 2 Tablones antes de colocar el suelo.","recipeHint":"2 Tablones por loseta","amount":1,"inStorage":false,"materialStatus":"{} / {} Tablones"}}"#,
                max_d.max(180),
                deliv,
                req
            ),
            _ => "null".to_string(),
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
    let water_tiles = world.tiles.iter().filter(|t| t.kind.is_water()).count();
    let river_tiles = world.tiles.iter().filter(|t| t.kind == TileKind::River).count();
    let thirsty_colonists = world.colonists.iter().filter(|c| c.hydration < 0.36).count();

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
        r#"{{"seed":{},"biomeGuide":{},"colonyName":"{}","biomeName":"{}","cameraBiome":"{}","mapSizeCode":{},"mapSizeLabel":"{}","gridW":{},"gridH":{},"waterTiles":{},"riverTiles":{},"benchPlacementRotation":{},"thirstyColonists":{},"wood":{},"woodOak":{},"woodPine":{},"woodWillow":{},"woodPalm":{},"sticks":{},"stone":{},"coal":{},"food":{},"potatoes":{},"carrots":{},"potatoSeeds":{},"carrotSeeds":{},"treeSaplings":{},"planks":{},"stoneBricks":{},"cups":{},"buckets":{},"craftedDoors":{},"barrels":{},"craftedFurnaces":{},"craftedStatues":{},"looseItems":{},"storedItems":{},"storageCells":{},"designatedTrees":{},"designatedOres":{},"designatedShrubs":{},"wallBlueprints":{},"builtWalls":{},"doorBlueprints":{},"builtDoors":{},"floorBlueprints":{},"builtFloors":{},"benchBlueprints":{},"builtBenches":{},"masonBenchBlueprints":{},"builtMasonBenches":{},"furnaceBlueprints":{},"builtFurnaces":{},"statueBlueprints":{},"builtStatues":{},"farmCells":{},"farmTasks":{},"saplingTasks":{},"plantedSaplings":{},"cycle":{},"timeOfDay":{:.3},"colonists":{},"refugeX":{:.1},"refugeY":{:.1},"camX":{:.1},"camY":{:.1},"zoom":{:.2},"leader":{},"focusTree":{},"selected":{},"selectedFarm":{},"selectedBench":{},"selectedObject":{},"luaLogs":[{}],"luaError":{}}}"#,
        world.seed,
        world.biome_guide,
        cname,
        biome_name,
        camera_biome,
        world.map_size_code,
        map_size_label,
        world.grid_w,
        world.grid_h,
        water_tiles,
        river_tiles,
        world.bench_placement_rotation % 4,
        thirsty_colonists,
        world.wood,
        world.wood_oak,
        world.wood_pine,
        world.wood_willow,
        world.wood_palm,
        world.sticks,
        world.stone,
        world.coal,
        world.food,
        world.potatoes,
        world.carrots,
        world.potato_seeds,
        world.carrot_seeds,
        world.tree_saplings,
        world.planks,
        world.stone_bricks,
        world.cups,
        world.buckets,
        world.crafted_doors,
        world.barrels,
        world.crafted_furnaces,
        world.crafted_statues,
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
        world.mason_bench_blueprints_count,
        world.built_mason_benches_count,
        world.furnace_blueprints_count,
        world.built_furnaces_count,
        world.statue_blueprints_count,
        world.built_statues_count,
        world.farm_cells_count,
        world.farm_tasks_count,
        world.sapling_tasks_count,
        world.planted_saplings_count,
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
        sel_object_json,
        logs,
        lua_err
    )
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
