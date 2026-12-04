// world/worldgen/spawns.rs — Distribución inicial de equipamiento, recursos y colonos:
// coloca herramientas (incluyendo Cincel), semillas, brotes de árbol, carbón y genera la población inicial.

use crate::noise::Rng;
use crate::pixel_art::{ColonistAnim, ColonistAppearance, ToolKind};

use super::super::types::{
    Colonist, ColonistIntent, ColonistStats, FloorItemKind, ProfessionEntry, ProfessionKind,
    MAX_COLONIST_PROFESSIONS, TILE_SIZE,
};
use super::super::World;

/// Esparce las herramientas iniciales, materiales básicos, carbón, brotes de árbol y semillas cerca del refugio.
pub(super) fn spawn_starter_items(
    world: &mut World,
    map_size_code: u8,
    rx_tile: usize,
    ry_tile: usize,
    rng: &mut Rng,
) {
    let gw = world.grid_w;
    let gh = world.grid_h;

    let tool_pool = [
        FloorItemKind::Axe,
        FloorItemKind::Pickaxe,
        FloorItemKind::Shovel,
        FloorItemKind::Hoe,
        FloorItemKind::Sword,
        FloorItemKind::Chisel,
    ];
    let base_tool_ang = rng.next_f32() * std::f32::consts::TAU;
    for (idx, &tk) in tool_pool.iter().enumerate() {
        let ang = base_tool_ang
            + (idx as f32 / tool_pool.len() as f32) * std::f32::consts::TAU
            + rng.next_f32() * 0.45;
        let dist = 85.0 + rng.next_f32() * 70.0;
        let (tx, ty) = world.clamp_to_nearest_land(
            world.refuge_x + ang.cos() * dist,
            world.refuge_y + ang.sin() * dist,
        );
        world.spawn_floor_item(tk, tx, ty, 1, false);
    }

    let extra_tools = match map_size_code {
        0 => 3,
        1 => 4,
        2 => 6,
        _ => 8,
    };
    let mut placed = 0;
    let mut attempts = 0;
    while placed < extra_tools && attempts < 140 {
        attempts += 1;
        let dx = rng.range_i32(-7, 8);
        let dy = rng.range_i32(-7, 8);
        if dx.abs() + dy.abs() < 3 {
            continue;
        }
        let gx = (rx_tile as i32 + dx).clamp(2, gw as i32 - 3) as usize;
        let gy = (ry_tile as i32 + dy).clamp(2, gh as i32 - 3) as usize;
        if world.tiles[gy * gw + gx].kind.is_land() {
            let tk = tool_pool[(rng.next_u64() as usize) % tool_pool.len()];
            let px = (gx as f32 + 0.5) * TILE_SIZE as f32;
            let py = (gy as f32 + 0.5) * TILE_SIZE as f32;
            world.spawn_floor_item(tk, px, py, 1, false);
            placed += 1;
        }
    }

    let starter_ang = rng.next_f32() * std::f32::consts::TAU;
    for i in 0..5 {
        let ang = starter_ang + (i as f32 / 5.0) * std::f32::consts::TAU;
        let r_dist = 105.0 + rng.next_f32() * 35.0;
        let (ix, iy) = world.clamp_to_nearest_land(
            world.refuge_x + ang.cos() * r_dist,
            world.refuge_y + ang.sin() * r_dist * 0.82,
        );
        let k = match i {
            0 => FloorItemKind::Wood,
            1 => FloorItemKind::Stone,
            2 => FloorItemKind::Coal,
            3 => FloorItemKind::Berries,
            _ => FloorItemKind::TreeSapling,
        };
        world.spawn_floor_item(k, ix, iy, 4, false);
    }

    let seed_ang = rng.next_f32() * std::f32::consts::TAU;
    let (psx, psy) = world.clamp_to_nearest_land(
        world.refuge_x + seed_ang.cos() * 76.0,
        world.refuge_y + seed_ang.sin() * 56.0,
    );
    world.spawn_floor_item(FloorItemKind::PotatoSeed, psx, psy, 6, false);
    let (csx, csy) = world.clamp_to_nearest_land(
        world.refuge_x - seed_ang.cos() * 76.0,
        world.refuge_y - seed_ang.sin() * 56.0,
    );
    world.spawn_floor_item(FloorItemKind::CarrotSeed, csx, csy, 6, false);
}

/// Genera la población inicial de colonos con profesiones (garantizando un Masón) y atributos únicos.
pub(super) fn spawn_initial_colonists(
    world: &mut World,
    seed: u64,
    map_size_code: u8,
    rng: &mut Rng,
) {
    let colonist_count = match map_size_code {
        0 => 5,
        1 => 6,
        2 => 8,
        _ => 10,
    };
    let names = [
        "Limo", "Musgo", "Brote", "Guija", "Marea", "Espora", "Brezo", "Risco", "Sauce", "Alba",
    ];
    let all_profs = ProfessionKind::all();
    let col_start_ang = rng.next_f32() * std::f32::consts::TAU;

    for i in 0..colonist_count {
        let ang = col_start_ang + (i as f32 / colonist_count as f32) * std::f32::consts::TAU;
        let dist = 58.0 + rng.next_f32() * 24.0;
        let (sx, sy) = world.clamp_to_nearest_land(
            world.refuge_x + ang.cos() * dist,
            world.refuge_y + ang.sin() * dist * 0.85,
        );
        let cseed = seed.wrapping_add((i as u64 + 1) * 7919);
        let mut crng = Rng::new(cseed ^ 0x517_C010);

        let primary = if i == 4 && colonist_count >= 5 {
            ProfessionKind::Mason
        } else {
            all_profs[i % all_profs.len()]
        };
        let desired_count = 2 + (crng.next_u64() as usize % 3);
        let mut profs = vec![ProfessionEntry {
            kind: primary,
            level: 1,
            xp: 0,
        }];
        while profs.len() < desired_count.min(MAX_COLONIST_PROFESSIONS) {
            let cand = all_profs[(crng.next_u64() as usize) % all_profs.len()];
            if !profs.iter().any(|p| p.kind == cand) {
                profs.push(ProfessionEntry {
                    kind: cand,
                    level: 1,
                    xp: 0,
                });
            }
        }

        let mut roll = |base_bonus: i32| -> u8 {
            let r1 = crng.range_i32(3, 8);
            let r2 = crng.range_i32(3, 9);
            (((r1 + r2) / 2) + base_bonus).clamp(3, 10) as u8
        };
        let stats = ColonistStats {
            strength: roll(if matches!(
                primary,
                ProfessionKind::Lumberjack
                    | ProfessionKind::Miner
                    | ProfessionKind::Builder
                    | ProfessionKind::Mason
            ) {
                2
            } else {
                0
            }),
            speed: roll(if primary == ProfessionKind::Hauler { 2 } else { 0 }),
            dexterity: roll(if matches!(
                primary,
                ProfessionKind::Cook
                    | ProfessionKind::Farmer
                    | ProfessionKind::Builder
                    | ProfessionKind::Mason
            ) {
                2
            } else {
                0
            }),
            endurance: roll(if matches!(
                primary,
                ProfessionKind::Miner | ProfessionKind::Hauler | ProfessionKind::Mason
            ) {
                1
            } else {
                0
            }),
            charisma: roll(if matches!(
                primary,
                ProfessionKind::Doctor | ProfessionKind::Cook
            ) {
                2
            } else {
                0
            }),
        };

        let col = Colonist {
            id: (i + 1) as u32,
            name: names[i % names.len()].to_string(),
            role: primary.label_es().to_string(),
            professions: profs,
            stats,
            morale_bonus: 0.0,
            appearance: ColonistAppearance::from_seed(cseed),
            x: sx,
            y: sy,
            home_x: sx,
            home_y: sy,
            vx: 0.0,
            vy: 0.0,
            facing: (i % 4) as u8,
            anim: ColonistAnim::Idle,
            anim_time: i as f32 * 0.7,
            intent: ColonistIntent::Idle,
            target_prop_id: None,
            target_item_id: None,
            target_wall_tile: None,
            target_floor_tile: None,
            target_bench_id: None,
            target_farm_tile: None,
            target_structure_tile: None,
            target_sapling_tile: None,
            target_colonist_id: None,
            order_confirmed: true,
            order_wait_timer: 0.0,
            target_x: sx,
            target_y: sy,
            work_progress: 0.0,
            stuck_timer: 0.0,
            last_dist_to_target: 0.0,
            idle_timer: 0.0,
            cached_wp_x: sx,
            cached_wp_y: sy,
            wp_refresh_timer: 0.0,
            equipped_tool: ToolKind::None,
            carrying_item: None,
            carry_amount: 0,
            energy: 1.0,
            hydration: 1.0,
            frames: vec![None; 96],
        };
        world.colonists.push(col);
    }
}
