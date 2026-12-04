// world/sim/environment.rs — Lógica ambiental y post-procesado del paso de simulación:
// crecimiento de cultivos y brotes de árbol, chispas de hoguera/hornos, aura de moral,
// caché de puntos de paso y aplicación ordenada de eventos sobre el mundo.

use crate::noise::Rng;
use crate::pixel_art::rgba;

use super::super::pathfinding::eject_point_outside_walls;
use super::super::types::{
    ColonistIntent, CropKind, CropStage, Particle, PropKind, StructureState, WorldProp, TILE_SIZE,
};
use super::super::World;
use super::{SimEventQueue, SimStockCounters};

/// Actualiza el crecimiento gradual de cultivos y brotes de árbol, promoviendo árboles maduros al mundo.
pub(super) fn advance_time_and_flora(
    world: &mut World,
    dt: f32,
    sun_mult: f32,
    focus_farm_mult: f32,
) -> bool {
    let mut farm_stage_changed = false;
    let irrigation_mult = 1.0 + (world.buckets.min(4) as f32) * 0.10;
    for idx in 0..world.farm_plots.len() {
        let fp = &mut world.farm_plots[idx];
        if !fp.active || matches!(fp.stage, CropStage::Untilled | CropStage::Mature) {
            continue;
        }
        let fert = match world.tiles[idx].variant {
            0 | 1 => 1.0,
            2 => 1.12,
            _ => 0.82,
        };
        let rate = match fp.crop {
            CropKind::Potato => 0.048,
            CropKind::Carrot => 0.056,
        };
        fp.growth =
            (fp.growth + dt * rate * fert * sun_mult * irrigation_mult * focus_farm_mult).min(1.0);
        let next_stage = if fp.growth >= 1.0 {
            CropStage::Mature
        } else if fp.growth >= 0.45 {
            CropStage::Growing
        } else {
            CropStage::Planted
        };
        if next_stage != fp.stage {
            fp.stage = next_stage;
            if next_stage == CropStage::Mature {
                farm_stage_changed = true;
            }
        }
    }

    // Crecimiento gradual de brotes de árboles (Pequeño -> Mediano -> Árbol grande talable)
    let mut promoted_trees: Vec<(f32, f32, u8)> = Vec::new();
    for idx in 0..world.sapling_plots.len() {
        let sp = &mut world.sapling_plots[idx];
        if !sp.active || !sp.planted {
            continue;
        }
        sp.growth = (sp.growth + dt * 0.048 * sun_mult).min(1.0);
        let next_stage = if sp.growth >= 1.0 {
            2
        } else if sp.growth >= 0.45 {
            1
        } else {
            0
        };
        if next_stage != sp.stage {
            sp.stage = next_stage;
            farm_stage_changed = true;
        }
        if sp.growth >= 1.0 {
            let gx = idx % world.grid_w;
            let gy = idx / world.grid_w;
            let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
            let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
            promoted_trees.push((wx, wy, sp.species));
            // La zona de siembra se conserva guardada para futuras replantaciones tras talar
            sp.planted = false;
            sp.stage = 0;
            sp.growth = 0.0;
            sp.reserved_by = None;
            farm_stage_changed = true;
        }
    }
    if !promoted_trees.is_empty() {
        let start_pid = world.props.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        for (next_pid, (idx, (wx, wy, species))) in
            (start_pid..).zip(promoted_trees.into_iter().enumerate())
        {
            world.props.push(WorldProp {
                id: next_pid,
                kind: PropKind::Tree,
                subtype: species % 4,
                x: wx,
                y: wy,
                amount: 4,
                sway_phase: (idx as f32 * 1.1) % std::f32::consts::TAU,
                designated: false,
            });
        }
    }
    farm_stage_changed
}

/// Emite chispas ambientales desde la hoguera del refugio y los hornos encendidos.
pub(super) fn emit_camp_sparks(world: &mut World) {
    if world.tick_count.is_multiple_of(14) {
        let mut rng = Rng::new(world.seed ^ world.tick_count);
        world.spawn_particle(
            world.refuge_x + (rng.next_f32() - 0.5) * 10.0,
            world.refuge_y - 12.0,
            (rng.next_f32() - 0.5) * 12.0,
            -22.0 - rng.next_f32() * 14.0,
            rgba(248, 198, 92, 230),
            2,
            0.85,
        );
    }
    if world.tick_count.is_multiple_of(18) && world.built_furnaces_count > 0 {
        let mut furnace_embers: Vec<(f32, f32)> = Vec::new();
        for (idx, sc) in world.structures.iter().enumerate() {
            if sc.state == StructureState::Furnace {
                let gx = idx % world.grid_w;
                let gy = idx / world.grid_w;
                furnace_embers.push((
                    (gx as f32 + 0.5) * TILE_SIZE as f32,
                    (gy as f32 + 0.5) * TILE_SIZE as f32 - 22.0,
                ));
            }
        }
        let mut rng = Rng::new(world.seed ^ world.tick_count ^ 0xF024);
        for (fx, fy) in furnace_embers {
            world.spawn_particle(
                fx + (rng.next_f32() - 0.5) * 6.0,
                fy,
                (rng.next_f32() - 0.5) * 8.0,
                -20.0 - rng.next_f32() * 12.0,
                rgba(250, 154, 62, 225),
                2,
                0.75,
            );
        }
    }
}

/// Calcula el aura social de Carisma, presencia del Líder y Estatuas, devolviendo posiciones cacheadas.
pub(super) fn update_morale_aura(
    world: &mut World,
    leader_id: Option<u32>,
    focus_morale_extra: f32,
) -> Vec<(u32, f32, f32, f32, bool)> {
    let statue_positions: Vec<(f32, f32)> = world
        .structures
        .iter()
        .enumerate()
        .filter(|(_, s)| s.state == StructureState::Statue)
        .map(|(idx, _)| {
            let gx = idx % world.grid_w;
            let gy = idx / world.grid_w;
            (
                (gx as f32 + 0.5) * TILE_SIZE as f32,
                (gy as f32 + 0.5) * TILE_SIZE as f32,
            )
        })
        .collect();
    let col_count = world.colonists.len();
    let positions_charisma: Vec<(u32, f32, f32, f32, bool)> = world
        .colonists
        .iter()
        .map(|c| {
            let is_l = Some(c.id) == leader_id;
            let extra = if is_l { focus_morale_extra } else { 0.0 };
            (c.id, c.x, c.y, c.stats.charisma_aura_bonus() + extra, c.order_confirmed)
        })
        .collect();
    let mut inspire_fx: Vec<(f32, f32)> = Vec::new();
    for ci in 0..col_count {
        let (_, cx, cy, _, _) = positions_charisma[ci];
        let mut best_bonus = 0.0f32;
        for (oj, &(_, ox, oy, aura, _)) in positions_charisma.iter().enumerate() {
            if ci == oj || aura <= 0.0 {
                continue;
            }
            let d2 = (ox - cx).powi(2) + (oy - cy).powi(2);
            if d2 <= 140.0 * 140.0 && aura > best_bonus {
                best_bonus = aura;
            }
        }
        for &(sx, sy) in &statue_positions {
            let d2 = (sx - cx).powi(2) + (sy - cy).powi(2);
            if d2 <= 160.0 * 160.0 {
                best_bonus = best_bonus.max(0.10) + 0.02;
                break;
            }
        }
        world.colonists[ci].morale_bonus = best_bonus.min(0.32);
        if best_bonus >= 0.08
            && (world.tick_count + world.colonists[ci].id as u64 * 11).is_multiple_of(68)
        {
            inspire_fx.push((cx, cy - 30.0));
        }
    }
    for (ix, iy) in inspire_fx {
        world.spawn_particle(ix, iy, 0.0, -16.0, rgba(246, 206, 92, 220), 2, 0.75);
    }
    positions_charisma
}

/// Integra posición, gravedad y vida restante de todas las partículas activas.
pub(super) fn step_particles(particles: &mut [Particle], dt: f32) {
    for p in particles {
        if !p.active {
            continue;
        }
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.vy += 18.0 * dt;
        p.life -= dt;
        if p.life <= 0.0 {
            p.active = false;
        }
    }
}

/// Actualiza en vivo el objetivo del Líder al entregar órdenes y recalcula los puntos de paso BFS en caché.
pub(super) fn update_relay_targets_and_waypoints(
    world: &mut World,
    dt: f32,
    leader_id: Option<u32>,
    positions_charisma: &[(u32, f32, f32, f32, bool)],
) {
    let col_count = world.colonists.len();
    for col in &mut world.colonists {
        if col.intent == ColonistIntent::RelayOrder {
            if let Some(tid) = col.target_colonist_id {
                if let Some(&(_, tx, ty, _, confirmed)) =
                    positions_charisma.iter().find(|&&(id, _, _, _, _)| id == tid)
                {
                    if confirmed {
                        col.target_colonist_id = None;
                        col.intent = ColonistIntent::Idle;
                    } else {
                        col.target_x = tx;
                        col.target_y = ty;
                    }
                } else {
                    col.target_colonist_id = None;
                    col.intent = ColonistIntent::Idle;
                }
            } else {
                col.intent = ColonistIntent::Idle;
            }
        }
    }

    // Precalcular puntos de paso con caché temporal para evitar BFS cada frame en móvil
    world.waypoints_scratch.clear();
    world.waypoints_scratch.resize(col_count, (0.0, 0.0));
    for ci in 0..col_count {
        let (cx, cy, tx, ty, cached_x, cached_y, need_refresh) = {
            let c = &mut world.colonists[ci];
            c.wp_refresh_timer -= dt;
            let waiting_for_leader = Some(c.id) != leader_id
                && !c.order_confirmed
                && !matches!(
                    c.intent,
                    ColonistIntent::Idle
                        | ColonistIntent::Wander
                        | ColonistIntent::Rest
                        | ColonistIntent::Sleep
                        | ColonistIntent::DrinkWater
                        | ColonistIntent::HaulToStorage
                        | ColonistIntent::RelayOrder
                );
            let needs_move = !waiting_for_leader
                && !matches!(c.intent, ColonistIntent::Idle | ColonistIntent::Rest)
                && ((c.target_x - c.x).powi(2) + (c.target_y - c.y).powi(2)) > 100.0;
            if !needs_move {
                (c.x, c.y, c.target_x, c.target_y, c.target_x, c.target_y, false)
            } else {
                let reached_wp =
                    ((c.cached_wp_x - c.x).powi(2) + (c.cached_wp_y - c.y).powi(2)) < 256.0;
                let refresh = c.wp_refresh_timer <= 0.0 || reached_wp;
                (
                    c.x,
                    c.y,
                    c.target_x,
                    c.target_y,
                    c.cached_wp_x,
                    c.cached_wp_y,
                    refresh,
                )
            }
        };
        if need_refresh {
            let wp = world.next_land_step(cx, cy, tx, ty);
            world.colonists[ci].cached_wp_x = wp.0;
            world.colonists[ci].cached_wp_y = wp.1;
            world.colonists[ci].wp_refresh_timer = 0.28;
            world.waypoints_scratch[ci] = wp;
        } else {
            world.waypoints_scratch[ci] = (cached_x, cached_y);
        }
    }
}

/// Aplica expulsiones de muros recién construidos, confirmación de órdenes, descuentos de inventario y efectos.
pub(super) fn apply_post_step_events(
    world: &mut World,
    initial_stock: SimStockCounters,
    final_stock: SimStockCounters,
    events: SimEventQueue,
    max_w_px: f32,
    max_h_px: f32,
) {
    let mut changed_storage = events.changed_storage;

    if !events.build_fx.is_empty() {
        for col in &mut world.colonists {
            if let Some((ex, ey)) = eject_point_outside_walls(
                col.x,
                col.y,
                col.home_x,
                col.home_y,
                world.grid_w,
                world.grid_h,
                max_w_px,
                max_h_px,
                &world.walls,
                &world.tiles,
            ) {
                col.x = ex;
                col.y = ey;
                col.wp_refresh_timer = 0.0;
            }
        }
    }

    // Confirmar órdenes entregadas personalmente por el Líder
    for tid in events.delivered_order_targets {
        if let Some(target_col) = world.colonists.iter_mut().find(|c| c.id == tid) {
            target_col.order_confirmed = true;
            target_col.order_wait_timer = 0.0;
            world.focus_tree.orders_relayed = world.focus_tree.orders_relayed.saturating_add(1);
        }
    }

    // Descontar del almacén materiales, semillas y brotes consumidos durante la simulación
    let used_wood = (initial_stock.wood - final_stock.wood).max(0);
    if used_wood > 0 {
        world.consume_stored_wood(used_wood);
    }
    let used_stone = (initial_stock.stone - final_stock.stone).max(0);
    if used_stone > 0 {
        world.consume_stored_stone(used_stone);
    }
    let used_planks = (initial_stock.planks - final_stock.planks).max(0);
    if used_planks > 0 {
        world.consume_stored_planks(used_planks);
    }
    let used_bricks = (initial_stock.bricks - final_stock.bricks).max(0);
    if used_bricks > 0 {
        world.consume_stored_bricks(used_bricks);
    }
    let used_doors = (initial_stock.doors - final_stock.doors).max(0);
    if used_doors > 0 {
        world.consume_stored_doors(used_doors);
    }
    let used_furnaces = (initial_stock.furnaces - final_stock.furnaces).max(0);
    if used_furnaces > 0 {
        world.consume_stored_furnaces(used_furnaces);
    }
    let used_statues = (initial_stock.statues - final_stock.statues).max(0);
    if used_statues > 0 {
        world.consume_stored_statues(used_statues);
    }
    for crop in events.seed_consume_crops {
        world.consume_crop_seed(crop);
    }
    for _ in 0..events.consume_tree_saplings_count {
        world.consume_tree_sapling();
    }

    // Liberar reservas de ítems abandonados
    if !events.release_item_ids.is_empty() {
        for it in &mut world.floor_items {
            if events.release_item_ids.contains(&it.id) {
                it.reserved_by = None;
            }
        }
    }

    if !events.reduce_item_amounts.is_empty() {
        for (iid, take) in events.reduce_item_amounts {
            if let Some(it) = world.floor_items.iter_mut().find(|i| i.id == iid) {
                it.amount = (it.amount - take).max(0);
                it.reserved_by = None;
                if it.amount == 0 {
                    changed_storage = true;
                }
            }
        }
        world.floor_items.retain(|it| it.amount > 0);
    }
    if !events.remove_item_ids.is_empty() {
        world
            .floor_items
            .retain(|it| !events.remove_item_ids.contains(&it.id));
    }
    for (kind, ix, iy, amt, stored) in events.drop_events {
        world.spawn_floor_item(kind, ix, iy, amt, stored);
    }

    for (bx, by) in events.build_fx {
        for i in 0..8 {
            let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
            world.spawn_particle(
                bx,
                by - 12.0,
                ang.cos() * 26.0,
                ang.sin() * 18.0 - 16.0,
                rgba(196, 144, 88, 255),
                3,
                0.6,
            );
        }
    }

    for (cx, cy) in events.craft_fx {
        for i in 0..7 {
            let ang = (i as f32 / 7.0) * std::f32::consts::TAU;
            world.spawn_particle(
                cx,
                cy - 14.0,
                ang.cos() * 20.0,
                ang.sin() * 14.0 - 14.0,
                rgba(232, 188, 114, 255),
                2,
                0.55,
            );
        }
    }

    for (zx, zy) in events.sleep_zzz_fx {
        world.spawn_particle(zx, zy, 4.0, -18.0, rgba(164, 210, 242, 230), 2, 0.95);
    }
    for (dx, dy) in events.river_drink_fx {
        for i in 0..3 {
            let spread = (i as f32 - 1.0) * 14.0;
            world.spawn_particle(
                dx,
                dy,
                spread,
                -20.0 - (i as f32) * 4.0,
                rgba(104, 212, 240, 235),
                2,
                0.55,
            );
        }
    }
    for (lx, ly) in events.levelup_fx {
        for i in 0..10 {
            let ang = (i as f32 / 10.0) * std::f32::consts::TAU;
            world.spawn_particle(
                lx,
                ly - 22.0,
                ang.cos() * 24.0,
                ang.sin() * 18.0 - 24.0,
                rgba(246, 206, 88, 255),
                3,
                0.9,
            );
        }
    }

    let mut props_depleted = false;
    for (pid, kind, px, py, full_clear) in events.harvest_prop_ids {
        let col_p = match kind {
            0 | 11 | 12 | 13 => rgba(152, 108, 68, 255),
            1 => rgba(164, 174, 178, 255),
            10 => rgba(108, 152, 74, 255),
            _ => rgba(224, 74, 78, 255),
        };
        for i in 0..7 {
            let ang = i as f32 * 0.9;
            world.spawn_particle(
                px,
                py - 12.0,
                ang.cos() * 28.0,
                ang.sin() * 20.0 - 18.0,
                col_p,
                2,
                0.55,
            );
        }
        if let Some(prop) = world.props.iter_mut().find(|p| p.id == pid) {
            if full_clear {
                prop.amount = 0;
                prop.designated = false;
                props_depleted = true;
            } else {
                prop.amount -= 1;
                if prop.amount <= 0 {
                    prop.designated = false;
                    props_depleted = true;
                }
            }
        }
    }
    for (rx, ry) in events.relay_fx {
        for i in 0..8 {
            let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
            world.spawn_particle(
                rx,
                ry - 24.0,
                ang.cos() * 20.0,
                ang.sin() * 14.0 - 18.0,
                rgba(252, 212, 92, 245),
                2,
                0.65,
            );
        }
    }

    world.grant_focus_xp(events.focus_xp_gain);

    if props_depleted {
        world.props.retain(|p| p.amount > 0);
        changed_storage = true;
    }
    if changed_storage {
        world.recount_storage_totals();
    }
}
