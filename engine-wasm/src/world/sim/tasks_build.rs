// world/sim/tasks_build.rs — Ejecución de construcción, carpintería, cantería y órdenes del Líder:
// paredes, puertas, suelos de tablones, mesas de trabajo, fabricación de recetas, hornos, estatuas y relevo de órdenes.

use crate::pixel_art::{ColonistAnim, ToolKind};

use super::super::types::{
    BenchKind, BenchState, Colonist, ColonistIntent, CraftRecipe, FloorItemKind, FloorState,
    ProfessionKind, StructureState, WallState, MASON_BENCH_STONE_COST, PLANK_FLOOR_COST,
    WOOD_BENCH_COST, WOOD_DOOR_PLANK_COST, WOOD_WALL_COST,
};
use super::{vector_to_facing, ColonistTickMults, SimContext, SimStepEnv};

/// Construye paredes o puertas de madera consumiendo los materiales cargados o almacenados.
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
            wc.progress += dt * mult;
            if wc.progress >= 1.35 {
                let (new_state, consumed) = match wc.state {
                    WallState::WoodBlueprint => {
                        let carrying_wood = col.carrying_item.map_or(false, |k| k.is_wood());
                        let ok = if carrying_wood && col.carry_amount >= WOOD_WALL_COST {
                            col.carry_amount -= WOOD_WALL_COST;
                            if col.carry_amount <= 0 {
                                col.carrying_item = None;
                                col.carry_amount = 0;
                                col.rebuild_sprite_cache();
                            }
                            true
                        } else if ctx.stock.wood >= WOOD_WALL_COST {
                            ctx.stock.wood -= WOOD_WALL_COST;
                            true
                        } else {
                            false
                        };
                        (WallState::WoodWall, ok)
                    }
                    WallState::DoorBlueprint => {
                        let ok = if col.carrying_item == Some(FloorItemKind::WoodenDoor)
                            && col.carry_amount >= 1
                        {
                            col.carry_amount -= 1;
                            if col.carry_amount <= 0 {
                                col.carrying_item = None;
                                col.carry_amount = 0;
                                col.rebuild_sprite_cache();
                            }
                            true
                        } else if ctx.stock.doors >= 1 {
                            ctx.stock.doors -= 1;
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
                        } else if ctx.stock.planks >= WOOD_DOOR_PLANK_COST {
                            ctx.stock.planks -= WOOD_DOOR_PLANK_COST;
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

/// Construye suelos de tablones de madera consumiendo tablones disponibles.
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
                } else if ctx.stock.planks >= PLANK_FLOOR_COST {
                    ctx.stock.planks -= PLANK_FLOOR_COST;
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

/// Construye mesas del Carpintero o mesas de Cantero consumiendo madera o piedra respectivamente.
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
            bench.build_progress += dt * mult;
            if bench.build_progress >= 1.5 {
                let consumed = match bench.kind {
                    BenchKind::Carpenter => {
                        let carrying_wood = col.carrying_item.map_or(false, |k| k.is_wood());
                        if carrying_wood && col.carry_amount >= WOOD_BENCH_COST {
                            col.carry_amount -= WOOD_BENCH_COST;
                            if col.carry_amount <= 0 {
                                col.carrying_item = None;
                                col.carry_amount = 0;
                                col.rebuild_sprite_cache();
                            }
                            true
                        } else if ctx.stock.wood >= WOOD_BENCH_COST {
                            ctx.stock.wood -= WOOD_BENCH_COST;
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
                        } else if ctx.stock.stone >= MASON_BENCH_STONE_COST {
                            ctx.stock.stone -= MASON_BENCH_STONE_COST;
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

/// Fabrica objetos en mesas de Carpintero o Cantero reduciendo su durabilidad por cada pieza producida.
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
    let mult = prof_mult * tool_mult * mults.stat_craft * mults.morale_mult * env.focus_craft_build_mult;
    col.anim_time += dt * 8.5 * mult;
    col.energy = (col.energy - dt * 0.022 * mults.stat_drain).max(0.0);

    if let Some(bid) = col.target_bench_id {
        if let Some(bench) = ctx.benches.iter_mut().find(|b| b.id == bid) {
            let recipe = bench.active_recipe;
            bench.craft_progress += dt * mult;
            col.work_progress = bench.craft_progress;
            if bench.craft_progress >= recipe.work_time() {
                let cost = recipe.ingredient_cost();
                let consumed = match recipe {
                    CraftRecipe::Planks => {
                        if ctx.stock.wood >= cost {
                            ctx.stock.wood -= cost;
                            true
                        } else {
                            false
                        }
                    }
                    CraftRecipe::StoneBricks => {
                        if ctx.stock.stone >= cost {
                            ctx.stock.stone -= cost;
                            true
                        } else {
                            false
                        }
                    }
                    CraftRecipe::Furnace | CraftRecipe::Statue => {
                        if ctx.stock.bricks >= cost {
                            ctx.stock.bricks -= cost;
                            true
                        } else {
                            false
                        }
                    }
                    _ => {
                        if ctx.stock.planks >= cost {
                            ctx.stock.planks -= cost;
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

/// Instala hornos de piedra o estatuas talladas fabricados previamente en el taller de Cantero.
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
                        } else if ctx.stock.furnaces >= 1 {
                            ctx.stock.furnaces -= 1;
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
                        } else if ctx.stock.statues >= 1 {
                            ctx.stock.statues -= 1;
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
