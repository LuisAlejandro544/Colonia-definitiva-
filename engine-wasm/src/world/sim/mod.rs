// world/sim/mod.rs — Orquestador del bucle físico y simulación autónoma de la colonia (60 Hz):
// coordina ciclo solar, flora, aura de moral, rutas en caché, ciclo de vida de colonos y eventos posteriores.

mod colonist_lifecycle;
mod environment;
mod tasks_build;
mod tasks_gather;

use crate::pixel_art::ColonistAnim;

use super::types::{
    CarpenterBench, CropKind, FarmCell, FloorCell, FloorItem, FloorItemKind, Particle,
    SaplingCell, StructureCell, TileCell, WallCell, TILE_SIZE,
};
use super::World;

use colonist_lifecycle::{compute_colonist_env, handle_pre_execution};
use environment::{
    advance_time_and_flora, apply_post_step_events, emit_camp_sparks, step_particles,
    update_morale_aura, update_relay_targets_and_waypoints,
};
use tasks_build::{
    execute_build_bench, execute_build_floor, execute_build_structure, execute_build_wall,
    execute_craft_bench, execute_relay_order, execute_supply_bench, execute_supply_build,
};
use tasks_gather::{
    execute_cut_shrub, execute_drink_water, execute_equip_tool, execute_gather_resource,
    execute_pickup_item, execute_plant_tree, execute_tend_farm,
};

/// Convierte un vector de desplazamiento `(vx, vy)` en dirección cardinal sprite (`0=S, 1=E, 2=N, 3=O`).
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

/// Parámetros globales e invariantes calculados al inicio de cada paso de simulación.
pub(super) struct SimStepEnv {
    pub dt: f32,
    pub tick_now: u64,
    pub gw: usize,
    pub gh: usize,
    pub max_w_px: f32,
    pub max_h_px: f32,
    pub leader_id: Option<u32>,
    pub leader_pos: Option<(f32, f32)>,
    pub comfort_recovery_mult: f32,
    pub focus_work_mult: f32,
    pub focus_relay_mult: f32,
    pub focus_move_mult: f32,
    pub focus_craft_build_mult: f32,
    pub focus_farm_mult: f32,
    pub focus_seed_bonus: i32,
}

/// Multiplicadores locales del colono calculados según el terreno y sus estadísticas.
pub(super) struct ColonistTickMults {
    pub in_sea: bool,
    pub on_mud: bool,
    pub floor_speed_mult: f32,
    pub stat_move: f32,
    pub stat_phys: f32,
    pub stat_craft: f32,
    pub stat_drain: f32,
    pub stat_sleep: f32,
    pub morale_mult: f32,
}

/// Contadores temporales de inventario disponibles para evitar consumos duplicados durante el frame.
#[derive(Clone, Copy)]
pub(super) struct SimStockCounters {
    pub wood: i32,
    pub stone: i32,
    pub planks: i32,
    pub bricks: i32,
    pub doors: i32,
    pub furnaces: i32,
    pub statues: i32,
    pub potato_seeds: i32,
    pub carrot_seeds: i32,
    pub tree_saplings: i32,
}

/// Cola de eventos acumulados durante la iteración de colonos para aplicarse tras liberar préstamos mutables.
pub(super) struct SimEventQueue {
    pub drop_events: Vec<(FloorItemKind, f32, f32, i32, bool)>,
    pub remove_item_ids: Vec<u32>,
    pub reduce_item_amounts: Vec<(u32, i32)>,
    pub release_item_ids: Vec<u32>,
    pub harvest_prop_ids: Vec<(u32, u8, f32, f32, bool)>,
    pub levelup_fx: Vec<(f32, f32)>,
    pub sleep_zzz_fx: Vec<(f32, f32)>,
    pub river_drink_fx: Vec<(f32, f32)>,
    pub build_fx: Vec<(f32, f32)>,
    pub craft_fx: Vec<(f32, f32)>,
    pub relay_fx: Vec<(f32, f32)>,
    pub delivered_order_targets: Vec<u32>,
    pub seed_consume_crops: Vec<CropKind>,
    pub consume_tree_saplings_count: i32,
    pub focus_xp_gain: f32,
    pub changed_storage: bool,
}

/// Contexto con préstamos disjuntos del mundo para procesar cada colono sin conflictos del borrow checker.
pub(super) struct SimContext<'a> {
    pub walls: &'a mut [WallCell],
    pub floors: &'a mut [FloorCell],
    pub benches: &'a mut [CarpenterBench],
    pub farms: &'a mut [FarmCell],
    pub structures: &'a mut [StructureCell],
    pub saplings: &'a mut [SaplingCell],
    pub tiles: &'a [TileCell],
    pub floor_items: &'a [FloorItem],
    pub active_props: &'a [(u32, bool, i32, u8)],
    pub stock: SimStockCounters,
    pub events: SimEventQueue,
}

impl<'a> SimContext<'a> {
    pub(super) fn is_prop_ready(&self, pid: u32, require_designated: bool) -> bool {
        self.active_props
            .iter()
            .find(|&&(id, _, _, _)| id == pid)
            .is_some_and(|&(_, des, amt, _)| amt > 0 && (!require_designated || des))
    }

    pub(super) fn prop_subtype_of(&self, pid: u32) -> u8 {
        self.active_props
            .iter()
            .find(|&&(id, _, _, _)| id == pid)
            .map_or(0, |&(_, _, _, sub)| sub)
    }

    pub(super) fn prop_amount_of(&self, pid: u32) -> i32 {
        self.active_props
            .iter()
            .find(|&&(id, _, _, _)| id == pid)
            .map_or(0, |&(_, _, amt, _)| amt)
    }
}

impl World {
    /// Emite una partícula ambiental en el buffer circular fijo de partículas.
    #[allow(clippy::too_many_arguments)]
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

    /// Avanza un paso completo de simulación física, flora, moral, colonos y eventos de inventario.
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

        let sun_mult = if self.time_of_day > 0.15 && self.time_of_day < 0.80 {
            1.15
        } else {
            0.65
        };

        let farm_stage_changed = advance_time_and_flora(self, dt, sun_mult, focus_farm_mult);
        emit_camp_sparks(self);
        let positions_charisma = update_morale_aura(self, leader_id, focus_morale_extra);
        step_particles(&mut self.particles, dt);
        update_relay_targets_and_waypoints(self, dt, leader_id, &positions_charisma);

        let max_w_px = (self.grid_w as f32 - 1.5) * TILE_SIZE as f32;
        let max_h_px = (self.grid_h as f32 - 1.5) * TILE_SIZE as f32;
        let col_count = self.colonists.len();

        let active_designated_props: Vec<(u32, bool, i32, u8)> = self
            .props
            .iter()
            .map(|p| (p.id, p.designated, p.amount, p.subtype))
            .collect();

        // Vasos, barriles y hornos encendidos mejoran la recuperación de descanso
        let comfort_recovery_mult = 1.0
            + ((self.cups + self.barrels * 2 + self.built_furnaces_count * 2).min(8) as f32) * 0.05;

        let initial_stock = SimStockCounters {
            wood: self.wood,
            stone: self.stone,
            planks: self.planks,
            bricks: self.stone_bricks,
            doors: self.crafted_doors,
            furnaces: self.crafted_furnaces,
            statues: self.crafted_statues,
            potato_seeds: self.potato_seeds,
            carrot_seeds: self.carrot_seeds,
            tree_saplings: self.tree_saplings,
        };

        let leader_pos = leader_id.and_then(|lid| {
            positions_charisma
                .iter()
                .find(|&&(id, _, _, _, _)| id == lid)
                .map(|&(_, lx, ly, _, _)| (lx, ly))
        });

        let env = SimStepEnv {
            dt,
            tick_now: self.tick_count,
            gw: self.grid_w,
            gh: self.grid_h,
            max_w_px,
            max_h_px,
            leader_id,
            leader_pos,
            comfort_recovery_mult,
            focus_work_mult,
            focus_relay_mult,
            focus_move_mult,
            focus_craft_build_mult,
            focus_farm_mult,
            focus_seed_bonus,
        };

        let (final_stock, final_events) = {
            let mut ctx = SimContext {
                walls: &mut self.walls,
                floors: &mut self.floors,
                benches: &mut self.benches,
                farms: &mut self.farm_plots,
                structures: &mut self.structures,
                saplings: &mut self.sapling_plots,
                tiles: &self.tiles,
                floor_items: &self.floor_items,
                active_props: &active_designated_props,
                stock: initial_stock,
                events: SimEventQueue {
                    drop_events: Vec::new(),
                    remove_item_ids: Vec::new(),
                    reduce_item_amounts: Vec::new(),
                    release_item_ids: Vec::new(),
                    harvest_prop_ids: Vec::new(),
                    levelup_fx: Vec::new(),
                    sleep_zzz_fx: Vec::new(),
                    river_drink_fx: Vec::new(),
                    build_fx: Vec::new(),
                    craft_fx: Vec::new(),
                    relay_fx: Vec::new(),
                    delivered_order_targets: Vec::new(),
                    seed_consume_crops: Vec::new(),
                    consume_tree_saplings_count: 0,
                    focus_xp_gain: dt * 0.28,
                    changed_storage: farm_stage_changed,
                },
            };

            for ci in 0..col_count {
                let wp = self.waypoints_scratch[ci];
                let col = &mut self.colonists[ci];
                let mults = compute_colonist_env(col, &ctx, &env);

                if handle_pre_execution(col, wp, &mut ctx, &env, &mults) {
                    continue;
                }

                let dx_final = col.target_x - col.x;
                let dy_final = col.target_y - col.y;
                col.stuck_timer = 0.0;

                // 3. Ejecución al llegar al objetivo
                match col.intent {
                    super::types::ColonistIntent::EquipTool => {
                        execute_equip_tool(col, &mut ctx);
                    }
                    super::types::ColonistIntent::PickupItem => {
                        execute_pickup_item(col, &mut ctx);
                    }
                    super::types::ColonistIntent::GatherWood
                    | super::types::ColonistIntent::GatherStone
                    | super::types::ColonistIntent::GatherFood => {
                        execute_gather_resource(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::CutShrub => {
                        execute_cut_shrub(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::BuildWall => {
                        execute_build_wall(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::BuildFloor => {
                        execute_build_floor(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::BuildBench => {
                        execute_build_bench(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::CraftCarpenter => {
                        execute_craft_bench(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::BuildStructure => {
                        execute_build_structure(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::PlantTree => {
                        execute_plant_tree(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::TendFarm => {
                        execute_tend_farm(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::RelayOrder => {
                        execute_relay_order(col, dx_final, dy_final, &mut ctx);
                    }
                    super::types::ColonistIntent::DrinkWater => {
                        execute_drink_water(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::SupplyBuild => {
                        execute_supply_build(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    super::types::ColonistIntent::SupplyBench => {
                        execute_supply_bench(col, dx_final, dy_final, &mut ctx, &env, &mults);
                    }
                    _ => {
                        col.vx = 0.0;
                        col.vy = 0.0;
                        col.anim = if mults.in_sea {
                            ColonistAnim::Swim
                        } else {
                            ColonistAnim::Idle
                        };
                        col.anim_time += dt * 3.0;
                        col.intent = super::types::ColonistIntent::Idle;
                    }
                }
            }

            (ctx.stock, ctx.events)
        };

        apply_post_step_events(self, initial_stock, final_stock, final_events, max_w_px, max_h_px);
    }
}
