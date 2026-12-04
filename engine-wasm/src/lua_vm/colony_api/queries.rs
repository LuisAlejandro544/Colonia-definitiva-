// lua_vm/colony_api/queries.rs — Consultas espaciales de objetivos cercanos para Lua 5.5.1:
// implementa `colony.find_nearest(x, y, kind)` y `colony.find_supply_job(x, y, mode)`
// incluyendo orillas de río, planos abastecidos, mesas con insumos y reparto anti-aglomeración.

#![allow(non_snake_case)]

use std::os::raw::c_int;

use crate::pixel_art::ToolKind;
use crate::world::{
    BenchKind, BenchState, ColonistIntent, CropStage, FloorState, PropKind, StructureState,
    WallState, COLONIST_AUTONOMOUS_SEARCH_RADIUS, TILE_SIZE,
};

use super::super::ffi::{
    get_str_arg, lua_State, lua_pushboolean, lua_pushinteger, lua_pushnumber, lua_tonumberx,
};
use super::{bench_craft_inputs_ready, pick_best_supply_job, with_world};

/// Busca el objetivo libre más cercano (río, obra abastecida, mesa con insumos, recurso, etc.).
pub(super) unsafe extern "C" fn lua_colony_find_nearest(L: *mut lua_State) -> c_int {
    let x = unsafe { lua_tonumberx(L, 1, std::ptr::null_mut()) } as f32;
    let y = unsafe { lua_tonumberx(L, 2, std::ptr::null_mut()) } as f32;
    let kind = unsafe { get_str_arg(L, 3) };

    let res = with_world(|w| {
        if kind == "refuge" {
            return Some((1u32, w.refuge_x, w.refuge_y));
        }
        if kind == "water" || kind == "river" {
            return w
                .find_nearest_river_drink_spot(x, y)
                .map(|(_idx, wx, wy)| (1u32, wx, wy));
        }
        if kind == "storage_slot" {
            return w.find_storage_drop_spot(x, y).map(|(sx, sy)| (1u32, sx, sy));
        }
        if matches!(
            kind.as_str(),
            "tool" | "axe" | "pickaxe" | "hoe" | "shovel" | "sword" | "chisel"
        ) {
            let wanted_tool = match kind.as_str() {
                "axe" => Some(ToolKind::Axe),
                "pickaxe" => Some(ToolKind::Pickaxe),
                "hoe" => Some(ToolKind::Hoe),
                "shovel" => Some(ToolKind::Shovel),
                "sword" => Some(ToolKind::Sword),
                "chisel" => Some(ToolKind::Chisel),
                _ => None,
            };
            let max_r2 = COLONIST_AUTONOMOUS_SEARCH_RADIUS * COLONIST_AUTONOMOUS_SEARCH_RADIUS;
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for item in &w.floor_items {
                let Some(it_tool) = item.kind.to_tool() else {
                    continue;
                };
                if item.reserved_by.is_some() {
                    continue;
                }
                if let Some(wt) = wanted_tool
                    && it_tool != wt
                {
                    continue;
                }
                let d2 = (item.x - x).powi(2) + (item.y - y).powi(2);
                let d2_ref = (item.x - w.refuge_x).powi(2) + (item.y - w.refuge_y).powi(2);
                if d2 > max_r2 && d2_ref > max_r2 {
                    continue;
                }
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, item.id, item.x, item.y));
                }
            }
            return best.map(|(_, id, ix, iy)| (id, ix, iy));
        }
        if kind == "loose_item" {
            let max_r2 = COLONIST_AUTONOMOUS_SEARCH_RADIUS * COLONIST_AUTONOMOUS_SEARCH_RADIUS;
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for item in &w.floor_items {
                if item.in_storage || item.reserved_by.is_some() {
                    continue;
                }
                let d2 = (item.x - x).powi(2) + (item.y - y).powi(2);
                let d2_ref = (item.x - w.refuge_x).powi(2) + (item.y - w.refuge_y).powi(2);
                if d2 > max_r2 && d2_ref > max_r2 {
                    continue;
                }
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, item.id, item.x, item.y));
                }
            }
            return best.map(|(_, id, ix, iy)| (id, ix, iy));
        }
        if kind == "wall_blueprint" || kind == "door_blueprint" {
            let target_state = if kind == "door_blueprint" {
                WallState::DoorBlueprint
            } else {
                WallState::WoodBlueprint
            };
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, wc) in w.walls.iter().enumerate() {
                if wc.state != target_state || wc.reserved_by.is_some() || !wc.is_material_ready() {
                    continue;
                }
                let gx = idx % w.grid_w;
                let gy = idx / w.grid_w;
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let d2 = (wx - x).powi(2) + (wy - y).powi(2);
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, (idx + 1) as u32, wx, wy));
                }
            }
            return best.map(|(_, id, wx, wy)| (id, wx, wy));
        }
        if kind == "floor_blueprint" {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, fc) in w.floors.iter().enumerate() {
                if fc.state != FloorState::WoodPlankBlueprint
                    || fc.reserved_by.is_some()
                    || !fc.is_material_ready()
                {
                    continue;
                }
                let gx = idx % w.grid_w;
                let gy = idx / w.grid_w;
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let d2 = (wx - x).powi(2) + (wy - y).powi(2);
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, (idx + 1) as u32, wx, wy));
                }
            }
            return best.map(|(_, id, wx, wy)| (id, wx, wy));
        }
        if matches!(
            kind.as_str(),
            "bench_blueprint" | "carpenter_bench_blueprint" | "mason_bench_blueprint"
        ) {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for b in &w.benches {
                if b.state != BenchState::Blueprint
                    || b.reserved_by.is_some()
                    || !b.is_build_material_ready()
                {
                    continue;
                }
                if kind == "carpenter_bench_blueprint" && b.kind != BenchKind::Carpenter {
                    continue;
                }
                if kind == "mason_bench_blueprint" && b.kind != BenchKind::Mason {
                    continue;
                }
                let d2 = (b.x - x).powi(2) + (b.y - y).powi(2);
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, b.id, b.x, b.y));
                }
            }
            return best.map(|(_, id, bx, by)| (id, bx, by));
        }
        if matches!(
            kind.as_str(),
            "craft_bench" | "carpenter_craft_bench" | "mason_craft_bench"
        ) {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for b in &w.benches {
                if b.state != BenchState::Built
                    || b.reserved_by.is_some()
                    || (!b.auto_craft && b.queued_orders <= 0)
                    || !bench_craft_inputs_ready(b)
                {
                    continue;
                }
                if kind == "carpenter_craft_bench" && b.kind != BenchKind::Carpenter {
                    continue;
                }
                if kind == "mason_craft_bench" && b.kind != BenchKind::Mason {
                    continue;
                }
                let d2 = (b.x - x).powi(2) + (b.y - y).powi(2);
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, b.id, b.x, b.y));
                }
            }
            return best.map(|(_, id, bx, by)| (id, bx, by));
        }
        if matches!(
            kind.as_str(),
            "structure_blueprint" | "furnace_blueprint" | "statue_blueprint"
        ) {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, sc) in w.structures.iter().enumerate() {
                if sc.reserved_by.is_some() || !sc.is_material_ready() {
                    continue;
                }
                let match_kind = match kind.as_str() {
                    "furnace_blueprint" => sc.state == StructureState::FurnaceBlueprint,
                    "statue_blueprint" => sc.state == StructureState::StatueBlueprint,
                    _ => matches!(
                        sc.state,
                        StructureState::FurnaceBlueprint | StructureState::StatueBlueprint
                    ),
                };
                if !match_kind {
                    continue;
                }
                let gx = idx % w.grid_w;
                let gy = idx / w.grid_w;
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let d2 = (wx - x).powi(2) + (wy - y).powi(2);
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, (idx + 1) as u32, wx, wy));
                }
            }
            return best.map(|(_, id, wx, wy)| (id, wx, wy));
        }
        if kind == "sapling_task" {
            if w.tree_saplings <= 0 {
                return None;
            }
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for (idx, sp) in w.sapling_plots.iter().enumerate() {
                if !sp.active || sp.planted || sp.reserved_by.is_some() {
                    continue;
                }
                let gx = idx % w.grid_w;
                let gy = idx / w.grid_w;
                if w.has_tree_on_tile(gx, gy) {
                    continue;
                }
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let d2 = (wx - x).powi(2) + (wy - y).powi(2);
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, (idx + 1) as u32, wx, wy));
                }
            }
            return best.map(|(_, id, wx, wy)| (id, wx, wy));
        }
        if kind == "order_target" {
            let mut best: Option<(f32, u32, f32, f32)> = None;
            for c in &w.colonists {
                if Some(c.id) == w.leader_id || c.order_confirmed {
                    continue;
                }
                let is_work_intent = matches!(
                    c.intent,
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
                if !is_work_intent {
                    continue;
                }
                let already_targeted = w.colonists.iter().any(|l| {
                    l.intent == ColonistIntent::RelayOrder && l.target_colonist_id == Some(c.id)
                });
                if already_targeted {
                    continue;
                }
                let d2 = (c.x - x).powi(2) + (c.y - y).powi(2);
                if best.is_none_or(|(bd2, _, _, _)| d2 < bd2) {
                    best = Some((d2, c.id, c.x, c.y));
                }
            }
            return best.map(|(_, id, cx, cy)| (id, cx, cy));
        }
        if kind == "farm_task" {
            let mut best: Option<(u8, f32, u32, f32, f32)> = None;
            for (idx, fc) in w.farm_plots.iter().enumerate() {
                if !fc.active || fc.reserved_by.is_some() {
                    continue;
                }
                let priority = match fc.stage {
                    CropStage::Mature => 0u8,
                    CropStage::Untilled => {
                        if w.seed_count_for(fc.crop) <= 0 {
                            continue;
                        }
                        1u8
                    }
                    _ => continue,
                };
                let gx = idx % w.grid_w;
                let gy = idx / w.grid_w;
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let d2 = (wx - x).powi(2) + (wy - y).powi(2);
                let replace = match best {
                    None => true,
                    Some((bp, bd2, _, _, _)) => priority < bp || (priority == bp && d2 < bd2),
                };
                if replace {
                    best = Some((priority, d2, (idx + 1) as u32, wx, wy));
                }
            }
            return best.map(|(_, _, id, wx, wy)| (id, wx, wy));
        }

        // Reparto inteligente anti-aglomeración sobre árboles/menas/arbustos ya atendidos
        let mut best: Option<(f32, u32, f32, f32)> = None;
        for prop in &w.props {
            let matches = match kind.as_str() {
                "tree" | "designated_tree" | "wood" => {
                    prop.kind == PropKind::Tree && prop.designated
                }
                "ore" | "stone" | "designated_ore" => {
                    (prop.kind == PropKind::OreVein
                        || (prop.kind == PropKind::Resource && prop.subtype == 1))
                        && prop.designated
                }
                "shrub" | "designated_shrub" | "cut_shrub" => {
                    prop.kind == PropKind::Shrub && prop.designated
                }
                "berry" | "food" => {
                    (prop.kind == PropKind::Shrub && prop.subtype == 0)
                        || (prop.kind == PropKind::Resource && prop.subtype == 2)
                }
                _ => false,
            };
            if !matches || prop.amount <= 0 {
                continue;
            }
            let targeted_by = w
                .colonists
                .iter()
                .filter(|c| c.target_prop_id == Some(prop.id))
                .count() as f32;
            let crowd_penalty = (1.0 + targeted_by * 5.0).powi(2);
            let score = ((prop.x - x).powi(2) + (prop.y - y).powi(2)) * crowd_penalty;
            if best.is_none_or(|(bd2, _, _, _)| score < bd2) {
                best = Some((score, prop.id, prop.x, prop.y));
            }
        }
        best.map(|(_, id, px, py)| (id, px, py))
    })
    .flatten();

    match res {
        Some((id, px, py)) => unsafe {
            lua_pushboolean(L, 1);
            lua_pushinteger(L, id as i64);
            lua_pushnumber(L, px as f64);
            lua_pushnumber(L, py as f64);
            4
        },
        None => unsafe {
            lua_pushboolean(L, 0);
            lua_pushinteger(L, 0);
            lua_pushnumber(L, x as f64);
            lua_pushnumber(L, y as f64);
            4
        },
    }
}

/// Busca el mejor trabajo pendiente de transporte físico de materiales (`mode`: `"build"`, `"bench"` o `"any"`).
/// Devuelve `(ok, site_kind, site_id, item_id, item_x, item_y)`.
pub(super) unsafe extern "C" fn lua_colony_find_supply_job(L: *mut lua_State) -> c_int {
    let x = unsafe { lua_tonumberx(L, 1, std::ptr::null_mut()) } as f32;
    let y = unsafe { lua_tonumberx(L, 2, std::ptr::null_mut()) } as f32;
    let mode = unsafe { get_str_arg(L, 3) };

    let res = with_world(|w| pick_best_supply_job(w, x, y, mode.as_str())).flatten();

    match res {
        Some(job) => unsafe {
            lua_pushboolean(L, 1);
            lua_pushinteger(L, job.site_kind as i64);
            lua_pushinteger(L, job.site_id as i64);
            lua_pushinteger(L, job.item_id as i64);
            lua_pushnumber(L, job.item_x as f64);
            lua_pushnumber(L, job.item_y as f64);
            6
        },
        None => unsafe {
            lua_pushboolean(L, 0);
            lua_pushinteger(L, 0);
            lua_pushinteger(L, 0);
            lua_pushinteger(L, 0);
            lua_pushnumber(L, x as f64);
            lua_pushnumber(L, y as f64);
            6
        },
    }
}
