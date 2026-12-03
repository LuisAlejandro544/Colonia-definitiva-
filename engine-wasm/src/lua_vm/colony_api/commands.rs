// lua_vm/colony_api/commands.rs — Asignación de órdenes de IA desde Lua hacia colonos:
// implementa `colony.command(...)` validando herramienta, reservas exclusivas y entrega del Líder.

#![allow(non_snake_case)]

use std::os::raw::c_int;

use crate::world::{
    tool_compatible_with_intent, BenchState, ColonistIntent, CropStage, FloorState, StructureState,
    WallState, COLONIST_WANDER_RADIUS,
};

use super::super::ffi::{get_str_arg, lua_State, lua_tointegerx, lua_tonumberx};
use super::with_world;

/// Asigna una intención y reserva exclusiva al colono indicado desde Lua.
pub(super) unsafe extern "C" fn lua_colony_command(L: *mut lua_State) -> c_int {
    let cid = unsafe { lua_tointegerx(L, 1, std::ptr::null_mut()) } as u32;
    let action = unsafe { get_str_arg(L, 2) };
    let target_id = unsafe { lua_tointegerx(L, 3, std::ptr::null_mut()) } as u32;
    let tx = unsafe { lua_tonumberx(L, 4, std::ptr::null_mut()) } as f32;
    let ty = unsafe { lua_tonumberx(L, 5, std::ptr::null_mut()) } as f32;

    with_world(|w| {
        let intended = match action.as_str() {
            "gather_wood" => ColonistIntent::GatherWood,
            "gather_stone" => ColonistIntent::GatherStone,
            "gather_food" => ColonistIntent::GatherFood,
            "cut_shrub" => ColonistIntent::CutShrub,
            "equip_tool" => ColonistIntent::EquipTool,
            "pickup_item" => ColonistIntent::PickupItem,
            "haul_to_storage" => ColonistIntent::HaulToStorage,
            "rest" => ColonistIntent::Rest,
            "sleep" => ColonistIntent::Sleep,
            "build_wall" => ColonistIntent::BuildWall,
            "build_floor" => ColonistIntent::BuildFloor,
            "build_bench" => ColonistIntent::BuildBench,
            "craft_carpenter" => ColonistIntent::CraftCarpenter,
            "tend_farm" => ColonistIntent::TendFarm,
            "build_structure" => ColonistIntent::BuildStructure,
            "plant_tree" => ColonistIntent::PlantTree,
            "relay_order" => ColonistIntent::RelayOrder,
            "wander" => ColonistIntent::Wander,
            _ => ColonistIntent::Idle,
        };

        let Some(col_idx) = w.colonists.iter().position(|c| c.id == cid) else {
            return;
        };

        if !tool_compatible_with_intent(w.colonists[col_idx].equipped_tool, intended) {
            return;
        }

        // Liberación unificada de cualquier reserva previa del colono
        w.release_colonist_reservations(col_idx);

        // Las órdenes de trabajo asignadas a no-líderes esperan entrega personal del Líder
        let is_leader = Some(cid) == w.leader_id;
        let requires_leader_relay = !is_leader
            && matches!(
                intended,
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

        match intended {
            ColonistIntent::RelayOrder => {
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_colonist_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = true;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::EquipTool | ColonistIntent::PickupItem => {
                if let Some(it) = w.floor_items.iter_mut().find(|i| i.id == target_id) {
                    it.reserved_by = Some(cid);
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_item_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_prop_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::BuildWall => {
                if target_id == 0 {
                    return;
                }
                let widx = (target_id - 1) as usize;
                let ok = w.walls.get_mut(widx).map_or(false, |wc| {
                    if matches!(
                        wc.state,
                        WallState::WoodBlueprint | WallState::DoorBlueprint
                    ) && wc.reserved_by.is_none()
                    {
                        wc.reserved_by = Some(cid);
                        true
                    } else {
                        false
                    }
                });
                if !ok {
                    return;
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_wall_tile = Some(widx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::BuildFloor => {
                if target_id == 0 {
                    return;
                }
                let flidx = (target_id - 1) as usize;
                let ok = w.floors.get_mut(flidx).map_or(false, |fc| {
                    if fc.state == FloorState::WoodPlankBlueprint && fc.reserved_by.is_none() {
                        fc.reserved_by = Some(cid);
                        true
                    } else {
                        false
                    }
                });
                if !ok {
                    return;
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_floor_tile = Some(flidx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::BuildBench | ColonistIntent::CraftCarpenter => {
                if target_id == 0 {
                    return;
                }
                let wanted_state = if intended == ColonistIntent::BuildBench {
                    BenchState::Blueprint
                } else {
                    BenchState::Built
                };
                let ok = w
                    .benches
                    .iter_mut()
                    .find(|b| b.id == target_id)
                    .map_or(false, |b| {
                        if b.state == wanted_state && b.reserved_by.is_none() {
                            b.reserved_by = Some(cid);
                            true
                        } else {
                            false
                        }
                    });
                if !ok {
                    return;
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_bench_id = Some(target_id);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::BuildStructure => {
                if target_id == 0 {
                    return;
                }
                let sidx = (target_id - 1) as usize;
                let ok = w.structures.get_mut(sidx).map_or(false, |sc| {
                    if matches!(
                        sc.state,
                        StructureState::FurnaceBlueprint | StructureState::StatueBlueprint
                    ) && sc.reserved_by.is_none()
                    {
                        sc.reserved_by = Some(cid);
                        true
                    } else {
                        false
                    }
                });
                if !ok {
                    return;
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_structure_tile = Some(sidx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::PlantTree => {
                if target_id == 0 {
                    return;
                }
                let spidx = (target_id - 1) as usize;
                let ok = w.sapling_plots.get_mut(spidx).map_or(false, |sp| {
                    if sp.active && !sp.planted && sp.reserved_by.is_none() {
                        sp.reserved_by = Some(cid);
                        true
                    } else {
                        false
                    }
                });
                if !ok {
                    return;
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_sapling_tile = Some(spidx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::TendFarm => {
                if target_id == 0 {
                    return;
                }
                let fidx = (target_id - 1) as usize;
                let ok = w.farm_plots.get_mut(fidx).map_or(false, |fc| {
                    if fc.active
                        && matches!(fc.stage, CropStage::Untilled | CropStage::Mature)
                        && fc.reserved_by.is_none()
                    {
                        fc.reserved_by = Some(cid);
                        true
                    } else {
                        false
                    }
                });
                if !ok {
                    return;
                }
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_farm_tile = Some(fidx);
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
            ColonistIntent::Wander => {
                let hx = w.colonists[col_idx].home_x;
                let hy = w.colonists[col_idx].home_y;
                let dx = tx - hx;
                let dy = ty - hy;
                let d = (dx * dx + dy * dy).sqrt();
                let (clamped_x, clamped_y) = if d > COLONIST_WANDER_RADIUS && d > 0.001 {
                    let s = COLONIST_WANDER_RADIUS / d;
                    (hx + dx * s, hy + dy * s)
                } else {
                    (tx, ty)
                };
                let (land_x, land_y) = w.clamp_to_nearest_land(clamped_x, clamped_y);
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_prop_id = None;
                col.target_item_id = None;
                col.order_confirmed = true;
                col.order_wait_timer = 0.0;
                col.target_x = land_x;
                col.target_y = land_y;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target =
                    ((land_x - col.x).powi(2) + (land_y - col.y).powi(2)).sqrt();
            }
            _ => {
                let col = &mut w.colonists[col_idx];
                col.intent = intended;
                col.target_prop_id = if target_id > 0 { Some(target_id) } else { None };
                col.target_item_id = None;
                col.order_confirmed = !requires_leader_relay;
                col.order_wait_timer = 0.0;
                col.target_x = tx;
                col.target_y = ty;
                col.stuck_timer = 0.0;
                col.idle_timer = 0.0;
                col.wp_refresh_timer = 0.0;
                col.last_dist_to_target = ((tx - col.x).powi(2) + (ty - col.y).powi(2)).sqrt();
            }
        }
    });
    0
}
