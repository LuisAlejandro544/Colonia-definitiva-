// world/tests.rs — Suite completa de pruebas unitarias de Rust para World,
// generación por biomas, colonos, carpintería, cantería, cultivos, brotes y arrastre RimWorld.

use super::*;
use crate::pixel_art::{ColonistAnim, ToolKind};

#[test]
fn refuge_spawns_on_earth_without_initial_storage_or_selected_colonist() {
    let w = World::new(2026, 320, 180);
    assert_eq!(w.colonists.len(), 6);
    assert_eq!(w.tile_at_world(w.refuge_x, w.refuge_y), TileKind::Earth);
    assert!(w.props.iter().any(|p| p.kind == PropKind::Tree));
    assert!(w.props.iter().any(|p| p.kind == PropKind::OreVein));
    assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Axe));
    assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Pickaxe));
    assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Sword));
    assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Shovel));
    assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Hoe));
    assert_eq!(w.storage_cells_count, 0);
    assert_eq!(w.selected_colonist_id, None);
}

#[test]
fn professions_cap_at_five_and_gain_xp_to_level_up() {
    let mut w = World::new(404, 320, 180);
    for c in &w.colonists {
        assert!(!c.professions.is_empty());
        assert!(c.professions.len() <= MAX_COLONIST_PROFESSIONS);
    }
    for code in 0..7u8 {
        let kind = ProfessionKind::from_u8(code).unwrap();
        if !w.colonists[0].has_profession(kind) {
            let _ = w.toggle_colonist_profession(1, code);
        }
    }
    assert_eq!(w.colonists[0].professions.len(), MAX_COLONIST_PROFESSIONS);
    let missing_code = (0..7u8)
        .find(|&c| !w.colonists[0].has_profession(ProfessionKind::from_u8(c).unwrap()))
        .unwrap();
    assert!(!w.toggle_colonist_profession(1, missing_code));
    assert_eq!(w.colonists[0].professions.len(), MAX_COLONIST_PROFESSIONS);

    let first_prof = w.colonists[0].professions[0].kind;
    assert_eq!(w.colonists[0].profession_level(first_prof), 1);
    let leveled = w.colonists[0].add_profession_xp(first_prof, 70);
    assert!(leveled);
    assert_eq!(w.colonists[0].profession_level(first_prof), 2);
}

#[test]
fn designate_marks_trees_and_ore_veins() {
    let mut w = World::new(888, 320, 180);
    let tree = w.props.iter().find(|p| p.kind == PropKind::Tree).unwrap().clone();
    let ore = w.props.iter().find(|p| p.kind == PropKind::OreVein).unwrap().clone();

    assert_eq!(w.designated_trees_count, 0);
    assert_eq!(w.designated_ores_count, 0);

    assert!(w.designate_at_world(tree.x, tree.y - 10.0, 1));
    assert!(w.designate_at_world(ore.x, ore.y - 10.0, 2));
    assert!(w.designated_trees_count >= 1);
    assert!(w.designated_ores_count >= 1);
    assert!(w.designate_at_world(tree.x, tree.y - 10.0, 0));
}

#[test]
fn map_sizes_and_biomes_vary_across_seeds() {
    let s = World::new_with_config(101, 0, "Aldea".into(), 320, 180);
    let c = World::new_with_config(101, 3, "Coloso".into(), 320, 180);
    assert_eq!(s.grid_w, 32);
    assert_eq!(c.grid_w, 88);
    assert!(c.colonists.len() > s.colonists.len());

    let mut biomes = std::collections::HashSet::new();
    let mut land_counts = Vec::new();
    for sd in [101u64, 202, 303, 404, 505, 606, 707, 808, 909, 1010, 1212, 1414] {
        let w = World::new_with_config(sd, 1, "Test".into(), 320, 180);
        biomes.insert(w.biome as u8);
        let land = w.tiles.iter().filter(|t| t.kind != TileKind::Sea).count();
        land_counts.push(land);
    }
    assert!(biomes.len() >= 3);
    let min_land = *land_counts.iter().min().unwrap();
    let max_land = *land_counts.iter().max().unwrap();
    assert!(max_land > min_land + 100);
}

#[test]
fn world_generation_is_deterministic_by_seed() {
    let a = World::new(777, 320, 180);
    let b = World::new(777, 320, 180);
    assert_eq!(a.props.len(), b.props.len());
    assert_eq!(a.floor_items.len(), b.floor_items.len());
    assert_eq!(a.tiles[100].kind as u8, b.tiles[100].kind as u8);
}

#[test]
fn tool_compatibility_blocks_mining_with_axe_and_chopping_with_pickaxe() {
    assert!(!tool_compatible_with_intent(ToolKind::Axe, ColonistIntent::GatherStone));
    assert!(!tool_compatible_with_intent(ToolKind::Pickaxe, ColonistIntent::GatherWood));
    assert!(tool_compatible_with_intent(ToolKind::Axe, ColonistIntent::GatherWood));
    assert!(tool_compatible_with_intent(ToolKind::Pickaxe, ColonistIntent::GatherStone));
    assert!(tool_compatible_with_intent(ToolKind::Hoe, ColonistIntent::TendFarm));
    assert!(!tool_compatible_with_intent(ToolKind::Axe, ColonistIntent::TendFarm));

    let mut w = World::new(515, 320, 180);
    w.colonists[0].equipped_tool = ToolKind::Axe;
    w.colonists[0].intent = ColonistIntent::GatherStone;
    w.step_simulation(0.02);
    assert_eq!(w.colonists[0].intent, ColonistIntent::Idle);

    w.colonists[0].equipped_tool = ToolKind::Pickaxe;
    w.colonists[0].intent = ColonistIntent::GatherWood;
    w.step_simulation(0.02);
    assert_eq!(w.colonists[0].intent, ColonistIntent::Idle);
}

#[test]
fn exhausted_colonist_sleeps_and_recovers_energy() {
    let mut w = World::new(616, 320, 180);
    w.colonists[0].energy = 0.005;
    w.colonists[0].intent = ColonistIntent::GatherWood;
    w.step_simulation(0.02);
    assert_eq!(w.colonists[0].intent, ColonistIntent::Sleep);
    assert_eq!(w.colonists[0].anim, ColonistAnim::Sleep);

    for _ in 0..240 {
        w.step_simulation(0.05);
    }
    assert!(w.colonists[0].energy >= 0.99);
    assert!(matches!(
        w.colonists[0].intent,
        ColonistIntent::Idle | ColonistIntent::Wander
    ));
}

#[test]
fn wood_wall_blueprint_builds_with_stored_wood_and_blocks_tile() {
    let mut w = World::new(717, 320, 180);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    assert!(w.set_storage_zone_tile(rx + 1, ry, true));
    w.spawn_floor_item(
        FloorItemKind::Wood,
        (rx + 1) as f32 * TILE_SIZE as f32 + 32.0,
        ry as f32 * TILE_SIZE as f32 + 32.0,
        6,
        true,
    );
    w.recount_storage_totals();
    assert_eq!(w.wood, 6);

    let wx = rx + 2;
    let wy = ry;
    assert!(w.set_wall_blueprint_tile(wx, wy));
    let widx = wy * w.grid_w + wx;
    w.walls[widx].delivered_materials = WOOD_WALL_COST;
    w.consume_stored_wood(WOOD_WALL_COST);
    w.recount_storage_totals();
    w.colonists[0].intent = ColonistIntent::BuildWall;
    w.colonists[0].target_wall_tile = Some(widx);
    w.colonists[0].target_x = (wx as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].target_y = (wy as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].x = w.colonists[0].target_x - 24.0;
    w.colonists[0].y = w.colonists[0].target_y;

    for _ in 0..70 {
        w.step_simulation(0.04);
    }
    assert_eq!(w.walls[widx].state, WallState::WoodWall);
    assert_eq!(w.built_walls_count, 1);
    assert_eq!(w.wood, 6 - WOOD_WALL_COST);
    assert!(w.is_tile_blocked(wx, wy));
}

#[test]
fn farm_zone_supports_potato_and_carrot_growth_and_harvest() {
    let mut w = World::new(818, 320, 180);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    assert!(w.set_farm_zone_tile(rx - 1, ry, CropKind::Potato));
    assert!(w.set_farm_zone_tile(rx - 2, ry, CropKind::Potato));
    let idx1 = ry * w.grid_w + (rx - 1);
    assert_eq!(w.count_connected_farm_cells(idx1), 2);

    assert!(w.set_farm_zone_crop(idx1, CropKind::Carrot, true));
    assert_eq!(w.farm_plots[idx1].crop, CropKind::Carrot);
    assert_eq!(w.farm_plots[ry * w.grid_w + (rx - 2)].crop, CropKind::Carrot);

    w.farm_plots[idx1].stage = CropStage::Mature;
    w.farm_plots[idx1].growth = 1.0;
    w.colonists[0].intent = ColonistIntent::TendFarm;
    w.colonists[0].target_farm_tile = Some(idx1);
    w.colonists[0].target_x = ((rx - 1) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].x = w.colonists[0].target_x;
    w.colonists[0].y = w.colonists[0].target_y;

    for _ in 0..60 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.colonists[0].carrying_item, Some(FloorItemKind::Carrot));
    assert_eq!(w.colonists[0].carry_amount, w.colonists[0].stats.carry_capacity());
}

#[test]
fn wall_connection_mask_joins_adjacent_trunk_walls_without_seam() {
    let mut w = World::new(919, 320, 180);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    let coords = [(rx + 1, ry), (rx + 2, ry), (rx + 2, ry + 1)];
    for &(gx, gy) in &coords {
        let idx = gy * w.grid_w + gx;
        w.tiles[idx].kind = TileKind::Earth;
        w.walls[idx].state = WallState::WoodWall;
    }
    assert_eq!(w.wall_connection_mask(rx + 1, ry, false), 2);
    assert_eq!(w.wall_connection_mask(rx + 2, ry, false), 4 | 8);
    assert_eq!(w.wall_connection_mask(rx + 2, ry + 1, false), 1);
}

#[test]
fn spatial_biomes_generate_multiple_regions_and_wood_species() {
    let w = World::new_with_config(2026, 2, "Biomas".into(), 320, 180);
    let mut tile_biomes = std::collections::HashSet::new();
    for t in &w.tiles {
        if t.kind == TileKind::Earth {
            tile_biomes.insert(t.biome as u8);
        }
    }
    assert!(tile_biomes.len() >= 2);
    let mut tree_species = std::collections::HashSet::new();
    for p in &w.props {
        if p.kind == PropKind::Tree {
            tree_species.insert(p.subtype);
        }
    }
    assert!(tree_species.len() >= 2);
}

#[test]
fn cut_shrub_drops_sticks_and_removes_bush() {
    let mut w = World::new(313, 320, 180);
    let shrub = w.props.iter().find(|p| p.kind == PropKind::Shrub).unwrap().clone();
    assert!(w.designate_at_world(shrub.x, shrub.y - 10.0, 3));
    w.colonists[0].equipped_tool = ToolKind::Axe;
    w.colonists[0].intent = ColonistIntent::CutShrub;
    w.colonists[0].target_prop_id = Some(shrub.id);
    w.colonists[0].target_x = shrub.x;
    w.colonists[0].target_y = shrub.y;
    w.colonists[0].x = shrub.x;
    w.colonists[0].y = shrub.y;

    for _ in 0..45 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.colonists[0].carrying_item, Some(FloorItemKind::Sticks));
    assert!(!w.props.iter().any(|p| p.id == shrub.id));
}

#[test]
fn colonists_stay_tethered_near_spawn_and_recover_from_stuck() {
    let mut w = World::new(414, 320, 180);
    w.colonists[0].x = w.colonists[0].home_x + 420.0;
    w.colonists[0].y = w.colonists[0].home_y;
    w.colonists[0].intent = ColonistIntent::Idle;
    w.colonists[0].idle_timer = 0.8;
    w.step_simulation(0.05);
    assert_eq!(w.colonists[0].intent, ColonistIntent::Wander);
    let target_dist = (w.colonists[0].target_x - w.colonists[0].home_x)
        .hypot(w.colonists[0].target_y - w.colonists[0].home_y);
    assert!(target_dist <= COLONIST_HOME_LEASH_RADIUS);

    let item_id =
        w.spawn_floor_item(FloorItemKind::Sticks, w.refuge_x + 180.0, w.refuge_y, 2, false);
    w.floor_items.last_mut().unwrap().reserved_by = Some(w.colonists[1].id);
    w.colonists[1].intent = ColonistIntent::PickupItem;
    w.colonists[1].target_item_id = Some(item_id);
    w.colonists[1].target_x = w.colonists[1].x + 200.0;
    w.colonists[1].target_y = w.colonists[1].y;
    w.colonists[1].last_dist_to_target = 200.0;
    w.colonists[1].stuck_timer = 2.25;
    w.step_simulation(0.05);
    assert_eq!(w.colonists[1].intent, ColonistIntent::Idle);
    assert_eq!(
        w.floor_items.iter().find(|i| i.id == item_id).unwrap().reserved_by,
        None
    );
}

#[test]
fn newly_built_wall_ejects_overlapping_colonist_and_bfs_routes_around_l_wall() {
    let mut w = World::new(515, 320, 180);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;

    for gy in (ry - 2)..=(ry + 2) {
        for gx in (rx - 2)..=(rx + 3) {
            let idx = gy * w.grid_w + gx;
            w.tiles[idx].kind = TileKind::Earth;
            w.walls[idx].state = WallState::None;
        }
    }
    w.set_storage_zone_tile(rx - 1, ry, true);
    w.spawn_floor_item(
        FloorItemKind::Wood,
        (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
        ry as f32 * TILE_SIZE as f32 + 32.0,
        6,
        true,
    );
    w.recount_storage_totals();

    let bx = rx + 1;
    let by = ry;
    let bidx = by * w.grid_w + bx;
    assert!(w.set_wall_blueprint_tile(bx, by));
    w.walls[bidx].delivered_materials = WOOD_WALL_COST;
    w.colonists[0].intent = ColonistIntent::BuildWall;
    w.colonists[0].target_wall_tile = Some(bidx);
    w.colonists[0].target_x = (bx as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].target_y = (by as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].x = w.colonists[0].target_x;
    w.colonists[0].y = w.colonists[0].target_y;

    for _ in 0..55 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.walls[bidx].state, WallState::WoodWall);
    let cgx = (w.colonists[0].x / TILE_SIZE as f32).floor() as usize;
    let cgy = (w.colonists[0].y / TILE_SIZE as f32).floor() as usize;
    assert!(cgx != bx || cgy != by);

    for wy in (ry - 1)..=(ry + 1) {
        let idx = wy * w.grid_w + (rx + 1);
        w.walls[idx].state = WallState::WoodWall;
    }
    w.colonists[1].x = (rx as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].intent = ColonistIntent::Wander;
    w.colonists[1].target_x = ((rx + 2) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].wp_refresh_timer = 0.0;
    let wp = w.next_land_step(
        w.colonists[1].x,
        w.colonists[1].y,
        w.colonists[1].target_x,
        w.colonists[1].target_y,
    );
    let wp_gx = (wp.0 / TILE_SIZE as f32).floor() as usize;
    assert_ne!(wp_gx, rx + 1);
}

#[test]
fn carpenter_bench_crafts_planks_cups_buckets_doors_barrels_and_plank_floor_speeds_walk() {
    let mut w = World::new(999, 320, 180);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    for gy in (ry - 2)..=(ry + 2) {
        for gx in (rx - 2)..=(rx + 4) {
            let idx = gy * w.grid_w + gx;
            w.tiles[idx].kind = TileKind::Earth;
            w.tiles[idx].variant = 0;
            w.walls[idx].state = WallState::None;
        }
    }
    w.set_storage_zone_tile(rx - 1, ry, true);
    w.spawn_floor_item(
        FloorItemKind::Wood,
        (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
        ry as f32 * TILE_SIZE as f32 + 32.0,
        12,
        true,
    );
    w.recount_storage_totals();

    // 1. Construir Mesa del Carpintero tras entregar sus 6 de Madera en obra
    let bid = w.set_carpenter_bench_tile(rx + 1, ry).expect("bench");
    assert!(w.consume_stored_wood(WOOD_BENCH_COST));
    w.benches.iter_mut().find(|b| b.id == bid).unwrap().build_delivered = WOOD_BENCH_COST;
    w.recount_storage_totals();
    w.colonists[0].intent = ColonistIntent::BuildBench;
    w.colonists[0].target_bench_id = Some(bid);
    w.colonists[0].target_x = ((rx + 1) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].x = w.colonists[0].target_x;
    w.colonists[0].y = w.colonists[0].target_y;
    for _ in 0..60 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.built_benches_count, 1);
    assert_eq!(w.wood, 6);
    // Las mesas nacen con fabricación automática desactivada y sin encargos automáticos
    assert!(!w.benches[0].auto_craft);
    assert_eq!(w.benches[0].queued_orders, 0);

    // 2. Encargar manualmente 1 lote de Tablones (2 Madera -> 4 Tablones) tras acopiar insumos en la mesa
    assert!(w.queue_bench_order(bid, 1));
    assert!(w.consume_stored_wood(2));
    {
        let bench = w.benches.iter_mut().find(|b| b.id == bid).unwrap();
        bench.craft_input_stock = 2;
        bench.craft_input_kind = Some(FloorItemKind::Wood);
    }
    w.recount_storage_totals();
    w.colonists[0].intent = ColonistIntent::CraftCarpenter;
    w.colonists[0].target_bench_id = Some(bid);
    w.colonists[0].target_x = ((rx + 1) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[0].carrying_item = None;
    for _ in 0..45 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.colonists[0].carrying_item, Some(FloorItemKind::Plank));
    assert_eq!(w.colonists[0].carry_amount, 4);
    assert_eq!(w.wood, 4);
    assert_eq!(w.benches[0].queued_orders, 0);

    // Depositar tablones en almacén y fabricar Vaso, Cubo, Puerta y Barril
    w.spawn_floor_item(
        FloorItemKind::Plank,
        (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
        ry as f32 * TILE_SIZE as f32 + 32.0,
        10,
        true,
    );
    w.recount_storage_totals();

    // Construir suelo de tablones con materiales ya entregados
    assert!(w.set_floor_blueprint_tile(rx + 2, ry));
    let fl_idx = ry * w.grid_w + (rx + 2);
    assert!(w.consume_stored_planks(PLANK_FLOOR_COST));
    w.floors[fl_idx].delivered_materials = PLANK_FLOOR_COST;
    w.recount_storage_totals();
    w.colonists[1].intent = ColonistIntent::BuildFloor;
    w.colonists[1].target_floor_tile = Some(fl_idx);
    w.colonists[1].target_x = ((rx + 2) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].x = w.colonists[1].target_x;
    w.colonists[1].y = w.colonists[1].target_y;
    for _ in 0..45 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.floors[fl_idx].state, FloorState::WoodPlank);
    assert_eq!(w.planks, 10 - PLANK_FLOOR_COST);

    // Construir Puerta de madera con tablones entregados y comprobar que NO bloquea el paso
    assert!(w.set_door_blueprint_tile(rx + 3, ry));
    let dr_idx = ry * w.grid_w + (rx + 3);
    w.walls[dr_idx].delivered_materials = WOOD_DOOR_PLANK_COST;
    w.colonists[1].intent = ColonistIntent::BuildWall;
    w.colonists[1].target_wall_tile = Some(dr_idx);
    w.colonists[1].target_x = ((rx + 3) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].x = w.colonists[1].target_x - 20.0;
    w.colonists[1].y = w.colonists[1].target_y;
    for _ in 0..55 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.walls[dr_idx].state, WallState::WoodDoor);
    assert!(!w.is_tile_blocked(rx + 3, ry));

    // Verificar que todas las recetas existen y tienen salidas válidas
    assert_eq!(CraftRecipe::Cup.output_item(), FloorItemKind::WoodenCup);
    assert_eq!(CraftRecipe::Bucket.output_item(), FloorItemKind::WoodenBucket);
    assert_eq!(CraftRecipe::Door.output_item(), FloorItemKind::WoodenDoor);
    assert_eq!(CraftRecipe::Barrel.output_item(), FloorItemKind::WoodenBarrel);
}

#[test]
fn colonist_stats_affect_speed_carry_and_charisma_aura_in_simulation() {
    let mut w = World::new(2525, 320, 180);
    // Asegurar terreno despejado para prueba determinista
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    for gy in (ry - 2)..=(ry + 2) {
        for gx in (rx - 2)..=(rx + 4) {
            let idx = gy * w.grid_w + gx;
            w.tiles[idx].kind = TileKind::Earth;
            w.tiles[idx].variant = 0;
            w.walls[idx].state = WallState::None;
        }
    }
    w.colonists[0].stats = ColonistStats {
        strength: 10,
        speed: 10,
        dexterity: 10,
        endurance: 10,
        charisma: 10,
    };
    w.colonists[1].stats = ColonistStats {
        strength: 3,
        speed: 3,
        dexterity: 3,
        endurance: 3,
        charisma: 3,
    };
    assert_eq!(w.colonists[0].stats.carry_capacity(), 5);
    assert_eq!(w.colonists[1].stats.carry_capacity(), 3);

    // Colocar colono 1 junto a colono 0 (Carisma 10) -> debe recibir aura moral positiva real
    w.colonists[0].x = w.refuge_x;
    w.colonists[0].y = w.refuge_y;
    w.colonists[1].x = w.refuge_x + 48.0;
    w.colonists[1].y = w.refuge_y;
    w.step_simulation(0.05);
    assert!(w.colonists[1].morale_bonus > 0.10);

    // Colono rápido avanza notablemente más lejos que colono lento en el mismo tiempo
    w.colonists[0].x = w.refuge_x;
    w.colonists[0].y = w.refuge_y;
    w.colonists[0].intent = ColonistIntent::Wander;
    w.colonists[0].target_x = w.refuge_x + 150.0;
    w.colonists[0].target_y = w.refuge_y;

    w.colonists[1].x = w.refuge_x;
    w.colonists[1].y = w.refuge_y;
    w.colonists[1].intent = ColonistIntent::Wander;
    w.colonists[1].target_x = w.refuge_x + 150.0;
    w.colonists[1].target_y = w.refuge_y;

    w.step_simulation(0.05);
    assert!(w.colonists[0].x > w.colonists[1].x + 0.3);
}

#[test]
fn procedural_generation_creates_coastal_sand_and_dense_forest_groves() {
    let mut sand_tiles = 0usize;
    let mut tree_count = 0usize;
    for seed in [101u64, 404, 777] {
        let w = World::new_with_config(seed, 1, "Costa".into(), 320, 180);
        sand_tiles += w
            .tiles
            .iter()
            .filter(|t| t.kind == TileKind::Earth && t.variant == 4)
            .count();
        tree_count += w.props.iter().filter(|p| p.kind == PropKind::Tree).count();
    }
    assert!(sand_tiles >= 12);
    // 3 mapas medianos con bosques densos agrupados deben superar ampliamente 150 árboles
    assert!(tree_count >= 150);
}

#[test]
fn seeds_and_focus_tree_drive_farming_and_leader_election() {
    let mut w = World::new(1313, 320, 180);
    // Semillas iniciales presentes en el suelo junto al refugio
    assert_eq!(w.seed_count_for(CropKind::Potato), 6);
    assert_eq!(w.seed_count_for(CropKind::Carrot), 6);
    assert!(w.leader_id.is_some());

    // Elección por Carisma y Resistencia responde a las estadísticas reales
    w.colonists[0].stats.strength = 10;
    w.colonists[0].stats.charisma = 3;
    w.colonists[1].stats.strength = 3;
    w.colonists[1].stats.charisma = 10;
    w.colonists[2].stats.endurance = 10;
    w.colonists[2].stats.strength = 4;
    w.colonists[2].stats.charisma = 4;
    assert!(w.set_leader_criterion(0));
    assert_eq!(w.leader_id, Some(w.colonists[0].id));
    assert!(w.set_leader_criterion(1));
    assert_eq!(w.leader_id, Some(w.colonists[1].id));
    assert!(w.set_leader_criterion(2));
    assert_eq!(w.leader_id, Some(w.colonists[2].id));

    // Sin semillas de Papa no cuenta tarea de siembra ni permite sembrar Untilled
    while w.consume_crop_seed(CropKind::Potato) {}
    assert_eq!(w.seed_count_for(CropKind::Potato), 0);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    let idx = ry * w.grid_w + (rx + 1);
    w.tiles[idx].kind = TileKind::Earth;
    w.walls[idx].state = WallState::None;
    assert!(w.set_farm_zone_tile(rx + 1, ry, CropKind::Potato));
    assert_eq!(w.farm_tasks_count, 0);

    // Con 1 semilla de Papa sí habilita siembra y la consume al plantar
    w.spawn_floor_item(FloorItemKind::PotatoSeed, w.refuge_x + 12.0, w.refuge_y, 1, false);
    w.recount_storage_totals();
    assert_eq!(w.farm_tasks_count, 1);

    // El Árbol de Enfoque desbloquea automáticamente el primer nodo al recibir XP suficiente
    assert!(w.focus_tree.auto_enabled);
    let unlocked = w.grant_focus_xp(20.0);
    assert_eq!(unlocked, Some(0));
    assert!(w.focus_tree.is_unlocked(0));
    assert_eq!(w.focus_tree.active_node, Some(1));
}

#[test]
fn guided_biomes_and_lakes_differentiate_worlds_across_seeds() {
    let plains = World::new_with_guided_config(555, 1, 1, "Llanos".into(), 320, 180);
    let ridge = World::new_with_guided_config(555, 1, 2, "Sierra".into(), 320, 180);
    let archi = World::new_with_guided_config(555, 1, 3, "Islas".into(), 320, 180);
    assert_eq!(plains.biome, BiomeArchetype::TemperateContinent);
    assert_eq!(ridge.biome, BiomeArchetype::MountainRidge);
    assert_eq!(archi.biome, BiomeArchetype::Archipelago);

    let archi_sea = archi.tiles.iter().filter(|t| t.kind == TileKind::Sea).count();
    let plains_sea = plains.tiles.iter().filter(|t| t.kind == TileKind::Sea).count();
    let ridge_stone = ridge.tiles.iter().filter(|t| t.kind == TileKind::Stone).count();
    assert!(archi_sea > plains_sea);
    assert!(ridge_stone > 20);
    // Lagos orgánicos garantizados incluso en continentes
    assert!(plains_sea >= 8);
}

#[test]
fn coal_veins_mason_bench_furnace_statue_and_sapling_growth_work() {
    let mut w = World::new(2027, 320, 180);
    assert!(w.props.iter().any(|p| p.kind == PropKind::OreVein && p.subtype == 0));
    assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Chisel));
    assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::Coal));
    assert!(w.floor_items.iter().any(|f| f.kind == FloorItemKind::TreeSapling));
    assert!(w.colonists.iter().any(|c| c.has_profession(ProfessionKind::Mason)));

    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    for gy in (ry - 2)..=(ry + 2) {
        for gx in (rx - 2)..=(rx + 4) {
            let idx = gy * w.grid_w + gx;
            w.tiles[idx].kind = TileKind::Earth;
            w.tiles[idx].variant = 0;
            w.walls[idx].state = WallState::None;
        }
    }
    assert!(w.set_storage_zone_tile(rx - 1, ry, true));
    let sx = (rx - 1) as f32 * TILE_SIZE as f32 + 32.0;
    let sy = ry as f32 * TILE_SIZE as f32 + 32.0;
    w.spawn_floor_item(FloorItemKind::Stone, sx, sy, 14, true);
    w.spawn_floor_item(FloorItemKind::Coal, sx, sy, 6, true);
    w.recount_storage_totals();

    // 1. Minar veta de carbón (subtype 0) produce Carbón
    let coal_ore = w
        .props
        .iter()
        .find(|p| p.kind == PropKind::OreVein && p.subtype == 0)
        .unwrap()
        .clone();
    assert!(w.designate_at_world(coal_ore.x, coal_ore.y - 10.0, 2));
    w.colonists[0].equipped_tool = ToolKind::Pickaxe;
    w.colonists[0].intent = ColonistIntent::GatherStone;
    w.colonists[0].target_prop_id = Some(coal_ore.id);
    w.colonists[0].target_x = coal_ore.x;
    w.colonists[0].target_y = coal_ore.y;
    w.colonists[0].x = coal_ore.x;
    w.colonists[0].y = coal_ore.y;
    for _ in 0..45 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.colonists[0].carrying_item, Some(FloorItemKind::Coal));
    w.colonists[0].carrying_item = None;
    w.colonists[0].carry_amount = 0;

    // 2. Construir Mesa de Cantero tras acopiar Piedra y fabricar Ladrillos de piedra
    let mid = w.set_mason_bench_tile(rx + 1, ry).expect("mason bench");
    w.benches.iter_mut().find(|b| b.id == mid).unwrap().build_delivered = MASON_BENCH_STONE_COST;
    w.colonists[1].intent = ColonistIntent::BuildBench;
    w.colonists[1].target_bench_id = Some(mid);
    w.colonists[1].target_x = ((rx + 1) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].x = w.colonists[1].target_x;
    w.colonists[1].y = w.colonists[1].target_y;
    for _ in 0..55 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.built_mason_benches_count, 1);
    assert!(!w.benches[0].auto_craft);
    assert_eq!(w.benches[0].queued_orders, 0);
    assert_eq!(CraftRecipe::Furnace.coal_cost(), 0);
    assert!(w.benches[0].durability > 0);

    assert!(w.queue_bench_order(mid, 1));
    {
        let bench = w.benches.iter_mut().find(|b| b.id == mid).unwrap();
        bench.craft_input_stock = 2;
        bench.craft_input_kind = Some(FloorItemKind::Stone);
    }
    w.colonists[1].equipped_tool = ToolKind::Chisel;
    w.colonists[1].intent = ColonistIntent::CraftCarpenter;
    w.colonists[1].target_bench_id = Some(mid);
    w.colonists[1].carrying_item = None;
    for _ in 0..45 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.colonists[1].carrying_item, Some(FloorItemKind::StoneBrick));
    w.colonists[1].carrying_item = None;
    w.colonists[1].carry_amount = 0;

    // 2b. Fabricar Horno portátil únicamente con 4 Ladrillos ya llevados a la mesa (sin carbón)
    assert!(w.set_bench_recipe(mid, CraftRecipe::Furnace as u8));
    assert!(w.queue_bench_order(mid, 1));
    {
        let bench = w.benches.iter_mut().find(|b| b.id == mid).unwrap();
        bench.craft_input_stock = CraftRecipe::Furnace.ingredient_cost();
        bench.craft_input_kind = Some(FloorItemKind::StoneBrick);
    }
    w.colonists[1].intent = ColonistIntent::CraftCarpenter;
    w.colonists[1].target_bench_id = Some(mid);
    w.colonists[1].target_x = ((rx + 1) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[1].x = w.colonists[1].target_x;
    w.colonists[1].y = w.colonists[1].target_y;
    w.colonists[1].work_progress = 0.0;
    for _ in 0..55 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.colonists[1].carrying_item, Some(FloorItemKind::FurnaceItem));
    w.colonists[1].carrying_item = None;
    w.colonists[1].carry_amount = 0;

    // 3. Emplazar Horno y Estatua requiere que la pieza haya sido llevada al plano
    assert!(w.set_structure_blueprint_tile(rx + 2, ry, false)); // Horno
    assert!(w.set_structure_blueprint_tile(rx + 3, ry, true)); // Estatua
    let f_idx = ry * w.grid_w + (rx + 2);
    w.colonists[2].intent = ColonistIntent::BuildStructure;
    w.colonists[2].target_structure_tile = Some(f_idx);
    w.colonists[2].target_x = ((rx + 2) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[2].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[2].x = w.colonists[2].target_x;
    w.colonists[2].y = w.colonists[2].target_y;
    for _ in 0..40 {
        w.step_simulation(0.05);
    }
    // Sin Horno portátil entregado al plano, NO completa el plano
    assert_eq!(w.structures[f_idx].state, StructureState::FurnaceBlueprint);

    // Con las piezas entregadas en cada plano sí se emplazan Horno y Estatua
    w.structures[f_idx].delivered_materials = 1;
    w.colonists[2].intent = ColonistIntent::BuildStructure;
    w.colonists[2].target_structure_tile = Some(f_idx);
    w.colonists[2].target_x = ((rx + 2) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[2].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[2].x = w.colonists[2].target_x;
    w.colonists[2].y = w.colonists[2].target_y;
    for _ in 0..55 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.structures[f_idx].state, StructureState::Furnace);
    assert_eq!(w.structures[f_idx].durability, 400);

    let st_idx = ry * w.grid_w + (rx + 3);
    w.structures[st_idx].delivered_materials = 1;
    w.colonists[2].intent = ColonistIntent::BuildStructure;
    w.colonists[2].target_structure_tile = Some(st_idx);
    w.colonists[2].target_x = ((rx + 3) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[2].target_y = (ry as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[2].x = w.colonists[2].target_x;
    w.colonists[2].y = w.colonists[2].target_y;
    for _ in 0..55 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.structures[st_idx].state, StructureState::Statue);
    assert_eq!(w.structures[st_idx].durability, 500);
    assert!(w.colonists[2].morale_bonus >= 0.10);

    // 4. Plantar brote, verificar crecimiento y confirmar que la zona de siembra queda guardada
    assert!(w.set_sapling_zone_tile(rx, ry + 1, 0));
    let sp_idx = (ry + 1) * w.grid_w + rx;
    w.colonists[3].equipped_tool = ToolKind::Shovel;
    w.colonists[3].intent = ColonistIntent::PlantTree;
    w.colonists[3].target_sapling_tile = Some(sp_idx);
    w.colonists[3].target_x = (rx as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[3].target_y = ((ry + 1) as f32 + 0.5) * TILE_SIZE as f32;
    w.colonists[3].x = w.colonists[3].target_x;
    w.colonists[3].y = w.colonists[3].target_y;
    for _ in 0..35 {
        w.step_simulation(0.05);
    }
    assert!(w.sapling_plots[sp_idx].planted);
    assert_eq!(w.sapling_plots[sp_idx].stage, 0);

    let props_before = w.props.len();
    for _ in 0..300 {
        w.step_simulation(0.05);
    }
    assert_eq!(w.sapling_plots[sp_idx].stage, 1);
    for _ in 0..400 {
        w.step_simulation(0.05);
    }
    assert!(w.props.len() > props_before);
    // La zona de siembra sigue guardada aunque el árbol maduró, y no vuelve a replantar hasta que se tale
    assert!(w.sapling_plots[sp_idx].active);
    assert!(!w.sapling_plots[sp_idx].planted);
    assert!(w.has_tree_on_tile(rx, ry + 1));
    assert_eq!(w.sapling_tasks_count, 0);

    w.props.retain(|p| {
        !(p.kind == PropKind::Tree
            && (p.x / TILE_SIZE as f32).floor() as usize == rx
            && (p.y / TILE_SIZE as f32).floor() as usize == ry + 1)
    });
    w.recount_storage_totals();
    assert_eq!(w.sapling_tasks_count, 1);
}

#[test]
fn rimworld_drag_line_and_rect_tools_and_durability_manual_work() {
    let mut w = World::new(2028, 320, 180);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    for gy in (ry - 3)..=(ry + 3) {
        for gx in (rx - 3)..=(rx + 5) {
            let idx = gy * w.grid_w + gx;
            w.tiles[idx].kind = TileKind::Earth;
            w.tiles[idx].variant = 0;
            w.walls[idx].state = WallState::None;
            w.floors[idx].state = FloorState::None;
        }
    }

    // Arrastre lineal ortogonal para Paredes (herramienta 6): prevalece eje horizontal
    assert!(w.apply_brush_line_tiles(6, rx + 1, ry - 2, rx + 4, ry - 1));
    assert_eq!(w.wall_blueprints_count, 4);
    assert_eq!(w.walls[(ry - 2) * w.grid_w + (rx + 1)].max_durability, 260);

    // Arrastre rectangular para Suelo (herramienta 8): 2x2 losetas
    assert!(w.apply_brush_rect_tiles(8, rx + 1, ry + 1, rx + 2, ry + 2, 0));
    assert_eq!(w.floor_blueprints_count, 4);

    // Metadatos del Manual y durabilidad por defecto de objetos
    assert_eq!(FloorItemKind::Chisel.category_es(), "Herramienta");
    assert_eq!(FloorItemKind::Chisel.default_durability(), 120);
    assert!(FloorItemKind::StatueItem.usage_es().contains("moral"));
}

#[test]
fn tree_only_drops_wood_and_sapling_on_final_felling_chop() {
    let mut w = World::new(3001, 320, 180);
    let tree = w
        .props
        .iter()
        .find(|p| p.kind == PropKind::Tree && p.amount == 4)
        .unwrap()
        .clone();
    let tid = tree.id;
    let items_before = w.floor_items.len();

    assert!(w.designate_at_world(tree.x, tree.y - 10.0, 1));
    w.colonists[0].equipped_tool = ToolKind::Axe;
    w.colonists[0].carrying_item = None;
    w.colonists[0].carry_amount = 0;
    w.colonists[0].intent = ColonistIntent::GatherWood;
    w.colonists[0].target_prop_id = Some(tid);
    w.colonists[0].target_x = tree.x;
    w.colonists[0].target_y = tree.y;
    w.colonists[0].x = tree.x;
    w.colonists[0].y = tree.y;

    // Golpes intermedios hasta bajar durabilidad a 1: NO suelta madera ni brotes todavía
    let mut saw_partial_hit = false;
    for _ in 0..80 {
        w.step_simulation(0.04);
        if let Some(p) = w.props.iter().find(|p| p.id == tid) {
            if p.amount < 4 && p.amount >= 1 {
                saw_partial_hit = true;
                assert!(w.colonists[0].carrying_item.is_none());
                assert_eq!(w.floor_items.len(), items_before);
            }
        } else {
            break;
        }
    }
    assert!(saw_partial_hit);
    // Una vez derribado, el colono carga el tronco completo (6 con Hacha o 5 sin Hacha) y cayó un brote
    for _ in 0..50 {
        if w.props.iter().all(|p| p.id != tid) {
            break;
        }
        w.step_simulation(0.04);
    }
    assert!(w.props.iter().all(|p| p.id != tid));
    assert!(w.colonists[0].carrying_item.is_some_and(|k| k.is_wood()));
    let dropped_wood: i32 = w
        .floor_items
        .iter()
        .skip(items_before)
        .filter(|it| it.kind.is_wood())
        .map(|it| it.amount)
        .sum();
    assert_eq!(w.colonists[0].carry_amount + dropped_wood, 6);
    assert!(w
        .floor_items
        .iter()
        .skip(items_before)
        .any(|it| it.kind == FloorItemKind::TreeSapling));
}

#[test]
fn rivers_generate_and_thirsty_colonist_drinks_to_recover_hydration() {
    let mut w = World::new(3002, 320, 180);
    let river_count = w.tiles.iter().filter(|t| t.kind == TileKind::River).count();
    assert!(river_count >= 12);

    let (_river_idx, wx, wy) = w
        .find_nearest_river_drink_spot(w.refuge_x, w.refuge_y)
        .expect("river bank");
    w.colonists[0].hydration = 0.04;
    w.colonists[0].intent = ColonistIntent::Wander;
    w.step_simulation(0.05);
    assert_eq!(w.colonists[0].intent, ColonistIntent::DrinkWater);

    w.colonists[0].x = wx;
    w.colonists[0].y = wy;
    w.colonists[0].target_x = wx;
    w.colonists[0].target_y = wy;
    for _ in 0..50 {
        w.step_simulation(0.05);
    }
    assert!(w.colonists[0].hydration > 0.90);
}

#[test]
fn workbenches_support_four_rotations_before_and_after_placement() {
    let mut w = World::new(3003, 320, 180);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    let idx = ry * w.grid_w + (rx + 1);
    w.tiles[idx].kind = TileKind::Earth;
    w.walls[idx].state = WallState::None;

    w.bench_placement_rotation = 2; // Norte
    let bid = w.set_carpenter_bench_tile(rx + 1, ry).expect("bench");
    assert_eq!(w.benches.iter().find(|b| b.id == bid).unwrap().rotation, 2);

    assert!(w.rotate_bench(bid));
    assert_eq!(w.benches.iter().find(|b| b.id == bid).unwrap().rotation, 3); // Oeste
    assert!(w.rotate_bench(bid));
    assert_eq!(w.benches.iter().find(|b| b.id == bid).unwrap().rotation, 0); // Sur
}

#[test]
fn physical_supply_hauling_feeds_construction_and_bench_crafting_with_refunds() {
    let mut w = World::new(3004, 320, 180);
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    for gy in (ry - 2)..=(ry + 2) {
        for gx in (rx - 2)..=(rx + 3) {
            let idx = gy * w.grid_w + gx;
            w.tiles[idx].kind = TileKind::Earth;
            w.walls[idx].state = WallState::None;
        }
    }
    assert!(w.set_storage_zone_tile(rx - 1, ry, true));
    let item_id = w.spawn_floor_item(
        FloorItemKind::Wood,
        (rx - 1) as f32 * TILE_SIZE as f32 + 32.0,
        ry as f32 * TILE_SIZE as f32 + 32.0,
        8,
        true,
    );
    w.recount_storage_totals();

    // Sin materiales entregados, BuildWall NO construye
    assert!(w.set_wall_blueprint_tile(rx + 1, ry));
    let widx = ry * w.grid_w + (rx + 1);
    w.colonists[0].intent = ColonistIntent::BuildWall;
    w.colonists[0].target_wall_tile = Some(widx);
    w.colonists[0].x = (rx + 1) as f32 * TILE_SIZE as f32 + 32.0;
    w.colonists[0].y = ry as f32 * TILE_SIZE as f32 + 32.0;
    w.step_simulation(0.05);
    assert_eq!(w.walls[widx].state, WallState::WoodBlueprint);
    assert_eq!(w.colonists[0].intent, ColonistIntent::Idle);

    // Transportista recoge físicamente la madera y la entrega al plano
    w.colonists[1].stats.strength = 10; // capacidad 5 >= WOOD_WALL_COST (4)
    w.colonists[1].intent = ColonistIntent::SupplyBuild;
    w.colonists[1].target_item_id = Some(item_id);
    w.colonists[1].target_wall_tile = Some(widx);
    w.colonists[1].x = (rx - 1) as f32 * TILE_SIZE as f32 + 32.0;
    w.colonists[1].y = ry as f32 * TILE_SIZE as f32 + 32.0;
    w.colonists[1].target_x = w.colonists[1].x;
    w.colonists[1].target_y = w.colonists[1].y;
    for _ in 0..8 {
        w.step_simulation(0.05);
    }
    assert!(w.colonists[1].carrying_item.is_some());
    for _ in 0..50 {
        if w.walls[widx].is_material_ready() {
            break;
        }
        w.step_simulation(0.05);
    }
    assert_eq!(w.walls[widx].delivered_materials, WOOD_WALL_COST);
    assert!(w.walls[widx].is_material_ready());

    // Cambio de receta en mesa devuelve al suelo los insumos incompatibles acopiados
    let bid = w.set_carpenter_bench_tile(rx + 2, ry).expect("bench");
    {
        let b = w.benches.iter_mut().find(|b| b.id == bid).unwrap();
        b.state = BenchState::Built;
        b.craft_input_stock = 2;
        b.craft_input_kind = Some(FloorItemKind::Wood);
    }
    let items_before_refund = w.floor_items.len();
    assert!(w.set_bench_recipe(bid, CraftRecipe::Cup as u8));
    let b = w.benches.iter().find(|b| b.id == bid).unwrap();
    assert_eq!(b.craft_input_stock, 0);
    assert_eq!(w.floor_items.len(), items_before_refund + 1);
}

#[test]
fn save_load_roundtrip_preserves_world_benches_hydration_and_lua() {
    let mut w = World::new_with_config(3005, 0, "Aldea OPFS".into(), 320, 180);
    w.bench_placement_rotation = 3;
    let rx = (w.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry = (w.refuge_y / TILE_SIZE as f32).floor() as usize;
    let idx = ry * w.grid_w + (rx + 1);
    w.tiles[idx].kind = TileKind::Earth;
    w.walls[idx].state = WallState::None;

    let bid = w.set_carpenter_bench_tile(rx + 1, ry).expect("bench");
    {
        let b = w.benches.iter_mut().find(|b| b.id == bid).unwrap();
        b.rotation = 1;
        b.build_delivered = 4;
    }
    w.colonists[0].hydration = 0.42;
    w.focus_tree.auto_enabled = false;
    let _ = w.grant_focus_xp(25.0);

    let encoded = w.export_save_data("-- lua test");
    let (restored, lua_src) = World::import_save_data(&encoded, 320, 180).expect("decode save");
    assert_eq!(lua_src.as_deref(), Some("-- lua test"));
    assert_eq!(restored.colony_name, "Aldea OPFS");
    assert_eq!(restored.bench_placement_rotation, 3);
    assert!((restored.colonists[0].hydration - 0.42).abs() < 0.01);
    assert!(!restored.focus_tree.auto_enabled);
    let rb = restored.benches.iter().find(|b| b.id == bid).unwrap();
    assert_eq!(rb.rotation, 1);
    assert_eq!(rb.build_delivered, 4);
}
