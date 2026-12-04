// world/sim/colonist_lifecycle.rs — Ciclo previo y desplazamiento de colonos:
// expulsión de muros, espera de órdenes del Líder, descanso/sueño, validación de objetivos,
// acarreo hacia almacén y desplazamiento deslizante con detección de atasco.

use crate::pixel_art::ColonistAnim;

use super::super::pathfinding::{
    eject_point_outside_walls, find_nearest_river_drink_spot_slice, is_body_wall_blocked_slice,
    move_with_wall_slide_slice,
};
use super::super::types::{
    tool_compatible_with_intent, BenchState, Colonist, ColonistIntent, CropStage, FloorItemKind,
    FloorState, ProfessionKind, TileBiome, TileCell, TileKind, COLONIST_HOME_LEASH_RADIUS,
    TILE_SIZE,
};
use super::{vector_to_facing, ColonistTickMults, SimContext, SimStepEnv};

/// Libera todas las reservas de objetivos mantenidas por el colono sobre el contexto actual.
pub(super) fn release_col_reservations(col: &mut Colonist, ctx: &mut SimContext<'_>) {
    if let Some(iid) = col.target_item_id.take() {
        ctx.events.release_item_ids.push(iid);
    }
    if let Some(widx) = col.target_wall_tile.take()
        && let Some(wc) = ctx.walls.get_mut(widx)
        && wc.reserved_by == Some(col.id)
    {
        wc.reserved_by = None;
    }
    if let Some(flidx) = col.target_floor_tile.take()
        && let Some(fl) = ctx.floors.get_mut(flidx)
        && fl.reserved_by == Some(col.id)
    {
        fl.reserved_by = None;
    }
    if let Some(bid) = col.target_bench_id.take()
        && let Some(b) = ctx.benches.iter_mut().find(|b| b.id == bid)
        && b.reserved_by == Some(col.id)
    {
        b.reserved_by = None;
    }
    if let Some(fidx) = col.target_farm_tile.take()
        && let Some(fc) = ctx.farms.get_mut(fidx)
        && fc.reserved_by == Some(col.id)
    {
        fc.reserved_by = None;
    }
    if let Some(sidx) = col.target_structure_tile.take()
        && let Some(sc) = ctx.structures.get_mut(sidx)
        && sc.reserved_by == Some(col.id)
    {
        sc.reserved_by = None;
    }
    if let Some(spidx) = col.target_sapling_tile.take()
        && let Some(sp) = ctx.saplings.get_mut(spidx)
        && sp.reserved_by == Some(col.id)
    {
        sp.reserved_by = None;
    }
    col.target_colonist_id = None;
}

/// Evalúa el terreno bajo el colono y calcula sus multiplicadores efectivos para este tick.
pub(super) fn compute_colonist_env(
    col: &Colonist,
    ctx: &SimContext<'_>,
    env: &SimStepEnv,
) -> ColonistTickMults {
    let gx = (col.x / TILE_SIZE as f32).floor() as i32;
    let gy = (col.y / TILE_SIZE as f32).floor() as i32;
    let (cell_kind, on_plank_floor) =
        if gx >= 0 && gy >= 0 && (gx as usize) < env.gw && (gy as usize) < env.gh {
            let tidx = gy as usize * env.gw + gx as usize;
            (
                ctx.tiles[tidx],
                ctx.floors[tidx].state == FloorState::WoodPlank,
            )
        } else {
            (
                TileCell {
                    kind: TileKind::Sea,
                    biome: TileBiome::DeepSea,
                    variant: 0,
                    elevation: 0.0,
                    moisture: 0.0,
                },
                false,
            )
        };
    let in_sea = cell_kind.kind.is_water();
    let on_mud = !on_plank_floor && cell_kind.kind == TileKind::Earth && cell_kind.variant == 2;
    let floor_speed_mult = if on_plank_floor { 1.25 } else { 1.0 };

    ColonistTickMults {
        in_sea,
        on_mud,
        floor_speed_mult,
        stat_move: col.stats.move_multiplier() * env.focus_move_mult,
        stat_phys: col.stats.physical_work_multiplier() * env.focus_work_mult,
        stat_craft: col.stats.craft_work_multiplier() * env.focus_work_mult,
        stat_drain: col.stats.energy_drain_multiplier(),
        stat_sleep: col.stats.sleep_recovery_multiplier(),
        morale_mult: 1.0 + col.morale_bonus,
    }
}

/// Procesa estados de reposo/sueño, validación de objetivos y movimiento hacia el objetivo.
/// Devuelve `true` si el turno del colono concluye aquí (equivale a `continue`), o `false` si llegó a su destino.
pub(super) fn handle_pre_execution(
    col: &mut Colonist,
    wp: (f32, f32),
    ctx: &mut SimContext<'_>,
    env: &SimStepEnv,
    mults: &ColonistTickMults,
) -> bool {
    let dt = env.dt;
    let (wx_step, wy_step) = wp;

    // Expulsión preventiva unificada si solapa un muro sólido
    if let Some((ex, ey)) = eject_point_outside_walls(
        col.x,
        col.y,
        col.home_x,
        col.home_y,
        env.gw,
        env.gh,
        env.max_w_px,
        env.max_h_px,
        ctx.walls,
        ctx.tiles,
    ) {
        col.x = ex;
        col.y = ey;
        col.wp_refresh_timer = 0.0;
    }

    // 0. Si el colono agota energías, dormir hasta recuperarse
    if col.energy <= 0.01 && col.intent != ColonistIntent::Sleep {
        release_col_reservations(col, ctx);
        if let Some(carried) = col.carrying_item.take() {
            let amt = col.carry_amount.max(1);
            ctx.events
                .drop_events
                .push((carried, col.x, col.y, amt, false));
            col.carry_amount = 0;
            col.rebuild_sprite_cache();
            ctx.events.changed_storage = true;
        }
        col.target_prop_id = None;
        col.work_progress = 0.0;
        col.stuck_timer = 0.0;
        col.idle_timer = 0.0;
        col.order_confirmed = true;
        col.order_wait_timer = 0.0;
        col.intent = ColonistIntent::Sleep;
        col.target_x = col.x;
        col.target_y = col.y;
        col.anim = ColonistAnim::Sleep;
    }

    // Drenaje continuo de hidratación (menor cuando reposa/duerme, nunca drena mientras bebe agua)
    if col.intent != ColonistIntent::DrinkWater {
        let hyd_drain = if matches!(
            col.intent,
            ColonistIntent::Idle | ColonistIntent::Rest | ColonistIntent::Sleep
        ) {
            0.0018
        } else {
            0.0048
        };
        col.hydration = (col.hydration - dt * hyd_drain * mults.stat_drain).clamp(0.0, 1.0);
    }

    // 0b. Interrupción automática por sed extrema (hydration <= 0.05) rumbo al río más cercano
    if col.hydration <= 0.05
        && !matches!(
            col.intent,
            ColonistIntent::Sleep | ColonistIntent::DrinkWater
        )
        && let Some((_, rx, ry)) = find_nearest_river_drink_spot_slice(
            col.x,
            col.y,
            env.gw,
            env.gh,
            ctx.tiles,
            ctx.walls,
        )
    {
        release_col_reservations(col, ctx);
        if let Some(carried) = col.carrying_item.take() {
            let amt = col.carry_amount.max(1);
            ctx.events
                .drop_events
                .push((carried, col.x, col.y, amt, false));
            col.carry_amount = 0;
            col.rebuild_sprite_cache();
            ctx.events.changed_storage = true;
        }
        col.target_prop_id = None;
        col.work_progress = 0.0;
        col.stuck_timer = 0.0;
        col.idle_timer = 0.0;
        col.order_confirmed = true;
        col.order_wait_timer = 0.0;
        col.intent = ColonistIntent::DrinkWater;
        col.target_x = rx;
        col.target_y = ry;
        col.last_dist_to_target = ((rx - col.x).powi(2) + (ry - col.y).powi(2)).sqrt();
        col.wp_refresh_timer = 0.0;
    }

    // Si un colono no-líder tiene una orden laboral sin confirmar, espera al Líder (timeout 6.5s)
    if Some(col.id) == env.leader_id {
        col.order_confirmed = true;
    }
    let awaits_leader_order = Some(col.id) != env.leader_id
        && !col.order_confirmed
        && matches!(
            col.intent,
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
        );
    if awaits_leader_order {
        col.order_wait_timer += dt;
        if col.order_wait_timer >= 6.5 || env.leader_pos.is_none() {
            col.order_confirmed = true;
            col.order_wait_timer = 0.0;
        } else {
            col.vx = 0.0;
            col.vy = 0.0;
            col.stuck_timer = 0.0;
            if let Some((lx, ly)) = env.leader_pos {
                col.facing = vector_to_facing(lx - col.x, ly - col.y);
            }
            col.anim = if mults.in_sea {
                ColonistAnim::Swim
            } else {
                ColonistAnim::Idle
            };
            col.anim_time += dt * 3.0;
            return true;
        }
    }

    // Validación estricta de herramienta vs labor
    if !tool_compatible_with_intent(col.equipped_tool, col.intent) {
        release_col_reservations(col, ctx);
        col.target_prop_id = None;
        col.work_progress = 0.0;
        col.stuck_timer = 0.0;
        col.intent = ColonistIntent::Idle;
        col.anim = ColonistAnim::Idle;
        return true;
    }

    if col.intent == ColonistIntent::Idle || col.intent == ColonistIntent::Rest {
        col.vx = 0.0;
        col.vy = 0.0;
        col.stuck_timer = 0.0;
        col.anim = if mults.in_sea {
            ColonistAnim::Swim
        } else {
            ColonistAnim::Idle
        };
        col.anim_time += dt * 3.0;
        col.energy =
            (col.energy + dt * 0.09 * mults.stat_sleep * env.comfort_recovery_mult).min(1.0);
        col.idle_timer += dt;
        if col.intent == ColonistIntent::Idle && col.idle_timer >= 0.75 {
            col.idle_timer = 0.0;
            let dx_h = col.home_x - col.x;
            let dy_h = col.home_y - col.y;
            let dist_home = (dx_h * dx_h + dy_h * dy_h).sqrt();
            if dist_home > COLONIST_HOME_LEASH_RADIUS {
                col.target_x = col.home_x;
                col.target_y = col.home_y;
            } else {
                let ang = ((env.tick_now as f32 * 0.37) + (col.id as f32 * 2.09))
                    % std::f32::consts::TAU;
                let r = 48.0 + ((col.id * 37 + env.tick_now as u32 * 13) % 105) as f32;
                col.target_x = (col.home_x + ang.cos() * r).clamp(64.0, env.max_w_px);
                col.target_y = (col.home_y + ang.sin() * r * 0.85).clamp(64.0, env.max_h_px);
            }
            col.last_dist_to_target =
                ((col.target_x - col.x).powi(2) + (col.target_y - col.y).powi(2)).sqrt();
            col.wp_refresh_timer = 0.0;
            col.intent = ColonistIntent::Wander;
        }
        return true;
    }

    col.idle_timer = 0.0;

    // Estado de sueño
    if col.intent == ColonistIntent::Sleep {
        let d2_sleep = (col.target_x - col.x).powi(2) + (col.target_y - col.y).powi(2);
        if d2_sleep > 16.0 * 16.0 && col.energy > 0.03 {
            let dx = wx_step - col.x;
            let dy = wy_step - col.y;
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            let sp = if mults.in_sea {
                30.0
            } else {
                46.0 * mults.stat_move * mults.floor_speed_mult
            };
            col.vx = (dx / d) * sp;
            col.vy = (dy / d) * sp;
            move_with_wall_slide_slice(
                col,
                sp,
                wx_step,
                wy_step,
                dt,
                env.gw,
                env.gh,
                env.max_w_px,
                env.max_h_px,
                ctx.walls,
            );
            col.facing = vector_to_facing(col.vx, col.vy);
            col.anim = if mults.in_sea {
                ColonistAnim::Swim
            } else {
                ColonistAnim::Walk
            };
            col.anim_time += dt * 5.2 * mults.stat_move;
            col.energy = (col.energy - dt * 0.006 * mults.stat_drain).max(0.0);
        } else {
            col.vx = 0.0;
            col.vy = 0.0;
            col.anim = ColonistAnim::Sleep;
            col.anim_time += dt * 2.0;
            col.energy =
                (col.energy + dt * 0.16 * mults.stat_sleep * env.comfort_recovery_mult).min(1.0);
            if (env.tick_now + col.id as u64 * 17).is_multiple_of(42) {
                ctx.events.sleep_zzz_fx.push((col.x - 10.0, col.y - 24.0));
            }
            if col.energy >= 0.99 {
                col.energy = 1.0;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
            }
        }
        return true;
    }

    // Validar persistencia de objetivos activos
    if !validate_active_target(col, ctx) {
        return true;
    }

    if col.intent == ColonistIntent::Wander {
        let dist_home = (col.x - col.home_x).hypot(col.y - col.home_y);
        let target_dist_home = (col.target_x - col.home_x).hypot(col.target_y - col.home_y);
        if dist_home > COLONIST_HOME_LEASH_RADIUS || target_dist_home > COLONIST_HOME_LEASH_RADIUS
        {
            col.target_x = col.home_x;
            col.target_y = col.home_y;
        }
    }

    let dx_final = col.target_x - col.x;
    let dy_final = col.target_y - col.y;
    let dist_final = (dx_final * dx_final + dy_final * dy_final).sqrt();

    // 1. Dejando objeto cargado en zona de almacenamiento
    if col.intent == ColonistIntent::HaulToStorage && col.carrying_item.is_some() {
        if dist_final < 24.0 {
            if let Some(kind) = col.carrying_item.take() {
                let amt = col.carry_amount.max(1);
                ctx.events
                    .drop_events
                    .push((kind, col.target_x, col.target_y, amt, true));
                ctx.events.changed_storage = true;
                if col.add_profession_xp(ProfessionKind::Hauler, 20) {
                    ctx.events.levelup_fx.push((col.x, col.y));
                }
            }
            col.carry_amount = 0;
            col.target_item_id = None;
            col.stuck_timer = 0.0;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            col.rebuild_sprite_cache();
        } else {
            if dist_final >= col.last_dist_to_target - 2.0 * dt {
                col.stuck_timer += dt;
            } else {
                col.stuck_timer = (col.stuck_timer - dt * 2.0).max(0.0);
            }
            col.last_dist_to_target = dist_final;
            if col.stuck_timer >= 1.5 {
                if let Some(kind) = col.carrying_item.take() {
                    let amt = col.carry_amount.max(1);
                    ctx.events
                        .drop_events
                        .push((kind, col.x, col.y, amt, false));
                    ctx.events.changed_storage = true;
                }
                col.carry_amount = 0;
                col.target_item_id = None;
                col.stuck_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
                col.rebuild_sprite_cache();
                return true;
            }

            let dx = wx_step - col.x;
            let dy = wy_step - col.y;
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            let prof_bonus = 1.0 + col.profession_level(ProfessionKind::Hauler) as f32 * 0.05;
            let base = if mults.in_sea {
                36.0
            } else if mults.on_mud {
                54.0 * prof_bonus * mults.stat_move
            } else {
                70.0 * prof_bonus * mults.stat_move * mults.floor_speed_mult
            };
            col.vx = (dx / d) * base;
            col.vy = (dy / d) * base;
            move_with_wall_slide_slice(
                col,
                base,
                wx_step,
                wy_step,
                dt,
                env.gw,
                env.gh,
                env.max_w_px,
                env.max_h_px,
                ctx.walls,
            );
            col.facing = vector_to_facing(col.vx, col.vy);
            col.anim = if mults.in_sea {
                ColonistAnim::Swim
            } else {
                ColonistAnim::Carry
            };
            col.anim_time += dt * 7.5 * mults.stat_move;
            col.energy = (col.energy - dt * 0.015 * mults.stat_drain).max(0.0);
        }
        return true;
    }

    // 2. Acercarse al objetivo con deslizamiento lateral
    let reach_dist = match col.intent {
        ColonistIntent::EquipTool | ColonistIntent::PickupItem => 24.0,
        ColonistIntent::SupplyBuild | ColonistIntent::SupplyBench => {
            if col.carrying_item.is_some() {
                44.0
            } else {
                24.0
            }
        }
        ColonistIntent::DrinkWater => 34.0,
        ColonistIntent::GatherWood
        | ColonistIntent::GatherStone
        | ColonistIntent::GatherFood
        | ColonistIntent::CutShrub
        | ColonistIntent::TendFarm
        | ColonistIntent::PlantTree => 28.0,
        ColonistIntent::BuildWall
        | ColonistIntent::BuildFloor
        | ColonistIntent::BuildBench
        | ColonistIntent::BuildStructure => 56.0,
        ColonistIntent::CraftCarpenter => 36.0,
        ColonistIntent::RelayOrder => 44.0,
        _ => 12.0,
    };

    if dist_final > reach_dist {
        if dist_final >= col.last_dist_to_target - 2.0 * dt {
            col.stuck_timer += dt;
        } else {
            col.stuck_timer = (col.stuck_timer - dt * 2.0).max(0.0);
        }
        col.last_dist_to_target = dist_final;
        if col.stuck_timer >= 1.5 {
            release_col_reservations(col, ctx);
            let tile_cx = ((col.x / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
            let tile_cy = ((col.y / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
            let ndx = tile_cx - col.x;
            let ndy = tile_cy - col.y;
            let nd = (ndx * ndx + ndy * ndy).sqrt();
            if nd > 2.0 {
                let step_x = (col.x + (ndx / nd) * 6.0).clamp(64.0, env.max_w_px);
                let step_y = (col.y + (ndy / nd) * 6.0).clamp(64.0, env.max_h_px);
                if !is_body_wall_blocked_slice(step_x, step_y, env.gw, env.gh, ctx.walls) {
                    col.x = step_x;
                    col.y = step_y;
                }
            }
            col.target_prop_id = None;
            col.work_progress = 0.0;
            col.stuck_timer = 0.0;
            col.wp_refresh_timer = 0.0;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return true;
        }

        let dx = wx_step - col.x;
        let dy = wy_step - col.y;
        let d = (dx * dx + dy * dy).sqrt().max(0.001);
        let base_speed = match col.intent {
            ColonistIntent::Wander => 38.0 * mults.stat_move,
            ColonistIntent::RelayOrder => 78.0 * mults.stat_move * env.focus_relay_mult,
            _ => 66.0 * mults.stat_move,
        };
        let speed = if mults.in_sea {
            32.0
        } else if mults.on_mud {
            base_speed * 0.78
        } else {
            base_speed * mults.floor_speed_mult
        };
        col.vx = (dx / d) * speed;
        col.vy = (dy / d) * speed;
        move_with_wall_slide_slice(
            col,
            speed,
            wx_step,
            wy_step,
            dt,
            env.gw,
            env.gh,
            env.max_w_px,
            env.max_h_px,
            ctx.walls,
        );
        col.facing = vector_to_facing(col.vx, col.vy);
        col.anim = if mults.in_sea {
            ColonistAnim::Swim
        } else if col.carrying_item.is_some() {
            ColonistAnim::Carry
        } else {
            ColonistAnim::Walk
        };
        col.anim_time += dt
            * mults.stat_move
            * if col.intent == ColonistIntent::Wander {
                4.8
            } else {
                7.0
            };
        let drain = if col.intent == ColonistIntent::Wander {
            0.004
        } else {
            0.014
        };
        col.energy = (col.energy - dt * drain * mults.stat_drain).max(0.0);
        return true;
    }

    false
}

/// Comprueba que el recurso, plano o taller asignado siga disponible y con materiales suficientes.
fn validate_active_target(col: &mut Colonist, ctx: &mut SimContext<'_>) -> bool {
    if matches!(
        col.intent,
        ColonistIntent::GatherWood | ColonistIntent::GatherStone | ColonistIntent::CutShrub
    ) && let Some(pid) = col.target_prop_id
        && !ctx.is_prop_ready(pid, true)
    {
        col.target_prop_id = None;
        col.work_progress = 0.0;
        col.stuck_timer = 0.0;
        col.intent = ColonistIntent::Idle;
        col.anim = ColonistAnim::Idle;
        return false;
    }

    if col.intent == ColonistIntent::BuildWall {
        let ready = col
            .target_wall_tile
            .and_then(|idx| ctx.walls.get(idx))
            .is_some_and(|w| w.is_material_ready());
        if !ready {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    if col.intent == ColonistIntent::BuildFloor {
        let ready = col
            .target_floor_tile
            .and_then(|idx| ctx.floors.get(idx))
            .is_some_and(|f| f.state == FloorState::WoodPlankBlueprint && f.is_material_ready());
        if !ready {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    if col.intent == ColonistIntent::BuildBench {
        let ready = col
            .target_bench_id
            .and_then(|bid| ctx.benches.iter().find(|b| b.id == bid))
            .is_some_and(|b| b.state == BenchState::Blueprint && b.is_build_material_ready());
        if !ready {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    if col.intent == ColonistIntent::CraftCarpenter {
        let valid = col
            .target_bench_id
            .and_then(|bid| ctx.benches.iter().find(|b| b.id == bid))
            .is_some_and(|b| {
                let need = b.active_recipe.ingredient_cost();
                b.state == BenchState::Built
                    && (b.auto_craft || b.queued_orders > 0)
                    && b.craft_input_stock >= need
                    && b.craft_input_kind
                        .is_none_or(|k| b.active_recipe.matches_ingredient(k))
            });
        if !valid {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    if col.intent == ColonistIntent::BuildStructure {
        let ready = col
            .target_structure_tile
            .and_then(|idx| ctx.structures.get(idx))
            .is_some_and(|s| s.is_material_ready());
        if !ready {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    if col.intent == ColonistIntent::SupplyBuild {
        let target_missing = if let Some(widx) = col.target_wall_tile {
            ctx.walls
                .get(widx)
                .is_some_and(|w| w.required_materials() > 0 && !w.is_material_ready())
        } else if let Some(flidx) = col.target_floor_tile {
            ctx.floors
                .get(flidx)
                .is_some_and(|f| f.state == FloorState::WoodPlankBlueprint && !f.is_material_ready())
        } else if let Some(bid) = col.target_bench_id {
            ctx.benches
                .iter()
                .find(|b| b.id == bid && b.state == BenchState::Blueprint)
                .is_some_and(|b| !b.is_build_material_ready())
        } else if let Some(sidx) = col.target_structure_tile {
            ctx.structures
                .get(sidx)
                .is_some_and(|s| s.required_materials() > 0 && !s.is_material_ready())
        } else {
            false
        };

        let valid = if col.carrying_item.is_some() {
            col.target_wall_tile.is_some()
                || col.target_floor_tile.is_some()
                || col.target_bench_id.is_some()
                || col.target_structure_tile.is_some()
        } else {
            let has_item = col
                .target_item_id
                .and_then(|iid| ctx.floor_items.iter().find(|it| it.id == iid))
                .is_some_and(|it| it.amount > 0);
            target_missing && has_item
        };
        if !valid {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    if col.intent == ColonistIntent::SupplyBench {
        let bench_ok = col
            .target_bench_id
            .and_then(|bid| ctx.benches.iter().find(|b| b.id == bid))
            .map(|b| {
                (
                    b.state == BenchState::Built && (b.auto_craft || b.queued_orders > 0),
                    b.active_recipe,
                    b.craft_input_stock,
                )
            });
        let valid = if let Some((active, recipe, stock)) = bench_ok {
            if col.carrying_item.is_some() {
                active
            } else {
                let item_ok = col
                    .target_item_id
                    .and_then(|iid| ctx.floor_items.iter().find(|it| it.id == iid))
                    .is_some_and(|it| it.amount > 0 && recipe.matches_ingredient(it.kind));
                active && stock < recipe.ingredient_cost() && item_ok
            }
        } else {
            false
        };
        if !valid {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    if col.intent == ColonistIntent::PlantTree {
        let valid = col
            .target_sapling_tile
            .and_then(|idx| ctx.saplings.get(idx))
            .is_some_and(|sp| sp.active && !sp.planted);
        let has_sapling = (col.carrying_item == Some(FloorItemKind::TreeSapling)
            && col.carry_amount >= 1)
            || ctx.stock.tree_saplings > 0;
        if !valid || !has_sapling {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    if col.intent == ColonistIntent::TendFarm {
        let valid = col
            .target_farm_tile
            .and_then(|idx| ctx.farms.get(idx))
            .is_some_and(|f| {
                f.active && matches!(f.stage, CropStage::Untilled | CropStage::Mature)
            });
        if !valid {
            abort_invalid_target(col, ctx);
            return false;
        }
    }

    true
}

fn abort_invalid_target(col: &mut Colonist, ctx: &mut SimContext<'_>) {
    release_col_reservations(col, ctx);
    col.work_progress = 0.0;
    col.stuck_timer = 0.0;
    col.intent = ColonistIntent::Idle;
    col.anim = ColonistAnim::Idle;
}
