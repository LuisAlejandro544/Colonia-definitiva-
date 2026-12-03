// world/sim.rs — Bucle físico y simulación autónoma de la colonia:
// ciclo solar, crecimiento de cultivos con riego, aura social de carisma, estadísticas reales
// de fuerza/velocidad/destreza/resistencia, carpintería, construcción de pisos/puertas/muros y partículas.

use crate::noise::Rng;
use crate::pixel_art::{rgba, ColonistAnim, ToolKind};

use super::pathfinding::{
    eject_point_outside_walls, is_body_wall_blocked_slice, move_with_wall_slide_slice,
};
use super::types::{
    tool_compatible_with_intent, BenchKind, BenchState, ColonistIntent, CropKind, CropStage,
    FloorItemKind, FloorState, Particle, ProfessionKind, PropKind, SaplingCell, StructureCell,
    StructureState, TileBiome, TileCell, TileKind, WallState, WorldProp,
    COLONIST_HOME_LEASH_RADIUS, MASON_BENCH_STONE_COST, PLANK_FLOOR_COST, TILE_SIZE,
    WOOD_BENCH_COST, WOOD_DOOR_PLANK_COST, WOOD_WALL_COST,
};
use super::World;

pub fn vector_to_facing(vx: f32, vy: f32) -> u8 {
    if vx.abs() > vy.abs() {
        if vx >= 0.0 {
            1
        } else {
            3
        }
    } else if vy >= 0.0 {
        0
    } else {
        2
    }
}

impl World {
    pub fn spawn_particle(
        &mut self,
        x: f32,
        y: f32,
        vx: f32,
        vy: f32,
        color: [u8; 4],
        size: i32,
        life: f32,
    ) {
        let idx = self.particle_cursor % self.particles.len();
        self.particle_cursor = self.particle_cursor.wrapping_add(1);
        self.particles[idx] = Particle {
            active: true,
            x,
            y,
            vx,
            vy,
            life,
            max_life: life,
            color,
            size,
        };
    }

    pub fn step_simulation(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        self.sim_time += dt;
        self.tick_count = self.tick_count.wrapping_add(1);

        // Ciclo día / atardecer suave
        self.time_of_day += dt * 0.012;
        if self.time_of_day >= 1.0 {
            self.time_of_day -= 1.0;
            self.cycle += 1;
        }

        // Bonificaciones activas del Árbol de Enfoque
        let focus_work_mult = self.focus_tree.work_speed_mult();
        let focus_relay_mult = self.focus_tree.relay_speed_mult();
        let focus_morale_extra = self.focus_tree.extra_morale_bonus();
        let focus_seed_bonus = self.focus_tree.bonus_seed_drop();
        let focus_move_mult = self.focus_tree.move_speed_mult();
        let focus_craft_build_mult = self.focus_tree.craft_build_mult();
        let focus_farm_mult = self.focus_tree.farm_speed_mult();
        let leader_id = self.leader_id;

        // Crecimiento gradual de cultivos (cubos de madera + Cosecha Fértil aceleran crecimiento)
        let mut farm_stage_changed = false;
        let sun_mult = if self.time_of_day > 0.15 && self.time_of_day < 0.80 {
            1.15
        } else {
            0.65
        };
        let irrigation_mult = 1.0 + (self.buckets.min(4) as f32) * 0.10;
        for idx in 0..self.farm_plots.len() {
            let fp = &mut self.farm_plots[idx];
            if !fp.active || matches!(fp.stage, CropStage::Untilled | CropStage::Mature) {
                continue;
            }
            let fert = match self.tiles[idx].variant {
                0 | 1 => 1.0,
                2 => 1.12,
                _ => 0.82,
            };
            let rate = match fp.crop {
                CropKind::Potato => 0.048,
                CropKind::Carrot => 0.056,
            };
            fp.growth =
                (fp.growth + dt * rate * fert * sun_mult * irrigation_mult * focus_farm_mult)
                    .min(1.0);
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
        for idx in 0..self.sapling_plots.len() {
            let sp = &mut self.sapling_plots[idx];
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
                let gx = idx % self.grid_w;
                let gy = idx / self.grid_w;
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
            let mut next_pid = self.props.iter().map(|p| p.id).max().unwrap_or(0) + 1;
            for (idx, (wx, wy, species)) in promoted_trees.into_iter().enumerate() {
                self.props.push(WorldProp {
                    id: next_pid,
                    kind: PropKind::Tree,
                    subtype: species % 4,
                    x: wx,
                    y: wy,
                    amount: 4,
                    sway_phase: (idx as f32 * 1.1) % std::f32::consts::TAU,
                    designated: false,
                });
                next_pid += 1;
            }
        }

        // Chispas ocasionales de la hoguera del refugio y de los hornos encendidos
        if self.tick_count % 14 == 0 {
            let mut rng = Rng::new(self.seed ^ self.tick_count);
            self.spawn_particle(
                self.refuge_x + (rng.next_f32() - 0.5) * 10.0,
                self.refuge_y - 12.0,
                (rng.next_f32() - 0.5) * 12.0,
                -22.0 - rng.next_f32() * 14.0,
                rgba(248, 198, 92, 230),
                2,
                0.85,
            );
        }
        if self.tick_count % 18 == 0 && self.built_furnaces_count > 0 {
            let mut furnace_embers: Vec<(f32, f32)> = Vec::new();
            for (idx, sc) in self.structures.iter().enumerate() {
                if sc.state == StructureState::Furnace {
                    let gx = idx % self.grid_w;
                    let gy = idx / self.grid_w;
                    furnace_embers.push((
                        (gx as f32 + 0.5) * TILE_SIZE as f32,
                        (gy as f32 + 0.5) * TILE_SIZE as f32 - 22.0,
                    ));
                }
            }
            let mut rng = Rng::new(self.seed ^ self.tick_count ^ 0xF024);
            for (fx, fy) in furnace_embers {
                self.spawn_particle(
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

        // Aura social de Carisma + presencia del Líder + Estatuas talladas (inspira dentro de 140..160px)
        let statue_positions: Vec<(f32, f32)> = self
            .structures
            .iter()
            .enumerate()
            .filter(|(_, s)| s.state == StructureState::Statue)
            .map(|(idx, _)| {
                let gx = idx % self.grid_w;
                let gy = idx / self.grid_w;
                (
                    (gx as f32 + 0.5) * TILE_SIZE as f32,
                    (gy as f32 + 0.5) * TILE_SIZE as f32,
                )
            })
            .collect();
        let col_count = self.colonists.len();
        let positions_charisma: Vec<(u32, f32, f32, f32, bool)> = self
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
            self.colonists[ci].morale_bonus = best_bonus.min(0.32);
            if best_bonus >= 0.08 && (self.tick_count + self.colonists[ci].id as u64 * 11) % 68 == 0
            {
                inspire_fx.push((cx, cy - 30.0));
            }
        }
        for (ix, iy) in inspire_fx {
            self.spawn_particle(ix, iy, 0.0, -16.0, rgba(246, 206, 92, 220), 2, 0.75);
        }

        for p in &mut self.particles {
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

        // Actualizar objetivo en vivo si el Líder está yendo a entregar una orden personal
        for ci in 0..col_count {
            if self.colonists[ci].intent == ColonistIntent::RelayOrder {
                if let Some(tid) = self.colonists[ci].target_colonist_id {
                    if let Some(&(_, tx, ty, _, confirmed)) =
                        positions_charisma.iter().find(|&&(id, _, _, _, _)| id == tid)
                    {
                        if confirmed {
                            self.colonists[ci].target_colonist_id = None;
                            self.colonists[ci].intent = ColonistIntent::Idle;
                        } else {
                            self.colonists[ci].target_x = tx;
                            self.colonists[ci].target_y = ty;
                        }
                    } else {
                        self.colonists[ci].target_colonist_id = None;
                        self.colonists[ci].intent = ColonistIntent::Idle;
                    }
                } else {
                    self.colonists[ci].intent = ColonistIntent::Idle;
                }
            }
        }

        let max_w_px = (self.grid_w as f32 - 1.5) * TILE_SIZE as f32;
        let max_h_px = (self.grid_h as f32 - 1.5) * TILE_SIZE as f32;

        // Precalcular puntos de paso con caché temporal para evitar BFS cada frame en móvil
        self.waypoints_scratch.clear();
        self.waypoints_scratch.resize(col_count, (0.0, 0.0));
        for ci in 0..col_count {
            let (cx, cy, tx, ty, cached_x, cached_y, need_refresh) = {
                let c = &mut self.colonists[ci];
                c.wp_refresh_timer -= dt;
                let waiting_for_leader = Some(c.id) != leader_id
                    && !c.order_confirmed
                    && !matches!(
                        c.intent,
                        ColonistIntent::Idle
                            | ColonistIntent::Wander
                            | ColonistIntent::Rest
                            | ColonistIntent::Sleep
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
                let wp = self.next_land_step(cx, cy, tx, ty);
                self.colonists[ci].cached_wp_x = wp.0;
                self.colonists[ci].cached_wp_y = wp.1;
                self.colonists[ci].wp_refresh_timer = 0.28;
                self.waypoints_scratch[ci] = wp;
            } else {
                self.waypoints_scratch[ci] = (cached_x, cached_y);
            }
        }

        let mut drop_events: Vec<(FloorItemKind, f32, f32, i32, bool)> = Vec::new();
        let mut remove_item_ids: Vec<u32> = Vec::new();
        let mut release_item_ids: Vec<u32> = Vec::new();
        let mut harvest_prop_ids: Vec<(u32, u8, f32, f32, bool)> = Vec::new();
        let mut levelup_fx: Vec<(f32, f32)> = Vec::new();
        let mut sleep_zzz_fx: Vec<(f32, f32)> = Vec::new();
        let mut build_fx: Vec<(f32, f32)> = Vec::new();
        let mut craft_fx: Vec<(f32, f32)> = Vec::new();
        let mut relay_fx: Vec<(f32, f32)> = Vec::new();
        let mut delivered_order_targets: Vec<u32> = Vec::new();
        let mut seed_consume_crops: Vec<CropKind> = Vec::new();
        let mut consume_tree_saplings_count = 0i32;
        let mut focus_xp_gain: f32 = dt * 0.28;
        let mut changed_storage = farm_stage_changed;

        let active_designated_props: Vec<(u32, bool, i32, u8)> = self
            .props
            .iter()
            .map(|p| (p.id, p.designated, p.amount, p.subtype))
            .collect();
        let is_prop_ready = |pid: u32, require_designated: bool| -> bool {
            active_designated_props
                .iter()
                .find(|&&(id, _, _, _)| id == pid)
                .map_or(false, |&(_, des, amt, _)| amt > 0 && (!require_designated || des))
        };
        let prop_subtype_of = |pid: u32| -> u8 {
            active_designated_props
                .iter()
                .find(|&&(id, _, _, _)| id == pid)
                .map_or(0, |&(_, _, _, sub)| sub)
        };
        let prop_amount_of = |pid: u32| -> i32 {
            active_designated_props
                .iter()
                .find(|&&(id, _, _, _)| id == pid)
                .map_or(0, |&(_, _, amt, _)| amt)
        };

        // Vasos, barriles y hornos encendidos mejoran la recuperación de descanso
        let comfort_recovery_mult = 1.0
            + ((self.cups + self.barrels * 2 + self.built_furnaces_count * 2).min(8) as f32) * 0.05;

        let mut available_wood = self.wood;
        let mut available_stone = self.stone;
        let mut available_planks = self.planks;
        let mut available_bricks = self.stone_bricks;
        let mut available_doors = self.crafted_doors;
        let mut available_furnaces = self.crafted_furnaces;
        let mut available_statues = self.crafted_statues;
        let mut avail_potato_seeds = self.potato_seeds;
        let mut avail_carrot_seeds = self.carrot_seeds;
        let mut avail_tree_saplings = self.tree_saplings;
        let leader_pos = leader_id.and_then(|lid| {
            positions_charisma
                .iter()
                .find(|&&(id, _, _, _, _)| id == lid)
                .map(|&(_, lx, ly, _, _)| (lx, ly))
        });

        let gw_ref = self.grid_w;
        let gh_ref = self.grid_h;
        let walls_ref = &mut self.walls;
        let floors_ref = &mut self.floors;
        let benches_ref = &mut self.benches;
        let farms_ref = &mut self.farm_plots;
        let structures_ref = &mut self.structures;
        let sapling_ref = &mut self.sapling_plots;
        let tiles_ref = &self.tiles;
        let tick_now = self.tick_count;

        for ci in 0..col_count {
            let (wx_step, wy_step) = self.waypoints_scratch[ci];
            let col = &mut self.colonists[ci];

            // Expulsión preventiva unificada si solapa un muro sólido
            if let Some((ex, ey)) = eject_point_outside_walls(
                col.x,
                col.y,
                col.home_x,
                col.home_y,
                gw_ref,
                gh_ref,
                max_w_px,
                max_h_px,
                walls_ref,
                tiles_ref,
            ) {
                col.x = ex;
                col.y = ey;
                col.wp_refresh_timer = 0.0;
            }

            let gx = (col.x / TILE_SIZE as f32).floor() as i32;
            let gy = (col.y / TILE_SIZE as f32).floor() as i32;
            let (cell_kind, on_plank_floor) = if gx >= 0
                && gy >= 0
                && (gx as usize) < gw_ref
                && (gy as usize) < gh_ref
            {
                let tidx = gy as usize * gw_ref + gx as usize;
                (
                    tiles_ref[tidx],
                    floors_ref[tidx].state == FloorState::WoodPlank,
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
            let in_sea = cell_kind.kind == TileKind::Sea;
            let on_mud = !on_plank_floor && cell_kind.kind == TileKind::Earth && cell_kind.variant == 2;
            let floor_speed_mult = if on_plank_floor { 1.25 } else { 1.0 };

            let stat_move = col.stats.move_multiplier() * focus_move_mult;
            let stat_phys = col.stats.physical_work_multiplier() * focus_work_mult;
            let stat_craft = col.stats.craft_work_multiplier() * focus_work_mult;
            let stat_drain = col.stats.energy_drain_multiplier();
            let stat_sleep = col.stats.sleep_recovery_multiplier();
            let morale_mult = 1.0 + col.morale_bonus;

            // Helper local para liberar reservas del colono actual
            let release_col_reservations = |c: &mut super::types::Colonist,
                                            w_s: &mut [super::types::WallCell],
                                            fl_s: &mut [super::types::FloorCell],
                                            bn_s: &mut [super::types::CarpenterBench],
                                            fm_s: &mut [super::types::FarmCell],
                                            st_s: &mut [StructureCell],
                                            sp_s: &mut [SaplingCell],
                                            rel_items: &mut Vec<u32>| {
                if let Some(iid) = c.target_item_id.take() {
                    rel_items.push(iid);
                }
                if let Some(widx) = c.target_wall_tile.take() {
                    if let Some(wc) = w_s.get_mut(widx) {
                        if wc.reserved_by == Some(c.id) {
                            wc.reserved_by = None;
                        }
                    }
                }
                if let Some(flidx) = c.target_floor_tile.take() {
                    if let Some(fl) = fl_s.get_mut(flidx) {
                        if fl.reserved_by == Some(c.id) {
                            fl.reserved_by = None;
                        }
                    }
                }
                if let Some(bid) = c.target_bench_id.take() {
                    if let Some(b) = bn_s.iter_mut().find(|b| b.id == bid) {
                        if b.reserved_by == Some(c.id) {
                            b.reserved_by = None;
                        }
                    }
                }
                if let Some(fidx) = c.target_farm_tile.take() {
                    if let Some(fc) = fm_s.get_mut(fidx) {
                        if fc.reserved_by == Some(c.id) {
                            fc.reserved_by = None;
                        }
                    }
                }
                if let Some(sidx) = c.target_structure_tile.take() {
                    if let Some(sc) = st_s.get_mut(sidx) {
                        if sc.reserved_by == Some(c.id) {
                            sc.reserved_by = None;
                        }
                    }
                }
                if let Some(spidx) = c.target_sapling_tile.take() {
                    if let Some(sp) = sp_s.get_mut(spidx) {
                        if sp.reserved_by == Some(c.id) {
                            sp.reserved_by = None;
                        }
                    }
                }
                c.target_colonist_id = None;
            };

            // 0. Si el colono agota energías, dormir hasta recuperarse
            if col.energy <= 0.01 && col.intent != ColonistIntent::Sleep {
                release_col_reservations(
                    col,
                    walls_ref,
                    floors_ref,
                    benches_ref,
                    farms_ref,
                    structures_ref,
                    sapling_ref,
                    &mut release_item_ids,
                );
                if let Some(carried) = col.carrying_item.take() {
                    let amt = col.carry_amount.max(1);
                    drop_events.push((carried, col.x, col.y, amt, false));
                    col.carry_amount = 0;
                    col.rebuild_sprite_cache();
                    changed_storage = true;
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

            // Si un colono no-líder tiene una orden laboral sin confirmar, espera a que el Líder se acerque a indicársela (con timeout de seguridad de 6.5s)
            if Some(col.id) == leader_id {
                col.order_confirmed = true;
            }
            let awaits_leader_order = Some(col.id) != leader_id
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
                );
            if awaits_leader_order {
                col.order_wait_timer += dt;
                if col.order_wait_timer >= 6.5 || leader_pos.is_none() {
                    col.order_confirmed = true;
                    col.order_wait_timer = 0.0;
                } else {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.stuck_timer = 0.0;
                    if let Some((lx, ly)) = leader_pos {
                        col.facing = vector_to_facing(lx - col.x, ly - col.y);
                    }
                    col.anim = if in_sea {
                        ColonistAnim::Swim
                    } else {
                        ColonistAnim::Idle
                    };
                    col.anim_time += dt * 3.0;
                    continue;
                }
            }

            // Validación estricta de herramienta vs labor
            if !tool_compatible_with_intent(col.equipped_tool, col.intent) {
                release_col_reservations(
                    col,
                    walls_ref,
                    floors_ref,
                    benches_ref,
                    farms_ref,
                    structures_ref,
                    sapling_ref,
                    &mut release_item_ids,
                );
                col.target_prop_id = None;
                col.work_progress = 0.0;
                col.stuck_timer = 0.0;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
                continue;
            }

            if col.intent == ColonistIntent::Idle || col.intent == ColonistIntent::Rest {
                col.vx = 0.0;
                col.vy = 0.0;
                col.stuck_timer = 0.0;
                col.anim = if in_sea {
                    ColonistAnim::Swim
                } else {
                    ColonistAnim::Idle
                };
                col.anim_time += dt * 3.0;
                col.energy =
                    (col.energy + dt * 0.09 * stat_sleep * comfort_recovery_mult).min(1.0);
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
                        let ang = ((tick_now as f32 * 0.37) + (col.id as f32 * 2.09))
                            % std::f32::consts::TAU;
                        let r = 48.0 + ((col.id * 37 + tick_now as u32 * 13) % 105) as f32;
                        col.target_x = (col.home_x + ang.cos() * r).clamp(64.0, max_w_px);
                        col.target_y = (col.home_y + ang.sin() * r * 0.85).clamp(64.0, max_h_px);
                    }
                    col.last_dist_to_target =
                        ((col.target_x - col.x).powi(2) + (col.target_y - col.y).powi(2)).sqrt();
                    col.wp_refresh_timer = 0.0;
                    col.intent = ColonistIntent::Wander;
                }
                continue;
            }

            col.idle_timer = 0.0;

            // Estado de sueño
            if col.intent == ColonistIntent::Sleep {
                let d2_sleep = (col.target_x - col.x).powi(2) + (col.target_y - col.y).powi(2);
                if d2_sleep > 16.0 * 16.0 && col.energy > 0.03 {
                    let dx = wx_step - col.x;
                    let dy = wy_step - col.y;
                    let d = (dx * dx + dy * dy).sqrt().max(0.001);
                    let sp = if in_sea {
                        30.0
                    } else {
                        46.0 * stat_move * floor_speed_mult
                    };
                    col.vx = (dx / d) * sp;
                    col.vy = (dy / d) * sp;
                    move_with_wall_slide_slice(
                        col, sp, wx_step, wy_step, dt, gw_ref, gh_ref, max_w_px, max_h_px, walls_ref,
                    );
                    col.facing = vector_to_facing(col.vx, col.vy);
                    col.anim = if in_sea {
                        ColonistAnim::Swim
                    } else {
                        ColonistAnim::Walk
                    };
                    col.anim_time += dt * 5.2 * stat_move;
                    col.energy = (col.energy - dt * 0.006 * stat_drain).max(0.0);
                } else {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.anim = ColonistAnim::Sleep;
                    col.anim_time += dt * 2.0;
                    col.energy =
                        (col.energy + dt * 0.16 * stat_sleep * comfort_recovery_mult).min(1.0);
                    if (tick_now + col.id as u64 * 17) % 42 == 0 {
                        sleep_zzz_fx.push((col.x - 10.0, col.y - 24.0));
                    }
                    if col.energy >= 0.99 {
                        col.energy = 1.0;
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                    }
                }
                continue;
            }

            // Validar persistencia de objetivos activos
            if matches!(
                col.intent,
                ColonistIntent::GatherWood
                    | ColonistIntent::GatherStone
                    | ColonistIntent::CutShrub
            ) {
                if let Some(pid) = col.target_prop_id {
                    if !is_prop_ready(pid, true) {
                        col.target_prop_id = None;
                        col.work_progress = 0.0;
                        col.stuck_timer = 0.0;
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                        continue;
                    }
                }
            }

            if col.intent == ColonistIntent::BuildWall {
                let wall_st = col
                    .target_wall_tile
                    .and_then(|idx| walls_ref.get(idx))
                    .map(|w| w.state);
                let has_mat = match wall_st {
                    Some(WallState::WoodBlueprint) => {
                        (col.carrying_item.map_or(false, |k| k.is_wood())
                            && col.carry_amount >= WOOD_WALL_COST)
                            || available_wood >= WOOD_WALL_COST
                    }
                    Some(WallState::DoorBlueprint) => {
                        (col.carrying_item == Some(FloorItemKind::WoodenDoor)
                            && col.carry_amount >= 1)
                            || available_doors >= 1
                            || (col.carrying_item == Some(FloorItemKind::Plank)
                                && col.carry_amount >= WOOD_DOOR_PLANK_COST)
                            || available_planks >= WOOD_DOOR_PLANK_COST
                    }
                    _ => false,
                };
                if !has_mat {
                    release_col_reservations(
                        col,
                        walls_ref,
                        floors_ref,
                        benches_ref,
                        farms_ref,
                        structures_ref,
                        sapling_ref,
                        &mut release_item_ids,
                    );
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            if col.intent == ColonistIntent::BuildFloor {
                let valid = col
                    .target_floor_tile
                    .and_then(|idx| floors_ref.get(idx))
                    .map_or(false, |f| f.state == FloorState::WoodPlankBlueprint);
                let has_planks = (col.carrying_item == Some(FloorItemKind::Plank)
                    && col.carry_amount >= PLANK_FLOOR_COST)
                    || available_planks >= PLANK_FLOOR_COST;
                if !valid || !has_planks {
                    release_col_reservations(
                        col,
                        walls_ref,
                        floors_ref,
                        benches_ref,
                        farms_ref,
                        structures_ref,
                        sapling_ref,
                        &mut release_item_ids,
                    );
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            if col.intent == ColonistIntent::BuildBench {
                let target_kind = col
                    .target_bench_id
                    .and_then(|bid| benches_ref.iter().find(|b| b.id == bid && b.state == BenchState::Blueprint))
                    .map(|b| b.kind);
                let has_mat = match target_kind {
                    Some(BenchKind::Carpenter) => {
                        (col.carrying_item.map_or(false, |k| k.is_wood())
                            && col.carry_amount >= WOOD_BENCH_COST)
                            || available_wood >= WOOD_BENCH_COST
                    }
                    Some(BenchKind::Mason) => {
                        (col.carrying_item == Some(FloorItemKind::Stone)
                            && col.carry_amount >= MASON_BENCH_STONE_COST)
                            || available_stone >= MASON_BENCH_STONE_COST
                    }
                    None => false,
                };
                if !has_mat {
                    release_col_reservations(
                        col,
                        walls_ref,
                        floors_ref,
                        benches_ref,
                        farms_ref,
                        structures_ref,
                        sapling_ref,
                        &mut release_item_ids,
                    );
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            if col.intent == ColonistIntent::CraftCarpenter {
                let valid = col
                    .target_bench_id
                    .and_then(|bid| benches_ref.iter().find(|b| b.id == bid))
                    .map_or(false, |b| {
                        let need = b.active_recipe.ingredient_cost();
                        let has_ing = match b.active_recipe {
                            super::types::CraftRecipe::Planks => available_wood >= need,
                            super::types::CraftRecipe::StoneBricks => available_stone >= need,
                            super::types::CraftRecipe::Furnace
                            | super::types::CraftRecipe::Statue => available_bricks >= need,
                            _ => available_planks >= need,
                        };
                        b.state == BenchState::Built
                            && (b.auto_craft || b.queued_orders > 0)
                            && has_ing
                    });
                if !valid {
                    release_col_reservations(
                        col,
                        walls_ref,
                        floors_ref,
                        benches_ref,
                        farms_ref,
                        structures_ref,
                        sapling_ref,
                        &mut release_item_ids,
                    );
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            if col.intent == ColonistIntent::BuildStructure {
                let st_kind = col
                    .target_structure_tile
                    .and_then(|idx| structures_ref.get(idx))
                    .map(|s| s.state);
                let has_mat = match st_kind {
                    Some(StructureState::FurnaceBlueprint) => {
                        (col.carrying_item == Some(FloorItemKind::FurnaceItem)
                            && col.carry_amount >= 1)
                            || available_furnaces >= 1
                    }
                    Some(StructureState::StatueBlueprint) => {
                        (col.carrying_item == Some(FloorItemKind::StatueItem)
                            && col.carry_amount >= 1)
                            || available_statues >= 1
                    }
                    _ => false,
                };
                if !has_mat {
                    release_col_reservations(
                        col,
                        walls_ref,
                        floors_ref,
                        benches_ref,
                        farms_ref,
                        structures_ref,
                        sapling_ref,
                        &mut release_item_ids,
                    );
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            if col.intent == ColonistIntent::PlantTree {
                let valid = col
                    .target_sapling_tile
                    .and_then(|idx| sapling_ref.get(idx))
                    .map_or(false, |sp| sp.active && !sp.planted);
                let has_sapling = (col.carrying_item == Some(FloorItemKind::TreeSapling)
                    && col.carry_amount >= 1)
                    || avail_tree_saplings > 0;
                if !valid || !has_sapling {
                    release_col_reservations(
                        col,
                        walls_ref,
                        floors_ref,
                        benches_ref,
                        farms_ref,
                        structures_ref,
                        sapling_ref,
                        &mut release_item_ids,
                    );
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            if col.intent == ColonistIntent::TendFarm {
                let valid = col
                    .target_farm_tile
                    .and_then(|idx| farms_ref.get(idx))
                    .map_or(false, |f| {
                        f.active && matches!(f.stage, CropStage::Untilled | CropStage::Mature)
                    });
                if !valid {
                    release_col_reservations(
                        col,
                        walls_ref,
                        floors_ref,
                        benches_ref,
                        farms_ref,
                        structures_ref,
                        sapling_ref,
                        &mut release_item_ids,
                    );
                    col.work_progress = 0.0;
                    col.stuck_timer = 0.0;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                    continue;
                }
            }

            if col.intent == ColonistIntent::Wander {
                let dist_home = (col.x - col.home_x).hypot(col.y - col.home_y);
                let target_dist_home =
                    (col.target_x - col.home_x).hypot(col.target_y - col.home_y);
                if dist_home > COLONIST_HOME_LEASH_RADIUS
                    || target_dist_home > COLONIST_HOME_LEASH_RADIUS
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
                        drop_events.push((kind, col.target_x, col.target_y, amt, true));
                        changed_storage = true;
                        if col.add_profession_xp(ProfessionKind::Hauler, 20) {
                            levelup_fx.push((col.x, col.y));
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
                            drop_events.push((kind, col.x, col.y, amt, false));
                            changed_storage = true;
                        }
                        col.carry_amount = 0;
                        col.target_item_id = None;
                        col.stuck_timer = 0.0;
                        col.wp_refresh_timer = 0.0;
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                        col.rebuild_sprite_cache();
                        continue;
                    }

                    let dx = wx_step - col.x;
                    let dy = wy_step - col.y;
                    let d = (dx * dx + dy * dy).sqrt().max(0.001);
                    let prof_bonus = 1.0 + col.profession_level(ProfessionKind::Hauler) as f32 * 0.05;
                    let base = if in_sea {
                        36.0
                    } else if on_mud {
                        54.0 * prof_bonus * stat_move
                    } else {
                        70.0 * prof_bonus * stat_move * floor_speed_mult
                    };
                    col.vx = (dx / d) * base;
                    col.vy = (dy / d) * base;
                    move_with_wall_slide_slice(
                        col, base, wx_step, wy_step, dt, gw_ref, gh_ref, max_w_px, max_h_px,
                        walls_ref,
                    );
                    col.facing = vector_to_facing(col.vx, col.vy);
                    col.anim = if in_sea {
                        ColonistAnim::Swim
                    } else {
                        ColonistAnim::Carry
                    };
                    col.anim_time += dt * 7.5 * stat_move;
                    col.energy = (col.energy - dt * 0.015 * stat_drain).max(0.0);
                }
                continue;
            }

            // 2. Acercarse al objetivo con deslizamiento lateral
            let reach_dist = match col.intent {
                ColonistIntent::EquipTool | ColonistIntent::PickupItem => 24.0,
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
                    release_col_reservations(
                        col,
                        walls_ref,
                        floors_ref,
                        benches_ref,
                        farms_ref,
                        structures_ref,
                        sapling_ref,
                        &mut release_item_ids,
                    );
                    let tile_cx = ((col.x / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
                    let tile_cy = ((col.y / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
                    let ndx = tile_cx - col.x;
                    let ndy = tile_cy - col.y;
                    let nd = (ndx * ndx + ndy * ndy).sqrt();
                    if nd > 2.0 {
                        let step_x = (col.x + (ndx / nd) * 6.0).clamp(64.0, max_w_px);
                        let step_y = (col.y + (ndy / nd) * 6.0).clamp(64.0, max_h_px);
                        if !is_body_wall_blocked_slice(step_x, step_y, gw_ref, gh_ref, walls_ref) {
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
                    continue;
                }

                let dx = wx_step - col.x;
                let dy = wy_step - col.y;
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                let base_speed = match col.intent {
                    ColonistIntent::Wander => 38.0 * stat_move,
                    ColonistIntent::RelayOrder => 78.0 * stat_move * focus_relay_mult,
                    _ => 66.0 * stat_move,
                };
                let speed = if in_sea {
                    32.0
                } else if on_mud {
                    base_speed * 0.78
                } else {
                    base_speed * floor_speed_mult
                };
                col.vx = (dx / d) * speed;
                col.vy = (dy / d) * speed;
                move_with_wall_slide_slice(
                    col, speed, wx_step, wy_step, dt, gw_ref, gh_ref, max_w_px, max_h_px, walls_ref,
                );
                col.facing = vector_to_facing(col.vx, col.vy);
                col.anim = if in_sea {
                    ColonistAnim::Swim
                } else if col.carrying_item.is_some() {
                    ColonistAnim::Carry
                } else {
                    ColonistAnim::Walk
                };
                col.anim_time += dt
                    * stat_move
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
                col.energy = (col.energy - dt * drain * stat_drain).max(0.0);
                continue;
            }

            col.stuck_timer = 0.0;

            // 3. Ejecución al llegar al objetivo
            match col.intent {
                ColonistIntent::EquipTool => {
                    if let Some(iid) = col.target_item_id {
                        if let Some(item) = self.floor_items.iter().find(|it| it.id == iid) {
                            if let Some(new_tool) = item.kind.to_tool() {
                                if let Some(old_kind) = FloorItemKind::from_tool(col.equipped_tool)
                                {
                                    drop_events.push((old_kind, col.x + 8.0, col.y + 4.0, 1, false));
                                }
                                col.equipped_tool = new_tool;
                                remove_item_ids.push(iid);
                                changed_storage = true;
                                col.rebuild_sprite_cache();
                            }
                        }
                    }
                    col.target_item_id = None;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                }
                ColonistIntent::PickupItem => {
                    if let Some(iid) = col.target_item_id {
                        if let Some(item) = self.floor_items.iter().find(|it| it.id == iid) {
                            col.carrying_item = Some(item.kind);
                            col.carry_amount = item.amount;
                            remove_item_ids.push(iid);
                            changed_storage = true;
                            col.rebuild_sprite_cache();
                        }
                    }
                    col.target_item_id = None;
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Carry;
                }
                ColonistIntent::GatherWood
                | ColonistIntent::GatherStone
                | ColonistIntent::GatherFood => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let (matching_prof, base_xp) = match col.intent {
                        ColonistIntent::GatherWood => (ProfessionKind::Lumberjack, 25u32),
                        ColonistIntent::GatherStone => (ProfessionKind::Miner, 28u32),
                        _ => (ProfessionKind::Farmer, 22u32),
                    };
                    let prof_level = col.profession_level(matching_prof);
                    let prof_mult = 1.0 + (prof_level as f32 * 0.08);
                    let tool_mult = match (col.intent, col.equipped_tool) {
                        (ColonistIntent::GatherWood, ToolKind::Axe) => 1.5,
                        (ColonistIntent::GatherStone, ToolKind::Pickaxe) => 1.5,
                        (ColonistIntent::GatherStone, ToolKind::Chisel) => 1.3,
                        (ColonistIntent::GatherFood, ToolKind::Hoe)
                        | (ColonistIntent::GatherFood, ToolKind::Shovel) => 1.35,
                        _ => 1.0,
                    };
                    let total_mult = tool_mult * prof_mult * stat_phys * morale_mult;
                    col.anim_time += dt * 8.0 * total_mult;
                    col.work_progress += dt * total_mult;
                    col.energy = (col.energy - dt * 0.028 * stat_drain).max(0.0);

                    if col.work_progress >= 1.8 {
                        col.work_progress = 0.0;
                        let item_kind = match col.intent {
                            ColonistIntent::GatherWood => {
                                let sp_sub = col.target_prop_id.map_or(0, prop_subtype_of);
                                FloorItemKind::wood_from_tree_species(sp_sub)
                            }
                            ColonistIntent::GatherStone => {
                                let ore_sub = col.target_prop_id.map_or(1, prop_subtype_of);
                                if ore_sub == 0 {
                                    FloorItemKind::Coal
                                } else {
                                    FloorItemKind::Stone
                                }
                            }
                            _ => FloorItemKind::Berries,
                        };
                        col.carrying_item = Some(item_kind);
                        col.carry_amount = col.stats.carry_capacity();
                        col.rebuild_sprite_cache();

                        let xp_gain = if tool_mult > 1.0 {
                            base_xp + 10
                        } else {
                            base_xp
                        };
                        if col.add_profession_xp(matching_prof, xp_gain) {
                            levelup_fx.push((col.x, col.y));
                        }
                        if col.intent == ColonistIntent::GatherStone
                            && col.has_profession(ProfessionKind::Mason)
                            && col.add_profession_xp(ProfessionKind::Mason, 10)
                        {
                            levelup_fx.push((col.x, col.y));
                        }

                        if let Some(pid) = col.target_prop_id {
                            // Cada árbol derribado (último golpe) deja un brote de árbol replantable
                            if col.intent == ColonistIntent::GatherWood && prop_amount_of(pid) <= 1 {
                                drop_events.push((
                                    FloorItemKind::TreeSapling,
                                    col.x + 10.0,
                                    col.y + 4.0,
                                    1,
                                    false,
                                ));
                            }
                            harvest_prop_ids.push((pid, item_kind as u8, col.x, col.y, false));
                        }
                        focus_xp_gain += 2.5;
                        col.target_prop_id = None;
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::CutShrub => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col.profession_level(ProfessionKind::Lumberjack);
                    let prof_mult = 1.0 + (prof_level as f32 * 0.08);
                    let tool_mult = match col.equipped_tool {
                        ToolKind::Axe => 1.5,
                        ToolKind::Sword => 1.35,
                        ToolKind::Hoe => 1.25,
                        _ => 1.0,
                    };
                    let total_mult = tool_mult * prof_mult * stat_phys * morale_mult;
                    col.anim_time += dt * 8.5 * total_mult;
                    col.work_progress += dt * total_mult;
                    col.energy = (col.energy - dt * 0.022 * stat_drain).max(0.0);

                    if col.work_progress >= 1.05 {
                        col.work_progress = 0.0;
                        col.carrying_item = Some(FloorItemKind::Sticks);
                        col.carry_amount = col.stats.carry_capacity();
                        col.rebuild_sprite_cache();

                        let xp_gain = if tool_mult > 1.0 { 22 } else { 16 };
                        if col.add_profession_xp(ProfessionKind::Lumberjack, xp_gain) {
                            levelup_fx.push((col.x, col.y));
                        }

                        if let Some(pid) = col.target_prop_id {
                            harvest_prop_ids.push((
                                pid,
                                FloorItemKind::Sticks as u8,
                                col.x,
                                col.y,
                                true,
                            ));
                        }
                        // Arbustos silvestres sueltan semillas o algún brote de árbol joven
                        if (tick_now + col.id as u64) % 2 == 0 {
                            let drop_k = match (tick_now / 2 + col.id as u64) % 5 {
                                0 | 1 => FloorItemKind::PotatoSeed,
                                2 | 3 => FloorItemKind::CarrotSeed,
                                _ => FloorItemKind::TreeSapling,
                            };
                            drop_events.push((drop_k, col.x + 6.0, col.y + 4.0, 1, false));
                        }
                        focus_xp_gain += 2.0;
                        col.target_prop_id = None;
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::BuildWall => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col.profession_level(ProfessionKind::Builder);
                    let mult = (1.0 + prof_level as f32 * 0.10)
                        * stat_phys
                        * morale_mult
                        * focus_craft_build_mult;
                    col.anim_time += dt * 8.0 * mult;
                    col.energy = (col.energy - dt * 0.026 * stat_drain).max(0.0);

                    if let Some(widx) = col.target_wall_tile {
                        if let Some(wc) = walls_ref.get_mut(widx) {
                            wc.progress += dt * mult;
                            if wc.progress >= 1.35 {
                                let (new_state, consumed) = match wc.state {
                                    WallState::WoodBlueprint => {
                                        let carrying_wood =
                                            col.carrying_item.map_or(false, |k| k.is_wood());
                                        let ok = if carrying_wood
                                            && col.carry_amount >= WOOD_WALL_COST
                                        {
                                            col.carry_amount -= WOOD_WALL_COST;
                                            if col.carry_amount <= 0 {
                                                col.carrying_item = None;
                                                col.carry_amount = 0;
                                                col.rebuild_sprite_cache();
                                            }
                                            true
                                        } else if available_wood >= WOOD_WALL_COST {
                                            available_wood -= WOOD_WALL_COST;
                                            true
                                        } else {
                                            false
                                        };
                                        (WallState::WoodWall, ok)
                                    }
                                    WallState::DoorBlueprint => {
                                        let ok = if col.carrying_item
                                            == Some(FloorItemKind::WoodenDoor)
                                            && col.carry_amount >= 1
                                        {
                                            col.carry_amount -= 1;
                                            if col.carry_amount <= 0 {
                                                col.carrying_item = None;
                                                col.carry_amount = 0;
                                                col.rebuild_sprite_cache();
                                            }
                                            true
                                        } else if available_doors >= 1 {
                                            available_doors -= 1;
                                            true
                                        } else if col.carrying_item == Some(FloorItemKind::Plank)
                                            && col.carry_amount >= WOOD_DOOR_PLANK_COST
                                        {
                                            col.carry_amount -= WOOD_DOOR_PLANK_COST;
                                            if col.carry_amount <= 0 {
                                                col.carrying_item = None;
                                                col.carry_amount = 0;
                                                col.rebuild_sprite_cache();
                                            }
                                            true
                                        } else if available_planks >= WOOD_DOOR_PLANK_COST {
                                            available_planks -= WOOD_DOOR_PLANK_COST;
                                            true
                                        } else {
                                            false
                                        };
                                        (WallState::WoodDoor, ok)
                                    }
                                    other => (other, false),
                                };

                                if consumed {
                                    wc.state = new_state;
                                    wc.progress = 1.0;
                                    wc.max_durability = if new_state == WallState::WoodDoor {
                                        220
                                    } else {
                                        260
                                    };
                                    wc.durability = wc.max_durability;
                                    wc.reserved_by = None;
                                    build_fx.push((col.target_x, col.target_y));
                                    if col.add_profession_xp(ProfessionKind::Builder, 30) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    focus_xp_gain += 3.0;
                                    changed_storage = true;
                                } else {
                                    wc.progress = 0.0;
                                    wc.reserved_by = None;
                                }
                                col.target_wall_tile = None;
                                col.intent = ColonistIntent::Idle;
                                col.anim = ColonistAnim::Idle;
                            }
                        }
                    } else {
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::BuildFloor => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col.profession_level(ProfessionKind::Builder);
                    let mult = (1.0 + prof_level as f32 * 0.10)
                        * stat_phys
                        * morale_mult
                        * focus_craft_build_mult;
                    col.anim_time += dt * 8.0 * mult;
                    col.energy = (col.energy - dt * 0.022 * stat_drain).max(0.0);

                    if let Some(flidx) = col.target_floor_tile {
                        if let Some(fc) = floors_ref.get_mut(flidx) {
                            fc.progress += dt * mult;
                            if fc.progress >= 1.05 {
                                let consumed = if col.carrying_item == Some(FloorItemKind::Plank)
                                    && col.carry_amount >= PLANK_FLOOR_COST
                                {
                                    col.carry_amount -= PLANK_FLOOR_COST;
                                    if col.carry_amount <= 0 {
                                        col.carrying_item = None;
                                        col.carry_amount = 0;
                                        col.rebuild_sprite_cache();
                                    }
                                    true
                                } else if available_planks >= PLANK_FLOOR_COST {
                                    available_planks -= PLANK_FLOOR_COST;
                                    true
                                } else {
                                    false
                                };
                                if consumed {
                                    fc.state = FloorState::WoodPlank;
                                    fc.progress = 1.0;
                                    fc.max_durability = fc.max_durability.max(180);
                                    fc.durability = fc.max_durability;
                                    fc.reserved_by = None;
                                    build_fx.push((col.target_x, col.target_y));
                                    if col.add_profession_xp(ProfessionKind::Builder, 22) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    focus_xp_gain += 2.2;
                                    changed_storage = true;
                                } else {
                                    fc.progress = 0.0;
                                    fc.reserved_by = None;
                                }
                                col.target_floor_tile = None;
                                col.intent = ColonistIntent::Idle;
                                col.anim = ColonistAnim::Idle;
                            }
                        }
                    } else {
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::BuildBench => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col
                        .profession_level(ProfessionKind::Builder)
                        .max(col.profession_level(ProfessionKind::Mason));
                    let mult = (1.0 + prof_level as f32 * 0.10)
                        * stat_phys
                        * morale_mult
                        * focus_craft_build_mult;
                    col.anim_time += dt * 8.0 * mult;
                    col.energy = (col.energy - dt * 0.026 * stat_drain).max(0.0);

                    if let Some(bid) = col.target_bench_id {
                        if let Some(bench) = benches_ref.iter_mut().find(|b| b.id == bid) {
                            bench.build_progress += dt * mult;
                            if bench.build_progress >= 1.5 {
                                let consumed = match bench.kind {
                                    BenchKind::Carpenter => {
                                        let carrying_wood =
                                            col.carrying_item.map_or(false, |k| k.is_wood());
                                        if carrying_wood && col.carry_amount >= WOOD_BENCH_COST {
                                            col.carry_amount -= WOOD_BENCH_COST;
                                            if col.carry_amount <= 0 {
                                                col.carrying_item = None;
                                                col.carry_amount = 0;
                                                col.rebuild_sprite_cache();
                                            }
                                            true
                                        } else if available_wood >= WOOD_BENCH_COST {
                                            available_wood -= WOOD_BENCH_COST;
                                            true
                                        } else {
                                            false
                                        }
                                    }
                                    BenchKind::Mason => {
                                        if col.carrying_item == Some(FloorItemKind::Stone)
                                            && col.carry_amount >= MASON_BENCH_STONE_COST
                                        {
                                            col.carry_amount -= MASON_BENCH_STONE_COST;
                                            if col.carry_amount <= 0 {
                                                col.carrying_item = None;
                                                col.carry_amount = 0;
                                                col.rebuild_sprite_cache();
                                            }
                                            true
                                        } else if available_stone >= MASON_BENCH_STONE_COST {
                                            available_stone -= MASON_BENCH_STONE_COST;
                                            true
                                        } else {
                                            false
                                        }
                                    }
                                };
                                if consumed {
                                    bench.state = BenchState::Built;
                                    bench.build_progress = 1.0;
                                    bench.max_durability = bench.max_durability.max(
                                        if bench.kind == BenchKind::Mason { 320 } else { 240 },
                                    );
                                    bench.durability = bench.max_durability;
                                    bench.reserved_by = None;
                                    build_fx.push((bench.x, bench.y));
                                    let xp_prof = if bench.kind == BenchKind::Mason
                                        && col.has_profession(ProfessionKind::Mason)
                                    {
                                        ProfessionKind::Mason
                                    } else {
                                        ProfessionKind::Builder
                                    };
                                    if col.add_profession_xp(xp_prof, 38) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    focus_xp_gain += 3.5;
                                    changed_storage = true;
                                } else {
                                    bench.build_progress = 0.0;
                                    bench.reserved_by = None;
                                }
                                col.target_bench_id = None;
                                col.intent = ColonistIntent::Idle;
                                col.anim = ColonistAnim::Idle;
                            }
                        }
                    } else {
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::CraftCarpenter => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let is_mason_bench = col
                        .target_bench_id
                        .and_then(|bid| benches_ref.iter().find(|b| b.id == bid))
                        .map_or(false, |b| b.kind == BenchKind::Mason);
                    let prof_level = if is_mason_bench {
                        col.profession_level(ProfessionKind::Mason)
                            .max(col.profession_level(ProfessionKind::Builder))
                    } else {
                        col.profession_level(ProfessionKind::Cook)
                            .max(col.profession_level(ProfessionKind::Builder))
                    };
                    let prof_mult = 1.0 + prof_level as f32 * 0.09;
                    let tool_mult = if is_mason_bench && col.equipped_tool == ToolKind::Chisel {
                        1.45
                    } else {
                        1.0
                    };
                    let mult = prof_mult * tool_mult * stat_craft * morale_mult * focus_craft_build_mult;
                    col.anim_time += dt * 8.5 * mult;
                    col.energy = (col.energy - dt * 0.022 * stat_drain).max(0.0);

                    if let Some(bid) = col.target_bench_id {
                        if let Some(bench) = benches_ref.iter_mut().find(|b| b.id == bid) {
                            let recipe = bench.active_recipe;
                            bench.craft_progress += dt * mult;
                            col.work_progress = bench.craft_progress;
                            if bench.craft_progress >= recipe.work_time() {
                                let cost = recipe.ingredient_cost();
                                let consumed = match recipe {
                                    super::types::CraftRecipe::Planks => {
                                        if available_wood >= cost {
                                            available_wood -= cost;
                                            true
                                        } else {
                                            false
                                        }
                                    }
                                    super::types::CraftRecipe::StoneBricks => {
                                        if available_stone >= cost {
                                            available_stone -= cost;
                                            true
                                        } else {
                                            false
                                        }
                                    }
                                    super::types::CraftRecipe::Furnace
                                    | super::types::CraftRecipe::Statue => {
                                        if available_bricks >= cost {
                                            available_bricks -= cost;
                                            true
                                        } else {
                                            false
                                        }
                                    }
                                    _ => {
                                        if available_planks >= cost {
                                            available_planks -= cost;
                                            true
                                        } else {
                                            false
                                        }
                                    }
                                };
                                bench.craft_progress = 0.0;
                                col.work_progress = 0.0;
                                bench.reserved_by = None;

                                if consumed {
                                    if bench.queued_orders > 0 {
                                        bench.queued_orders -= 1;
                                    }
                                    bench.durability = bench.durability.saturating_sub(1).max(1);
                                    let out_kind = recipe.output_item();
                                    let out_qty = recipe.output_qty();
                                    if col.carrying_item.is_none() {
                                        col.carrying_item = Some(out_kind);
                                        col.carry_amount = out_qty;
                                        col.rebuild_sprite_cache();
                                    } else {
                                        drop_events.push((
                                            out_kind,
                                            bench.x + 12.0,
                                            bench.y + 8.0,
                                            out_qty,
                                            false,
                                        ));
                                    }
                                    craft_fx.push((bench.x, bench.y));
                                    let xp_target = if bench.kind == BenchKind::Mason {
                                        if col.has_profession(ProfessionKind::Mason) {
                                            ProfessionKind::Mason
                                        } else {
                                            ProfessionKind::Builder
                                        }
                                    } else if col.has_profession(ProfessionKind::Cook) {
                                        ProfessionKind::Cook
                                    } else {
                                        ProfessionKind::Builder
                                    };
                                    if col.add_profession_xp(xp_target, 30) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    focus_xp_gain += 3.0;
                                    changed_storage = true;
                                }
                                col.target_bench_id = None;
                                col.intent = ColonistIntent::Idle;
                                col.anim = ColonistAnim::Idle;
                            }
                        }
                    } else {
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::BuildStructure => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col
                        .profession_level(ProfessionKind::Mason)
                        .max(col.profession_level(ProfessionKind::Builder));
                    let tool_mult = if col.equipped_tool == ToolKind::Chisel { 1.35 } else { 1.0 };
                    let mult = (1.0 + prof_level as f32 * 0.10)
                        * tool_mult
                        * stat_phys
                        * morale_mult
                        * focus_craft_build_mult;
                    col.anim_time += dt * 8.0 * mult;
                    col.energy = (col.energy - dt * 0.025 * stat_drain).max(0.0);

                    if let Some(sidx) = col.target_structure_tile {
                        if let Some(sc) = structures_ref.get_mut(sidx) {
                            sc.progress += dt * mult;
                            if sc.progress >= 1.35 {
                                let (new_state, consumed) = match sc.state {
                                    StructureState::FurnaceBlueprint => {
                                        let ok = if col.carrying_item == Some(FloorItemKind::FurnaceItem)
                                            && col.carry_amount >= 1
                                        {
                                            col.carry_amount -= 1;
                                            if col.carry_amount <= 0 {
                                                col.carrying_item = None;
                                                col.carry_amount = 0;
                                                col.rebuild_sprite_cache();
                                            }
                                            true
                                        } else if available_furnaces >= 1 {
                                            available_furnaces -= 1;
                                            true
                                        } else {
                                            false
                                        };
                                        (StructureState::Furnace, ok)
                                    }
                                    StructureState::StatueBlueprint => {
                                        let ok = if col.carrying_item == Some(FloorItemKind::StatueItem)
                                            && col.carry_amount >= 1
                                        {
                                            col.carry_amount -= 1;
                                            if col.carry_amount <= 0 {
                                                col.carrying_item = None;
                                                col.carry_amount = 0;
                                                col.rebuild_sprite_cache();
                                            }
                                            true
                                        } else if available_statues >= 1 {
                                            available_statues -= 1;
                                            true
                                        } else {
                                            false
                                        };
                                        (StructureState::Statue, ok)
                                    }
                                    other => (other, false),
                                };
                                if consumed {
                                    sc.state = new_state;
                                    sc.progress = 1.0;
                                    sc.max_durability = if new_state == StructureState::Statue {
                                        500
                                    } else {
                                        400
                                    };
                                    sc.durability = sc.max_durability;
                                    sc.reserved_by = None;
                                    build_fx.push((col.target_x, col.target_y));
                                    let xp_prof = if col.has_profession(ProfessionKind::Mason) {
                                        ProfessionKind::Mason
                                    } else {
                                        ProfessionKind::Builder
                                    };
                                    if col.add_profession_xp(xp_prof, 35) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    focus_xp_gain += 3.5;
                                    changed_storage = true;
                                } else {
                                    sc.progress = 0.0;
                                    sc.reserved_by = None;
                                }
                                col.target_structure_tile = None;
                                col.intent = ColonistIntent::Idle;
                                col.anim = ColonistAnim::Idle;
                            }
                        }
                    } else {
                        col.intent = ColonistIntent::Idle;
                    }
                }
                ColonistIntent::PlantTree => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col
                        .profession_level(ProfessionKind::Farmer)
                        .max(col.profession_level(ProfessionKind::Lumberjack));
                    let tool_mult = match col.equipped_tool {
                        ToolKind::Shovel | ToolKind::Hoe => 1.35,
                        _ => 1.0,
                    };
                    let mult = (1.0 + prof_level as f32 * 0.08)
                        * tool_mult
                        * stat_craft
                        * morale_mult
                        * focus_farm_mult;
                    col.anim_time += dt * 8.0 * mult;
                    col.work_progress += dt * mult;
                    col.energy = (col.energy - dt * 0.02 * stat_drain).max(0.0);

                    if col.work_progress >= 0.95 {
                        col.work_progress = 0.0;
                        if let Some(spidx) = col.target_sapling_tile.take() {
                            if let Some(sp) = sapling_ref.get_mut(spidx) {
                                sp.reserved_by = None;
                                if sp.active && !sp.planted {
                                    let consumed = if col.carrying_item == Some(FloorItemKind::TreeSapling)
                                        && col.carry_amount >= 1
                                    {
                                        col.carry_amount -= 1;
                                        if col.carry_amount <= 0 {
                                            col.carrying_item = None;
                                            col.carry_amount = 0;
                                            col.rebuild_sprite_cache();
                                        }
                                        true
                                    } else if avail_tree_saplings > 0 {
                                        avail_tree_saplings -= 1;
                                        consume_tree_saplings_count += 1;
                                        true
                                    } else {
                                        false
                                    };
                                    if consumed {
                                        sp.planted = true;
                                        sp.stage = 0;
                                        sp.growth = 0.02;
                                        build_fx.push((col.target_x, col.target_y));
                                        let xp_prof = if col.has_profession(ProfessionKind::Lumberjack) {
                                            ProfessionKind::Lumberjack
                                        } else {
                                            ProfessionKind::Farmer
                                        };
                                        if col.add_profession_xp(xp_prof, 22) {
                                            levelup_fx.push((col.x, col.y));
                                        }
                                        focus_xp_gain += 2.5;
                                        changed_storage = true;
                                    }
                                }
                            }
                        }
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                    }
                }
                ColonistIntent::TendFarm => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    col.anim = ColonistAnim::Work;

                    let prof_level = col.profession_level(ProfessionKind::Farmer);
                    let prof_mult = 1.0 + (prof_level as f32 * 0.09);
                    let tool_mult = match col.equipped_tool {
                        ToolKind::Hoe => 1.5,
                        ToolKind::Shovel => 1.25,
                        _ => 1.0,
                    };
                    let total_mult =
                        prof_mult * tool_mult * stat_craft * morale_mult * focus_farm_mult;
                    col.anim_time += dt * 8.0 * total_mult;
                    col.work_progress += dt * total_mult;
                    col.energy = (col.energy - dt * 0.022 * stat_drain).max(0.0);

                    if col.work_progress >= 1.4 {
                        col.work_progress = 0.0;
                        if let Some(fidx) = col.target_farm_tile.take() {
                            if let Some(fc) = farms_ref.get_mut(fidx) {
                                fc.reserved_by = None;
                                if fc.stage == CropStage::Untilled {
                                    let has_seed = match fc.crop {
                                        CropKind::Potato => avail_potato_seeds > 0,
                                        CropKind::Carrot => avail_carrot_seeds > 0,
                                    };
                                    if has_seed {
                                        match fc.crop {
                                            CropKind::Potato => avail_potato_seeds -= 1,
                                            CropKind::Carrot => avail_carrot_seeds -= 1,
                                        }
                                        seed_consume_crops.push(fc.crop);
                                        fc.stage = CropStage::Planted;
                                        fc.growth = 0.04;
                                        if col.add_profession_xp(ProfessionKind::Farmer, 18) {
                                            levelup_fx.push((col.x, col.y));
                                        }
                                        focus_xp_gain += 2.0;
                                        changed_storage = true;
                                    }
                                } else if fc.stage == CropStage::Mature {
                                    let harvest_item = fc.crop.to_floor_item();
                                    let seed_drop = fc.crop.to_seed_item();
                                    fc.stage = CropStage::Untilled;
                                    fc.growth = 0.0;
                                    col.carrying_item = Some(harvest_item);
                                    col.carry_amount = col.stats.carry_capacity();
                                    col.rebuild_sprite_cache();
                                    drop_events.push((
                                        seed_drop,
                                        col.x + 8.0,
                                        col.y + 6.0,
                                        2 + focus_seed_bonus,
                                        false,
                                    ));
                                    if col.add_profession_xp(ProfessionKind::Farmer, 28) {
                                        levelup_fx.push((col.x, col.y));
                                    }
                                    focus_xp_gain += 3.0;
                                    changed_storage = true;
                                }
                            }
                        }
                        col.intent = ColonistIntent::Idle;
                        col.anim = ColonistAnim::Idle;
                    }
                }
                ColonistIntent::RelayOrder => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.facing = vector_to_facing(dx_final, dy_final);
                    if let Some(tid) = col.target_colonist_id.take() {
                        delivered_order_targets.push(tid);
                        relay_fx.push((col.target_x, col.target_y));
                        focus_xp_gain += 2.0;
                    }
                    col.intent = ColonistIntent::Idle;
                    col.anim = ColonistAnim::Idle;
                }
                _ => {
                    col.vx = 0.0;
                    col.vy = 0.0;
                    col.anim = if in_sea {
                        ColonistAnim::Swim
                    } else {
                        ColonistAnim::Idle
                    };
                    col.anim_time += dt * 3.0;
                    col.intent = ColonistIntent::Idle;
                }
            }
        }

        // Expulsión inmediata usando la función unificada para colonos cercanos a muros recién terminados
        if !build_fx.is_empty() {
            for col in &mut self.colonists {
                if let Some((ex, ey)) = eject_point_outside_walls(
                    col.x,
                    col.y,
                    col.home_x,
                    col.home_y,
                    self.grid_w,
                    self.grid_h,
                    max_w_px,
                    max_h_px,
                    &self.walls,
                    &self.tiles,
                ) {
                    col.x = ex;
                    col.y = ey;
                    col.wp_refresh_timer = 0.0;
                }
            }
        }

        // Confirmar órdenes entregadas personalmente por el Líder
        for tid in delivered_order_targets {
            if let Some(target_col) = self.colonists.iter_mut().find(|c| c.id == tid) {
                target_col.order_confirmed = true;
                target_col.order_wait_timer = 0.0;
                self.focus_tree.orders_relayed = self.focus_tree.orders_relayed.saturating_add(1);
            }
        }

        // Descontar del almacén materiales, semillas y brotes consumidos durante la simulación
        let used_wood = (self.wood - available_wood).max(0);
        if used_wood > 0 {
            self.consume_stored_wood(used_wood);
        }
        let used_stone = (self.stone - available_stone).max(0);
        if used_stone > 0 {
            self.consume_stored_stone(used_stone);
        }
        let used_planks = (self.planks - available_planks).max(0);
        if used_planks > 0 {
            self.consume_stored_planks(used_planks);
        }
        let used_bricks = (self.stone_bricks - available_bricks).max(0);
        if used_bricks > 0 {
            self.consume_stored_bricks(used_bricks);
        }
        let used_doors = (self.crafted_doors - available_doors).max(0);
        if used_doors > 0 {
            self.consume_stored_doors(used_doors);
        }
        let used_furnaces = (self.crafted_furnaces - available_furnaces).max(0);
        if used_furnaces > 0 {
            self.consume_stored_furnaces(used_furnaces);
        }
        let used_statues = (self.crafted_statues - available_statues).max(0);
        if used_statues > 0 {
            self.consume_stored_statues(used_statues);
        }
        for crop in seed_consume_crops {
            self.consume_crop_seed(crop);
        }
        for _ in 0..consume_tree_saplings_count {
            self.consume_tree_sapling();
        }

        // Liberar reservas de ítems abandonados
        if !release_item_ids.is_empty() {
            for it in &mut self.floor_items {
                if release_item_ids.contains(&it.id) {
                    it.reserved_by = None;
                }
            }
        }

        if !remove_item_ids.is_empty() {
            self.floor_items
                .retain(|it| !remove_item_ids.contains(&it.id));
        }
        for (kind, ix, iy, amt, stored) in drop_events {
            self.spawn_floor_item(kind, ix, iy, amt, stored);
        }

        for (bx, by) in build_fx {
            for i in 0..8 {
                let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
                self.spawn_particle(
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

        for (cx, cy) in craft_fx {
            for i in 0..7 {
                let ang = (i as f32 / 7.0) * std::f32::consts::TAU;
                self.spawn_particle(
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

        for (zx, zy) in sleep_zzz_fx {
            self.spawn_particle(zx, zy, 4.0, -18.0, rgba(164, 210, 242, 230), 2, 0.95);
        }

        for (lx, ly) in levelup_fx {
            for i in 0..10 {
                let ang = (i as f32 / 10.0) * std::f32::consts::TAU;
                self.spawn_particle(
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
        for (pid, kind, px, py, full_clear) in harvest_prop_ids {
            let col_p = match kind {
                0 | 11 | 12 | 13 => rgba(152, 108, 68, 255),
                1 => rgba(164, 174, 178, 255),
                10 => rgba(108, 152, 74, 255),
                _ => rgba(224, 74, 78, 255),
            };
            for i in 0..7 {
                let ang = i as f32 * 0.9;
                self.spawn_particle(
                    px,
                    py - 12.0,
                    ang.cos() * 28.0,
                    ang.sin() * 20.0 - 18.0,
                    col_p,
                    2,
                    0.55,
                );
            }
            if let Some(prop) = self.props.iter_mut().find(|p| p.id == pid) {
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
        for (rx, ry) in relay_fx {
            for i in 0..8 {
                let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
                self.spawn_particle(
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

        self.grant_focus_xp(focus_xp_gain);

        if props_depleted {
            self.props.retain(|p| p.amount > 0);
            changed_storage = true;
        }
        if changed_storage {
            self.recount_storage_totals();
        }
    }
}
