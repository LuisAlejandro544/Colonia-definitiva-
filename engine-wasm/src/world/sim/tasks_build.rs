// world/sim/tasks_build.rs — Ejecución de construcción, carpintería, cantería y órdenes del Líder:
// paredes, puertas, suelos de tablones, mesas de trabajo, fabricación de recetas, hornos, estatuas y relevo de órdenes.

use crate::pixel_art::{ColonistAnim, ToolKind};

use super::super::types::{
    BenchKind, BenchState, Colonist, ColonistIntent, FloorItemKind, FloorState, ProfessionKind,
    StructureState, WallState, PLANK_FLOOR_COST, TILE_SIZE, WOOD_DOOR_PLANK_COST, WOOD_WALL_COST,
};
use super::{vector_to_facing, ColonistTickMults, SimContext, SimStepEnv};

/// Construye paredes o puertas de madera únicamente con materiales ya entregados en la obra.
pub(super) fn execute_build_wall(
    col: &mut Colonist,
    dx_final: f32,
    dy_final: f32,
    ctx: &mut SimContext<'_>,
    env: &SimStepEnv,
    mults: &ColonistTickMults,
) {
    let dt = env.dt;
    col.vx = 0.0;
    col.vy = 0.0;
    col.facing = vector_to_facing(dx_final, dy_final);
    col.anim = ColonistAnim::Work;

    let prof_level = col.profession_level(ProfessionKind::Builder);
    let mult = (1.0 + prof_level as f32 * 0.10)
        * mults.stat_phys
        * mults.morale_mult
        * env.focus_craft_build_mult;
    col.anim_time += dt * 8.0 * mult;
    col.energy = (col.energy - dt * 0.026 * mults.stat_drain).max(0.0);

    if let Some(widx) = col.target_wall_tile {
        if let Some(wc) = ctx.walls.get_mut(widx) {
            if !wc.is_material_ready() {
                wc.reserved_by = None;
                col.target_wall_tile = None;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
                return;
            }
            wc.progress += dt * mult;
            if wc.progress >= 1.35 {
                let (new_state, consumed) = match wc.state {
                    WallState::WoodBlueprint if wc.delivered_materials >= WOOD_WALL_COST => {
                        wc.delivered_materials -= WOOD_WALL_COST;
                        (WallState::WoodWall, true)
                    }
                    WallState::DoorBlueprint if wc.delivered_door => {
                        wc.delivered_door = false;
                        (WallState::WoodDoor, true)
                    }
                    WallState::DoorBlueprint if wc.delivered_materials >= WOOD_DOOR_PLANK_COST => {
                        wc.delivered_materials -= WOOD_DOOR_PLANK_COST;
                        (WallState::WoodDoor, true)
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
                    ctx.events.build_fx.push((col.target_x, col.target_y));
                    if col.add_profession_xp(ProfessionKind::Builder, 30) {
                        ctx.events.levelup_fx.push((col.x, col.y));
                    }
                    ctx.events.focus_xp_gain += 3.0;
                    ctx.events.changed_storage = true;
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

/// Construye suelos de tablones de madera consumiendo los tablones depositados en la parcela.
pub(super) fn execute_build_floor(
    col: &mut Colonist,
    dx_final: f32,
    dy_final: f32,
    ctx: &mut SimContext<'_>,
    env: &SimStepEnv,
    mults: &ColonistTickMults,
) {
    let dt = env.dt;
    col.vx = 0.0;
    col.vy = 0.0;
    col.facing = vector_to_facing(dx_final, dy_final);
    col.anim = ColonistAnim::Work;

    let prof_level = col.profession_level(ProfessionKind::Builder);
    let mult = (1.0 + prof_level as f32 * 0.10)
        * mults.stat_phys
        * mults.morale_mult
        * env.focus_craft_build_mult;
    col.anim_time += dt * 8.0 * mult;
    col.energy = (col.energy - dt * 0.022 * mults.stat_drain).max(0.0);

    if let Some(flidx) = col.target_floor_tile {
        if let Some(fc) = ctx.floors.get_mut(flidx) {
            if !fc.is_material_ready() {
                fc.reserved_by = None;
                col.target_floor_tile = None;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
                return;
            }
            fc.progress += dt * mult;
            if fc.progress >= 1.05 {
                let consumed = fc.state == FloorState::WoodPlankBlueprint
                    && fc.delivered_materials >= PLANK_FLOOR_COST;
                if consumed {
                    fc.delivered_materials -= PLANK_FLOOR_COST;
                    fc.state = FloorState::WoodPlank;
                    fc.progress = 1.0;
                    fc.max_durability = fc.max_durability.max(180);
                    fc.durability = fc.max_durability;
                    fc.reserved_by = None;
                    ctx.events.build_fx.push((col.target_x, col.target_y));
                    if col.add_profession_xp(ProfessionKind::Builder, 22) {
                        ctx.events.levelup_fx.push((col.x, col.y));
                    }
                    ctx.events.focus_xp_gain += 2.2;
                    ctx.events.changed_storage = true;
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

/// Construye mesas del Carpintero o de Cantero usando los materiales ya llevados al plano.
pub(super) fn execute_build_bench(
    col: &mut Colonist,
    dx_final: f32,
    dy_final: f32,
    ctx: &mut SimContext<'_>,
    env: &SimStepEnv,
    mults: &ColonistTickMults,
) {
    let dt = env.dt;
    col.vx = 0.0;
    col.vy = 0.0;
    col.facing = vector_to_facing(dx_final, dy_final);
    col.anim = ColonistAnim::Work;

    let prof_level = col
        .profession_level(ProfessionKind::Builder)
        .max(col.profession_level(ProfessionKind::Mason));
    let mult = (1.0 + prof_level as f32 * 0.10)
        * mults.stat_phys
        * mults.morale_mult
        * env.focus_craft_build_mult;
    col.anim_time += dt * 8.0 * mult;
    col.energy = (col.energy - dt * 0.026 * mults.stat_drain).max(0.0);

    if let Some(bid) = col.target_bench_id {
        if let Some(bench) = ctx.benches.iter_mut().find(|b| b.id == bid) {
            if !bench.is_build_material_ready() {
                bench.reserved_by = None;
                col.target_bench_id = None;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
                return;
            }
            bench.build_progress += dt * mult;
            if bench.build_progress >= 1.5 {
                let req = bench.build_required();
                let consumed = bench.state == BenchState::Blueprint && bench.build_delivered >= req;
                if consumed {
                    bench.build_delivered -= req;
                    bench.state = BenchState::Built;
                    bench.build_progress = 1.0;
                    bench.max_durability = bench.max_durability.max(
                        if bench.kind == BenchKind::Mason { 320 } else { 240 },
                    );
                    bench.durability = bench.max_durability;
                    bench.reserved_by = None;
                    ctx.events.build_fx.push((bench.x, bench.y));
                    let xp_prof = if bench.kind == BenchKind::Mason
                        && col.has_profession(ProfessionKind::Mason)
                    {
                        ProfessionKind::Mason
                    } else {
                        ProfessionKind::Builder
                    };
                    if col.add_profession_xp(xp_prof, 38) {
                        ctx.events.levelup_fx.push((col.x, col.y));
                    }
                    ctx.events.focus_xp_gain += 3.5;
                    ctx.events.changed_storage = true;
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

/// Fabrica objetos en mesas de Carpintero o Cantero consumiendo los insumos depositados en la mesa.
pub(super) fn execute_craft_bench(
    col: &mut Colonist,
    dx_final: f32,
    dy_final: f32,
    ctx: &mut SimContext<'_>,
    env: &SimStepEnv,
    mults: &ColonistTickMults,
) {
    let dt = env.dt;
    col.vx = 0.0;
    col.vy = 0.0;
    col.facing = vector_to_facing(dx_final, dy_final);
    col.anim = ColonistAnim::Work;

    let is_mason_bench = col
        .target_bench_id
        .and_then(|bid| ctx.benches.iter().find(|b| b.id == bid))
        .is_some_and(|b| b.kind == BenchKind::Mason);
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
    let mult = prof_mult * tool_mult * mults.stat_craft * mults.morale_mult * env.focus_craft_build_mult;
    col.anim_time += dt * 8.5 * mult;
    col.energy = (col.energy - dt * 0.022 * mults.stat_drain).max(0.0);

    if let Some(bid) = col.target_bench_id {
        if let Some(bench) = ctx.benches.iter_mut().find(|b| b.id == bid) {
            let recipe = bench.active_recipe;
            let cost = recipe.ingredient_cost();
            if bench.craft_input_stock < cost
                || bench
                    .craft_input_kind
                    .is_some_and(|k| !recipe.matches_ingredient(k))
            {
                bench.craft_progress = 0.0;
                bench.reserved_by = None;
                col.work_progress = 0.0;
                col.target_bench_id = None;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
                return;
            }
            bench.craft_progress += dt * mult;
            col.work_progress = bench.craft_progress;
            if bench.craft_progress >= recipe.work_time() {
                bench.craft_input_stock -= cost;
                if bench.craft_input_stock <= 0 {
                    bench.craft_input_stock = 0;
                    bench.craft_input_kind = None;
                }
                bench.craft_progress = 0.0;
                col.work_progress = 0.0;
                bench.reserved_by = None;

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
                    ctx.events.drop_events.push((
                        out_kind,
                        bench.x + 12.0,
                        bench.y + 8.0,
                        out_qty,
                        false,
                    ));
                }
                ctx.events.craft_fx.push((bench.x, bench.y));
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
                    ctx.events.levelup_fx.push((col.x, col.y));
                }
                ctx.events.focus_xp_gain += 3.0;
                ctx.events.changed_storage = true;
                col.target_bench_id = None;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
            }
        }
    } else {
        col.intent = ColonistIntent::Idle;
    }
}

/// Instala hornos de piedra o estatuas talladas usando la pieza entregada en la obra.
pub(super) fn execute_build_structure(
    col: &mut Colonist,
    dx_final: f32,
    dy_final: f32,
    ctx: &mut SimContext<'_>,
    env: &SimStepEnv,
    mults: &ColonistTickMults,
) {
    let dt = env.dt;
    col.vx = 0.0;
    col.vy = 0.0;
    col.facing = vector_to_facing(dx_final, dy_final);
    col.anim = ColonistAnim::Work;

    let prof_level = col
        .profession_level(ProfessionKind::Mason)
        .max(col.profession_level(ProfessionKind::Builder));
    let tool_mult = if col.equipped_tool == ToolKind::Chisel {
        1.35
    } else {
        1.0
    };
    let mult = (1.0 + prof_level as f32 * 0.10)
        * tool_mult
        * mults.stat_phys
        * mults.morale_mult
        * env.focus_craft_build_mult;
    col.anim_time += dt * 8.0 * mult;
    col.energy = (col.energy - dt * 0.025 * mults.stat_drain).max(0.0);

    if let Some(sidx) = col.target_structure_tile {
        if let Some(sc) = ctx.structures.get_mut(sidx) {
            if !sc.is_material_ready() {
                sc.reserved_by = None;
                col.target_structure_tile = None;
                col.intent = ColonistIntent::Idle;
                col.anim = ColonistAnim::Idle;
                return;
            }
            sc.progress += dt * mult;
            if sc.progress >= 1.35 {
                let (new_state, consumed) = match sc.state {
                    StructureState::FurnaceBlueprint if sc.delivered_materials >= 1 => {
                        sc.delivered_materials -= 1;
                        (StructureState::Furnace, true)
                    }
                    StructureState::StatueBlueprint if sc.delivered_materials >= 1 => {
                        sc.delivered_materials -= 1;
                        (StructureState::Statue, true)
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
                    ctx.events.build_fx.push((col.target_x, col.target_y));
                    let xp_prof = if col.has_profession(ProfessionKind::Mason) {
                        ProfessionKind::Mason
                    } else {
                        ProfessionKind::Builder
                    };
                    if col.add_profession_xp(xp_prof, 35) {
                        ctx.events.levelup_fx.push((col.x, col.y));
                    }
                    ctx.events.focus_xp_gain += 3.5;
                    ctx.events.changed_storage = true;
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

/// Acarrea físicamente un material del suelo/almacén hasta un plano de construcción (Fase A -> Fase B).
pub(super) fn execute_supply_build(
    col: &mut Colonist,
    _dx_final: f32,
    _dy_final: f32,
    ctx: &mut SimContext<'_>,
    env: &SimStepEnv,
    _mults: &ColonistTickMults,
) {
    // Fase A: recoger del suelo el material requerido y caminar hacia la obra
    if col.carrying_item.is_none() {
        let Some(iid) = col.target_item_id else {
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        };
        let Some(item) = ctx.floor_items.iter().find(|it| it.id == iid && it.amount > 0) else {
            col.target_item_id = None;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        };

        let (site_pos, needed_rem) = if let Some(widx) = col.target_wall_tile
            && let Some(wc) = ctx.walls.get(widx)
        {
            let gx = widx % env.gw;
            let gy = widx / env.gw;
            let sx = (gx as f32 + 0.5) * TILE_SIZE as f32;
            let sy = (gy as f32 + 0.5) * TILE_SIZE as f32;
            let rem = match wc.state {
                WallState::WoodBlueprint if item.kind.is_wood() => {
                    (WOOD_WALL_COST - wc.delivered_materials).max(0)
                }
                WallState::DoorBlueprint if item.kind == FloorItemKind::WoodenDoor => {
                    if wc.delivered_door { 0 } else { 1 }
                }
                WallState::DoorBlueprint if item.kind == FloorItemKind::Plank => {
                    if wc.delivered_door {
                        0
                    } else {
                        (WOOD_DOOR_PLANK_COST - wc.delivered_materials).max(0)
                    }
                }
                _ => 0,
            };
            (Some((sx, sy)), rem)
        } else if let Some(flidx) = col.target_floor_tile
            && let Some(fc) = ctx.floors.get(flidx)
        {
            let gx = flidx % env.gw;
            let gy = flidx / env.gw;
            let sx = (gx as f32 + 0.5) * TILE_SIZE as f32;
            let sy = (gy as f32 + 0.5) * TILE_SIZE as f32;
            let rem = if fc.state == FloorState::WoodPlankBlueprint
                && item.kind == FloorItemKind::Plank
            {
                (PLANK_FLOOR_COST - fc.delivered_materials).max(0)
            } else {
                0
            };
            (Some((sx, sy)), rem)
        } else if let Some(bid) = col.target_bench_id
            && let Some(b) = ctx.benches.iter().find(|b| b.id == bid)
        {
            let rem = if b.state == BenchState::Blueprint
                && match b.kind {
                    BenchKind::Carpenter => item.kind.is_wood(),
                    BenchKind::Mason => item.kind == FloorItemKind::Stone,
                } {
                (b.build_required() - b.build_delivered).max(0)
            } else {
                0
            };
            (Some((b.x, b.y)), rem)
        } else if let Some(sidx) = col.target_structure_tile
            && let Some(sc) = ctx.structures.get(sidx)
        {
            let gx = sidx % env.gw;
            let gy = sidx / env.gw;
            let sx = (gx as f32 + 0.5) * TILE_SIZE as f32;
            let sy = (gy as f32 + 0.5) * TILE_SIZE as f32;
            let rem = match sc.state {
                StructureState::FurnaceBlueprint if item.kind == FloorItemKind::FurnaceItem => {
                    (1 - sc.delivered_materials).max(0)
                }
                StructureState::StatueBlueprint if item.kind == FloorItemKind::StatueItem => {
                    (1 - sc.delivered_materials).max(0)
                }
                _ => 0,
            };
            (Some((sx, sy)), rem)
        } else {
            (None, 0)
        };

        let Some((sx, sy)) = site_pos else {
            col.target_item_id = None;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        };
        if needed_rem <= 0 {
            ctx.events.release_item_ids.push(iid);
            col.target_item_id = None;
            col.target_wall_tile = None;
            col.target_floor_tile = None;
            col.target_bench_id = None;
            col.target_structure_tile = None;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        }

        let take = item
            .amount
            .min(col.stats.carry_capacity().max(1))
            .min(needed_rem)
            .max(1);
        ctx.events.reduce_item_amounts.push((iid, take));
        ctx.events.changed_storage = true;
        col.carrying_item = Some(item.kind);
        col.carry_amount = take;
        col.target_item_id = None;
        col.target_x = sx;
        col.target_y = sy;
        col.wp_refresh_timer = 0.0;
        col.stuck_timer = 0.0;
        col.last_dist_to_target = ((sx - col.x).powi(2) + (sy - col.y).powi(2)).sqrt();
        col.anim = ColonistAnim::Carry;
        col.rebuild_sprite_cache();
        return;
    }

    // Fase B: entregar material cargado al plano destino
    let Some(kind) = col.carrying_item.take() else {
        col.intent = ColonistIntent::Idle;
        return;
    };
    let carry = col.carry_amount.max(1);
    col.carry_amount = 0;

    let mut used = 0;
    if let Some(widx) = col.target_wall_tile.take()
        && let Some(wc) = ctx.walls.get_mut(widx)
    {
        match wc.state {
            WallState::WoodBlueprint if kind.is_wood() => {
                let need = (WOOD_WALL_COST - wc.delivered_materials).max(0);
                used = carry.min(need);
                wc.delivered_materials += used;
            }
            WallState::DoorBlueprint if kind == FloorItemKind::WoodenDoor && !wc.delivered_door => {
                used = 1;
                wc.delivered_door = true;
            }
            WallState::DoorBlueprint if kind == FloorItemKind::Plank && !wc.delivered_door => {
                let need = (WOOD_DOOR_PLANK_COST - wc.delivered_materials).max(0);
                used = carry.min(need);
                wc.delivered_materials += used;
            }
            _ => {}
        }
        wc.reserved_by = None;
    } else if let Some(flidx) = col.target_floor_tile.take()
        && let Some(fc) = ctx.floors.get_mut(flidx)
    {
        if fc.state == FloorState::WoodPlankBlueprint && kind == FloorItemKind::Plank {
            let need = (PLANK_FLOOR_COST - fc.delivered_materials).max(0);
            used = carry.min(need);
            fc.delivered_materials += used;
        }
        fc.reserved_by = None;
    } else if let Some(bid) = col.target_bench_id.take()
        && let Some(b) = ctx.benches.iter_mut().find(|b| b.id == bid)
    {
        if b.state == BenchState::Blueprint
            && match b.kind {
                BenchKind::Carpenter => kind.is_wood(),
                BenchKind::Mason => kind == FloorItemKind::Stone,
            }
        {
            let need = (b.build_required() - b.build_delivered).max(0);
            used = carry.min(need);
            b.build_delivered += used;
        }
        b.reserved_by = None;
    } else if let Some(sidx) = col.target_structure_tile.take()
        && let Some(sc) = ctx.structures.get_mut(sidx)
    {
        let valid = match sc.state {
            StructureState::FurnaceBlueprint => kind == FloorItemKind::FurnaceItem,
            StructureState::StatueBlueprint => kind == FloorItemKind::StatueItem,
            _ => false,
        };
        if valid {
            let need = (sc.required_materials() - sc.delivered_materials).max(0);
            used = carry.min(need);
            sc.delivered_materials += used;
        }
        sc.reserved_by = None;
    }

    let rem = carry - used;
    if rem > 0 {
        ctx.events
            .drop_events
            .push((kind, col.x, col.y, rem, false));
    }
    if used > 0 {
        if col.add_profession_xp(ProfessionKind::Hauler, 16) {
            ctx.events.levelup_fx.push((col.x, col.y));
        }
        ctx.events.focus_xp_gain += 1.0;
    }
    ctx.events.changed_storage = true;
    col.rebuild_sprite_cache();
    col.intent = ColonistIntent::Idle;
    col.anim = ColonistAnim::Idle;
}

/// Acarrea físicamente materias primas hasta una mesa de Carpintero o Cantero (Fase A -> Fase B).
pub(super) fn execute_supply_bench(
    col: &mut Colonist,
    _dx_final: f32,
    _dy_final: f32,
    ctx: &mut SimContext<'_>,
    _env: &SimStepEnv,
    _mults: &ColonistTickMults,
) {
    // Fase A: recoger ingrediente requerido y dirigirse a la mesa
    if col.carrying_item.is_none() {
        let Some(iid) = col.target_item_id else {
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        };
        let Some(item) = ctx.floor_items.iter().find(|it| it.id == iid && it.amount > 0) else {
            col.target_item_id = None;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        };
        let Some(bid) = col.target_bench_id else {
            ctx.events.release_item_ids.push(iid);
            col.target_item_id = None;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        };
        let Some(b) = ctx.benches.iter().find(|b| b.id == bid) else {
            ctx.events.release_item_ids.push(iid);
            col.target_item_id = None;
            col.target_bench_id = None;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        };
        let needed_rem = (b.active_recipe.ingredient_cost() - b.craft_input_stock).max(0);
        if b.state != BenchState::Built
            || !(b.auto_craft || b.queued_orders > 0)
            || !b.active_recipe.matches_ingredient(item.kind)
            || needed_rem <= 0
        {
            ctx.events.release_item_ids.push(iid);
            col.target_item_id = None;
            col.target_bench_id = None;
            col.intent = ColonistIntent::Idle;
            col.anim = ColonistAnim::Idle;
            return;
        }

        let take = item
            .amount
            .min(col.stats.carry_capacity().max(1))
            .min(needed_rem)
            .max(1);
        ctx.events.reduce_item_amounts.push((iid, take));
        ctx.events.changed_storage = true;
        col.carrying_item = Some(item.kind);
        col.carry_amount = take;
        col.target_item_id = None;
        col.target_x = b.x;
        col.target_y = b.y;
        col.wp_refresh_timer = 0.0;
        col.stuck_timer = 0.0;
        col.last_dist_to_target = ((b.x - col.x).powi(2) + (b.y - col.y).powi(2)).sqrt();
        col.anim = ColonistAnim::Carry;
        col.rebuild_sprite_cache();
        return;
    }

    // Fase B: depositar ingrediente en el stock interno de la mesa
    let Some(kind) = col.carrying_item.take() else {
        col.intent = ColonistIntent::Idle;
        return;
    };
    let carry = col.carry_amount.max(1);
    col.carry_amount = 0;

    let mut used = 0;
    if let Some(bid) = col.target_bench_id.take()
        && let Some(b) = ctx.benches.iter_mut().find(|b| b.id == bid)
    {
        if b.state == BenchState::Built && b.active_recipe.matches_ingredient(kind) {
            let need = (b.active_recipe.ingredient_cost() - b.craft_input_stock).max(0);
            used = carry.min(need);
            if used > 0 {
                b.craft_input_stock += used;
                b.craft_input_kind = Some(kind);
            }
        }
        b.reserved_by = None;
    }

    let rem = carry - used;
    if rem > 0 {
        ctx.events
            .drop_events
            .push((kind, col.x, col.y, rem, false));
    }
    if used > 0 {
        if col.add_profession_xp(ProfessionKind::Hauler, 16) {
            ctx.events.levelup_fx.push((col.x, col.y));
        }
        ctx.events.focus_xp_gain += 1.0;
    }
    ctx.events.changed_storage = true;
    col.rebuild_sprite_cache();
    col.intent = ColonistIntent::Idle;
    col.anim = ColonistAnim::Idle;
}

/// Entrega personalmente la orden al colono objetivo cuando el Líder se acerca lo suficiente.
pub(super) fn execute_relay_order(
    col: &mut Colonist,
    dx_final: f32,
    dy_final: f32,
    ctx: &mut SimContext<'_>,
) {
    col.vx = 0.0;
    col.vy = 0.0;
    col.facing = vector_to_facing(dx_final, dy_final);
    if let Some(tid) = col.target_colonist_id.take() {
        ctx.events.delivered_order_targets.push(tid);
        ctx.events.relay_fx.push((col.target_x, col.target_y));
        ctx.events.focus_xp_gain += 2.0;
    }
    col.intent = ColonistIntent::Idle;
    col.anim = ColonistAnim::Idle;
}
