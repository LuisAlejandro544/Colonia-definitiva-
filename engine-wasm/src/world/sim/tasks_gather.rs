// world/sim/tasks_gather.rs — Ejecución de tareas de recolección, equipamiento y flora:
// equipar herramientas, recoger objetos sueltos, talar árboles, minar menas, cortar arbustos,
// cultivar parcelas agrícolas y plantar brotes de árboles.

use crate::pixel_art::{ColonistAnim, ToolKind};

use super::super::types::{
    Colonist, ColonistIntent, CropKind, CropStage, FloorItemKind, ProfessionKind,
};
use super::{vector_to_facing, ColonistTickMults, SimContext, SimStepEnv};

/// Equipa la herramienta objetivo del suelo devolviendo al suelo la herramienta anterior si existía.
pub(super) fn execute_equip_tool(col: &mut Colonist, ctx: &mut SimContext<'_>) {
    if let Some(iid) = col.target_item_id
        && let Some(item) = ctx.floor_items.iter().find(|it| it.id == iid)
    {
        if let Some(new_tool) = item.kind.to_tool() {
            if let Some(old_kind) = FloorItemKind::from_tool(col.equipped_tool) {
                ctx.events
                    .drop_events
                    .push((old_kind, col.x + 8.0, col.y + 4.0, 1, false));
            }
            col.equipped_tool = new_tool;
            ctx.events.remove_item_ids.push(iid);
            ctx.events.changed_storage = true;
            col.rebuild_sprite_cache();
        }
    }
    col.target_item_id = None;
    col.intent = ColonistIntent::Idle;
    col.anim = ColonistAnim::Idle;
}

/// Recoge un ítem suelto del mapa para transportarlo al almacén.
pub(super) fn execute_pickup_item(col: &mut Colonist, ctx: &mut SimContext<'_>) {
    if let Some(iid) = col.target_item_id
        && let Some(item) = ctx.floor_items.iter().find(|it| it.id == iid)
    {
        col.carrying_item = Some(item.kind);
        col.carry_amount = item.amount;
        ctx.events.remove_item_ids.push(iid);
        ctx.events.changed_storage = true;
        col.rebuild_sprite_cache();
    }
    col.target_item_id = None;
    col.intent = ColonistIntent::Idle;
    col.anim = ColonistAnim::Carry;
}

/// Ejecuta tala de árboles, minado de piedra/carbón o recolección de bayas silvestres.
pub(super) fn execute_gather_resource(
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
    let total_mult = tool_mult * prof_mult * mults.stat_phys * mults.morale_mult;
    col.anim_time += dt * 8.0 * total_mult;
    col.work_progress += dt * total_mult;
    col.energy = (col.energy - dt * 0.028 * mults.stat_drain).max(0.0);

    if col.work_progress >= 1.8 {
        col.work_progress = 0.0;
        let item_kind = match col.intent {
            ColonistIntent::GatherWood => {
                let sp_sub = col.target_prop_id.map_or(0, |id| ctx.prop_subtype_of(id));
                FloorItemKind::wood_from_tree_species(sp_sub)
            }
            ColonistIntent::GatherStone => {
                let ore_sub = col.target_prop_id.map_or(1, |id| ctx.prop_subtype_of(id));
                if ore_sub == 0 {
                    FloorItemKind::Coal
                } else {
                    FloorItemKind::Stone
                }
            }
            _ => FloorItemKind::Berries,
        };

        // En árboles maduros los hachazos intermedios solo desgastan durabilidad y sueltan virutas;
        // toda la madera (5-6 troncos + 1 brote) cae únicamente al derribar el árbol.
        if col.intent == ColonistIntent::GatherWood
            && let Some(pid) = col.target_prop_id
        {
            let rem = ctx.prop_amount_of(pid);
            ctx.events
                .harvest_prop_ids
                .push((pid, item_kind as u8, col.x, col.y, false));
            if rem > 1 {
                if col.add_profession_xp(ProfessionKind::Lumberjack, 8) {
                    ctx.events.levelup_fx.push((col.x, col.y));
                }
                ctx.events.focus_xp_gain += 0.6;
                return;
            }
            let total_yield = if col.equipped_tool == ToolKind::Axe { 6 } else { 5 };
            let cap = col.stats.carry_capacity().max(1);
            let carry = total_yield.min(cap);
            let excess = total_yield - carry;
            col.carrying_item = Some(item_kind);
            col.carry_amount = carry;
            col.rebuild_sprite_cache();
            if excess > 0 {
                ctx.events.drop_events.push((
                    item_kind,
                    col.x - 8.0,
                    col.y + 6.0,
                    excess,
                    false,
                ));
            }
            ctx.events.drop_events.push((
                FloorItemKind::TreeSapling,
                col.x + 10.0,
                col.y + 4.0,
                1,
                false,
            ));
            let xp_gain = if tool_mult > 1.0 { base_xp + 12 } else { base_xp };
            if col.add_profession_xp(ProfessionKind::Lumberjack, xp_gain) {
                ctx.events.levelup_fx.push((col.x, col.y));
            }
            ctx.events.focus_xp_gain += 2.5;
            col.target_prop_id = None;
            col.intent = ColonistIntent::Idle;
            return;
        }

        col.carrying_item = Some(item_kind);
        col.carry_amount = col.stats.carry_capacity();
        col.rebuild_sprite_cache();

        let xp_gain = if tool_mult > 1.0 {
            base_xp + 10
        } else {
            base_xp
        };
        if col.add_profession_xp(matching_prof, xp_gain) {
            ctx.events.levelup_fx.push((col.x, col.y));
        }
        if col.intent == ColonistIntent::GatherStone
            && col.has_profession(ProfessionKind::Mason)
            && col.add_profession_xp(ProfessionKind::Mason, 10)
        {
            ctx.events.levelup_fx.push((col.x, col.y));
        }

        if let Some(pid) = col.target_prop_id {
            ctx.events
                .harvest_prop_ids
                .push((pid, item_kind as u8, col.x, col.y, false));
        }
        ctx.events.focus_xp_gain += 2.5;
        col.target_prop_id = None;
        col.intent = ColonistIntent::Idle;
    }
}

/// Corta arbustos designados obteniendo palos y eventuales semillas o brotes de árbol.
pub(super) fn execute_cut_shrub(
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

    let prof_level = col.profession_level(ProfessionKind::Lumberjack);
    let prof_mult = 1.0 + (prof_level as f32 * 0.08);
    let tool_mult = match col.equipped_tool {
        ToolKind::Axe => 1.5,
        ToolKind::Sword => 1.35,
        ToolKind::Hoe => 1.25,
        _ => 1.0,
    };
    let total_mult = tool_mult * prof_mult * mults.stat_phys * mults.morale_mult;
    col.anim_time += dt * 8.5 * total_mult;
    col.work_progress += dt * total_mult;
    col.energy = (col.energy - dt * 0.022 * mults.stat_drain).max(0.0);

    if col.work_progress >= 1.05 {
        col.work_progress = 0.0;
        col.carrying_item = Some(FloorItemKind::Sticks);
        col.carry_amount = col.stats.carry_capacity();
        col.rebuild_sprite_cache();

        let xp_gain = if tool_mult > 1.0 { 22 } else { 16 };
        if col.add_profession_xp(ProfessionKind::Lumberjack, xp_gain) {
            ctx.events.levelup_fx.push((col.x, col.y));
        }

        if let Some(pid) = col.target_prop_id {
            ctx.events.harvest_prop_ids.push((
                pid,
                FloorItemKind::Sticks as u8,
                col.x,
                col.y,
                true,
            ));
        }
        // Arbustos silvestres sueltan semillas o algún brote de árbol joven
        if (env.tick_now + col.id as u64).is_multiple_of(2) {
            let drop_k = match (env.tick_now / 2 + col.id as u64) % 5 {
                0 | 1 => FloorItemKind::PotatoSeed,
                2 | 3 => FloorItemKind::CarrotSeed,
                _ => FloorItemKind::TreeSapling,
            };
            ctx.events
                .drop_events
                .push((drop_k, col.x + 6.0, col.y + 4.0, 1, false));
        }
        ctx.events.focus_xp_gain += 2.0;
        col.target_prop_id = None;
        col.intent = ColonistIntent::Idle;
    }
}

/// Planta un brote de árbol en una parcela de siembra persistente.
pub(super) fn execute_plant_tree(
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
        .profession_level(ProfessionKind::Farmer)
        .max(col.profession_level(ProfessionKind::Lumberjack));
    let tool_mult = match col.equipped_tool {
        ToolKind::Shovel | ToolKind::Hoe => 1.35,
        _ => 1.0,
    };
    let mult = (1.0 + prof_level as f32 * 0.08)
        * tool_mult
        * mults.stat_craft
        * mults.morale_mult
        * env.focus_farm_mult;
    col.anim_time += dt * 8.0 * mult;
    col.work_progress += dt * mult;
    col.energy = (col.energy - dt * 0.02 * mults.stat_drain).max(0.0);

    if col.work_progress >= 0.95 {
        col.work_progress = 0.0;
        if let Some(spidx) = col.target_sapling_tile.take()
            && let Some(sp) = ctx.saplings.get_mut(spidx)
        {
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
                } else if ctx.stock.tree_saplings > 0 {
                    ctx.stock.tree_saplings -= 1;
                    ctx.events.consume_tree_saplings_count += 1;
                    true
                } else {
                    false
                };
                if consumed {
                    sp.planted = true;
                    sp.stage = 0;
                    sp.growth = 0.02;
                    ctx.events.build_fx.push((col.target_x, col.target_y));
                    let xp_prof = if col.has_profession(ProfessionKind::Lumberjack) {
                        ProfessionKind::Lumberjack
                    } else {
                        ProfessionKind::Farmer
                    };
                    if col.add_profession_xp(xp_prof, 22) {
                        ctx.events.levelup_fx.push((col.x, col.y));
                    }
                    ctx.events.focus_xp_gain += 2.5;
                    ctx.events.changed_storage = true;
                }
            }
        }
        col.intent = ColonistIntent::Idle;
        col.anim = ColonistAnim::Idle;
    }
}

/// Hidrata al colono en la orilla del río más cercano recuperando su sed al 100%.
pub(super) fn execute_drink_water(
    col: &mut Colonist,
    dx_final: f32,
    dy_final: f32,
    ctx: &mut SimContext<'_>,
    env: &SimStepEnv,
    _mults: &ColonistTickMults,
) {
    let dt = env.dt;
    col.vx = 0.0;
    col.vy = 0.0;
    col.facing = vector_to_facing(dx_final, dy_final);
    col.anim = ColonistAnim::Work;
    col.anim_time += dt * 5.0;
    col.work_progress += dt;

    if (env.tick_now + col.id as u64).is_multiple_of(8) {
        ctx.events.river_drink_fx.push((col.x, col.y - 10.0));
    }

    if col.work_progress >= 0.95 {
        col.work_progress = 0.0;
        col.hydration = 1.0;
        col.energy = (col.energy + 0.04).min(1.0);
        ctx.events.river_drink_fx.push((col.x, col.y - 12.0));
        col.intent = ColonistIntent::Idle;
        col.anim = ColonistAnim::Idle;
    }
}

/// Siembra semillas disponibles o cosecha cultivos maduros en una parcela agrícola.
pub(super) fn execute_tend_farm(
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

    let prof_level = col.profession_level(ProfessionKind::Farmer);
    let prof_mult = 1.0 + (prof_level as f32 * 0.09);
    let tool_mult = match col.equipped_tool {
        ToolKind::Hoe => 1.5,
        ToolKind::Shovel => 1.25,
        _ => 1.0,
    };
    let total_mult =
        prof_mult * tool_mult * mults.stat_craft * mults.morale_mult * env.focus_farm_mult;
    col.anim_time += dt * 8.0 * total_mult;
    col.work_progress += dt * total_mult;
    col.energy = (col.energy - dt * 0.022 * mults.stat_drain).max(0.0);

    if col.work_progress >= 1.4 {
        col.work_progress = 0.0;
        if let Some(fidx) = col.target_farm_tile.take()
            && let Some(fc) = ctx.farms.get_mut(fidx)
        {
            fc.reserved_by = None;
            if fc.stage == CropStage::Untilled {
                let has_seed = match fc.crop {
                    CropKind::Potato => ctx.stock.potato_seeds > 0,
                    CropKind::Carrot => ctx.stock.carrot_seeds > 0,
                };
                if has_seed {
                    match fc.crop {
                        CropKind::Potato => ctx.stock.potato_seeds -= 1,
                        CropKind::Carrot => ctx.stock.carrot_seeds -= 1,
                    }
                    ctx.events.seed_consume_crops.push(fc.crop);
                    fc.stage = CropStage::Planted;
                    fc.growth = 0.04;
                    if col.add_profession_xp(ProfessionKind::Farmer, 18) {
                        ctx.events.levelup_fx.push((col.x, col.y));
                    }
                    ctx.events.focus_xp_gain += 2.0;
                    ctx.events.changed_storage = true;
                }
            } else if fc.stage == CropStage::Mature {
                let harvest_item = fc.crop.to_floor_item();
                let seed_drop = fc.crop.to_seed_item();
                fc.stage = CropStage::Untilled;
                fc.growth = 0.0;
                col.carrying_item = Some(harvest_item);
                col.carry_amount = col.stats.carry_capacity();
                col.rebuild_sprite_cache();
                ctx.events.drop_events.push((
                    seed_drop,
                    col.x + 8.0,
                    col.y + 6.0,
                    2 + env.focus_seed_bonus,
                    false,
                ));
                if col.add_profession_xp(ProfessionKind::Farmer, 28) {
                    ctx.events.levelup_fx.push((col.x, col.y));
                }
                ctx.events.focus_xp_gain += 3.0;
                ctx.events.changed_storage = true;
            }
        }
        col.intent = ColonistIntent::Idle;
        col.anim = ColonistAnim::Idle;
    }
}
