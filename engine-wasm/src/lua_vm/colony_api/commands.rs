// lua_vm/colony_api/commands.rs — Asignación de órdenes de IA desde Lua hacia colonos:
// implementa `colony.command(...)`, `colony.command_supply(...)` y `colony.try_deliver_carrying(id)`.

#![allow(non_snake_case)]

use std::os::raw::c_int;

use crate::world::{
    tool_compatible_with_intent, BenchKind, BenchState, ColonistIntent, CropStage, FloorItemKind,
    FloorState, StructureState, WallState, COLONIST_WANDER_RADIUS, PLANK_FLOOR_COST, TILE_SIZE,
    WOOD_DOOR_PLANK_COST, WOOD_WALL_COST,
};

use super::super::ffi::{get_str_arg, lua_State, lua_pushboolean, lua_tointegerx, lua_tonumberx};
use super::{
    in_flight_supply_for, with_world, SITE_KIND_BENCH_BUILD, SITE_KIND_BENCH_CRAFT,
    SITE_KIND_FLOOR, SITE_KIND_STRUCTURE, SITE_KIND_WALL,
};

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
            "drink_water" => ColonistIntent::DrinkWater,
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
                    | ColonistIntent::SupplyBuild
                    | ColonistIntent::SupplyBench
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
                let ok = w.walls.get_mut(widx).is_some_and(|wc| {
                    if matches!(
                        wc.state,
                        WallState::WoodBlueprint | WallState::DoorBlueprint
                    ) && wc.reserved_by.is_none()
                        && wc.is_material_ready()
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
                let ok = w.floors.get_mut(flidx).is_some_and(|fc| {
                    if fc.state == FloorState::WoodPlankBlueprint
                        && fc.reserved_by.is_none()
                        && fc.is_material_ready()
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
                    .is_some_and(|b| {
                        let ready = if intended == ColonistIntent::BuildBench {
                            b.is_build_material_ready()
                        } else {
                            b.craft_input_stock >= b.active_recipe.ingredient_cost()
                                && b.craft_input_kind
                                    .is_none_or(|k| b.active_recipe.matches_ingredient(k))
                        };
                        if b.state == wanted_state && b.reserved_by.is_none() && ready {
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
                let ok = w.structures.get_mut(sidx).is_some_and(|sc| {
                    if matches!(
                        sc.state,
                        StructureState::FurnaceBlueprint | StructureState::StatueBlueprint
                    ) && sc.reserved_by.is_none()
                        && sc.is_material_ready()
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
                let ok = w.sapling_plots.get_mut(spidx).is_some_and(|sp| {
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
                let ok = w.farm_plots.get_mut(fidx).is_some_and(|fc| {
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
            ColonistIntent::DrinkWater => {
                let (land_x, land_y) = w.clamp_to_nearest_land(tx, ty);
                let col = &mut w.colonists[col_idx];
                col.intent = ColonistIntent::DrinkWater;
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
            ColonistIntent::Wander => {
                let hx = w.colonists[col_idx].home_x;
                let hy = w.colonists[col_idx].home_y;
                let dx = tx - hx;
                let dy = ty - hy;
                let d = (dx * dx + dy * dy).sqrt();
                let (clamped_x, clamped_y) = if d > COLONIST_WANDER_RADIUS {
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

/// Ordena a un colono recoger un material del suelo (`item_id`) y entregarlo en obra (`SupplyBuild`) o mesa (`SupplyBench`).
pub(super) unsafe extern "C" fn lua_colony_command_supply(L: *mut lua_State) -> c_int {
    let cid = unsafe { lua_tointegerx(L, 1, std::ptr::null_mut()) } as u32;
    let site_kind = unsafe { lua_tointegerx(L, 2, std::ptr::null_mut()) } as u8;
    let site_id = unsafe { lua_tointegerx(L, 3, std::ptr::null_mut()) } as u32;
    let item_id = unsafe { lua_tointegerx(L, 4, std::ptr::null_mut()) } as u32;
    let ix = unsafe { lua_tonumberx(L, 5, std::ptr::null_mut()) } as f32;
    let iy = unsafe { lua_tonumberx(L, 6, std::ptr::null_mut()) } as f32;

    let ok = with_world(|w| {
        let Some(col_idx) = w.colonists.iter().position(|c| c.id == cid) else {
            return false;
        };
        if w.colonists[col_idx].carrying_item.is_some() {
            return false;
        }
        let Some(it_idx) = w
            .floor_items
            .iter()
            .position(|it| it.id == item_id && it.amount > 0 && it.reserved_by.is_none())
        else {
            return false;
        };
        if site_id == 0 {
            return false;
        }

        // Validar que el destino siga existiendo y acepte este material
        let it_kind = w.floor_items[it_idx].kind;
        let valid_target = match site_kind {
            SITE_KIND_WALL => w.walls.get((site_id - 1) as usize).is_some_and(|wc| {
                !wc.is_material_ready()
                    && match wc.state {
                        WallState::WoodBlueprint => it_kind.is_wood(),
                        WallState::DoorBlueprint => {
                            it_kind == FloorItemKind::WoodenDoor || it_kind.is_plank()
                        }
                        _ => false,
                    }
            }),
            SITE_KIND_FLOOR => w.floors.get((site_id - 1) as usize).is_some_and(|fc| {
                fc.state == FloorState::WoodPlankBlueprint
                    && !fc.is_material_ready()
                    && it_kind.is_plank()
            }),
            SITE_KIND_BENCH_BUILD => w.benches.iter().find(|b| b.id == site_id).is_some_and(|b| {
                b.state == BenchState::Blueprint
                    && !b.is_build_material_ready()
                    && match b.kind {
                        BenchKind::Carpenter => it_kind.is_wood(),
                        BenchKind::Mason => it_kind == FloorItemKind::Stone,
                    }
            }),
            SITE_KIND_STRUCTURE => w.structures.get((site_id - 1) as usize).is_some_and(|sc| {
                !sc.is_material_ready()
                    && match sc.state {
                        StructureState::FurnaceBlueprint => it_kind == FloorItemKind::FurnaceItem,
                        StructureState::StatueBlueprint => it_kind == FloorItemKind::StatueItem,
                        _ => false,
                    }
            }),
            SITE_KIND_BENCH_CRAFT => w.benches.iter().find(|b| b.id == site_id).is_some_and(|b| {
                b.state == BenchState::Built
                    && (b.auto_craft || b.queued_orders > 0)
                    && b.craft_input_stock < b.active_recipe.ingredient_cost()
                    && b.active_recipe.matches_ingredient(it_kind)
            }),
            _ => false,
        };
        if !valid_target {
            return false;
        }

        w.release_colonist_reservations(col_idx);
        w.floor_items[it_idx].reserved_by = Some(cid);
        let is_leader = Some(cid) == w.leader_id;
        let col = &mut w.colonists[col_idx];
        col.intent = if site_kind == SITE_KIND_BENCH_CRAFT {
            ColonistIntent::SupplyBench
        } else {
            ColonistIntent::SupplyBuild
        };
        col.target_item_id = Some(item_id);
        match site_kind {
            SITE_KIND_WALL => col.target_wall_tile = Some((site_id - 1) as usize),
            SITE_KIND_FLOOR => col.target_floor_tile = Some((site_id - 1) as usize),
            SITE_KIND_BENCH_BUILD | SITE_KIND_BENCH_CRAFT => col.target_bench_id = Some(site_id),
            SITE_KIND_STRUCTURE => col.target_structure_tile = Some((site_id - 1) as usize),
            _ => {}
        }
        col.target_prop_id = None;
        col.order_confirmed = is_leader;
        col.order_wait_timer = 0.0;
        col.target_x = ix;
        col.target_y = iy;
        col.stuck_timer = 0.0;
        col.idle_timer = 0.0;
        col.wp_refresh_timer = 0.0;
        col.last_dist_to_target = ((ix - col.x).powi(2) + (iy - col.y).powi(2)).sqrt();
        true
    })
    .unwrap_or(false);

    unsafe { lua_pushboolean(L, if ok { 1 } else { 0 }) };
    1
}

/// Si el colono ya lleva materiales útiles en sus manos, intenta redirigirlo a una obra o mesa activa.
pub(super) unsafe extern "C" fn lua_colony_try_deliver_carrying(L: *mut lua_State) -> c_int {
    let cid = unsafe { lua_tointegerx(L, 1, std::ptr::null_mut()) } as u32;

    let ok = with_world(|w| {
        let Some(col_idx) = w.colonists.iter().position(|c| c.id == cid) else {
            return false;
        };
        let Some(kind) = w.colonists[col_idx].carrying_item else {
            return false;
        };
        if w.colonists[col_idx].carry_amount <= 0 {
            return false;
        }
        let cx = w.colonists[col_idx].x;
        let cy = w.colonists[col_idx].y;
        let ts = TILE_SIZE as f32;

        // Elegir mejor destino compatible donde aún falten materiales por entregar
        #[derive(Clone, Copy)]
        enum Target {
            Wall(usize, f32, f32),
            Floor(usize, f32, f32),
            BenchBuild(u32, f32, f32),
            Structure(usize, f32, f32),
            BenchCraft(u32, f32, f32),
        }

        let mut best: Option<(f32, Target)> = None;
        let mut consider = |dist2: f32, tgt: Target| {
            if best.is_none_or(|(bd2, _)| dist2 < bd2) {
                best = Some((dist2, tgt));
            }
        };

        for b in &w.benches {
            if b.state == BenchState::Blueprint
                && !b.is_build_material_ready()
                && match b.kind {
                    BenchKind::Carpenter => kind.is_wood(),
                    BenchKind::Mason => kind == FloorItemKind::Stone,
                }
            {
                let in_flight = in_flight_supply_for(w, SITE_KIND_BENCH_BUILD, b.id);
                let penalty = if b.build_delivered + in_flight >= b.build_required() {
                    100_000.0
                } else {
                    0.0
                };
                let d2 = (b.x - cx).powi(2) + (b.y - cy).powi(2) + penalty;
                consider(d2, Target::BenchBuild(b.id, b.x, b.y));
            } else if b.state == BenchState::Built
                && (b.auto_craft || b.queued_orders > 0)
                && b.active_recipe.matches_ingredient(kind)
                && b.craft_input_stock < b.active_recipe.ingredient_cost()
            {
                let in_flight = in_flight_supply_for(w, SITE_KIND_BENCH_CRAFT, b.id);
                let penalty =
                    if b.craft_input_stock + in_flight >= b.active_recipe.ingredient_cost() {
                        100_000.0
                    } else {
                        0.0
                    };
                let d2 = (b.x - cx).powi(2) + (b.y - cy).powi(2) + penalty;
                consider(d2, Target::BenchCraft(b.id, b.x, b.y));
            }
        }

        for (idx, wc) in w.walls.iter().enumerate() {
            if wc.is_material_ready() {
                continue;
            }
            let fits = match wc.state {
                WallState::WoodBlueprint => kind.is_wood(),
                WallState::DoorBlueprint => {
                    kind == FloorItemKind::WoodenDoor || kind.is_plank()
                }
                _ => false,
            };
            if !fits {
                continue;
            }
            let site_id = (idx + 1) as u32;
            let in_flight = in_flight_supply_for(w, SITE_KIND_WALL, site_id);
            let req = if wc.state == WallState::WoodBlueprint {
                WOOD_WALL_COST
            } else {
                WOOD_DOOR_PLANK_COST
            };
            let penalty = if wc.delivered_materials + in_flight >= req {
                100_000.0
            } else {
                0.0
            };
            let sx = (idx % w.grid_w) as f32 * ts + ts * 0.5;
            let sy = (idx / w.grid_w) as f32 * ts + ts * 0.5;
            consider((sx - cx).powi(2) + (sy - cy).powi(2) + penalty, Target::Wall(idx, sx, sy));
        }

        if kind.is_plank() {
            for (idx, fc) in w.floors.iter().enumerate() {
                if fc.state != FloorState::WoodPlankBlueprint || fc.is_material_ready() {
                    continue;
                }
                let in_flight = in_flight_supply_for(w, SITE_KIND_FLOOR, (idx + 1) as u32);
                let penalty = if fc.delivered_materials + in_flight >= PLANK_FLOOR_COST {
                    100_000.0
                } else {
                    0.0
                };
                let sx = (idx % w.grid_w) as f32 * ts + ts * 0.5;
                let sy = (idx / w.grid_w) as f32 * ts + ts * 0.5;
                consider(
                    (sx - cx).powi(2) + (sy - cy).powi(2) + penalty,
                    Target::Floor(idx, sx, sy),
                );
            }
        }

        if matches!(kind, FloorItemKind::FurnaceItem | FloorItemKind::StatueItem) {
            for (idx, sc) in w.structures.iter().enumerate() {
                if sc.is_material_ready() {
                    continue;
                }
                let fits = match sc.state {
                    StructureState::FurnaceBlueprint => kind == FloorItemKind::FurnaceItem,
                    StructureState::StatueBlueprint => kind == FloorItemKind::StatueItem,
                    _ => false,
                };
                if !fits {
                    continue;
                }
                let sx = (idx % w.grid_w) as f32 * ts + ts * 0.5;
                let sy = (idx / w.grid_w) as f32 * ts + ts * 0.5;
                consider((sx - cx).powi(2) + (sy - cy).powi(2), Target::Structure(idx, sx, sy));
            }
        }

        let Some((_, tgt)) = best else {
            return false;
        };

        w.release_colonist_reservations(col_idx);
        let col = &mut w.colonists[col_idx];
        col.target_prop_id = None;
        col.target_item_id = None;
        col.order_confirmed = true;
        col.order_wait_timer = 0.0;
        col.stuck_timer = 0.0;
        col.idle_timer = 0.0;
        col.wp_refresh_timer = 0.0;

        match tgt {
            Target::Wall(widx, sx, sy) => {
                col.intent = ColonistIntent::SupplyBuild;
                col.target_wall_tile = Some(widx);
                col.target_x = sx;
                col.target_y = sy;
            }
            Target::Floor(flidx, sx, sy) => {
                col.intent = ColonistIntent::SupplyBuild;
                col.target_floor_tile = Some(flidx);
                col.target_x = sx;
                col.target_y = sy;
            }
            Target::BenchBuild(bid, sx, sy) => {
                col.intent = ColonistIntent::SupplyBuild;
                col.target_bench_id = Some(bid);
                col.target_x = sx;
                col.target_y = sy;
            }
            Target::Structure(sidx, sx, sy) => {
                col.intent = ColonistIntent::SupplyBuild;
                col.target_structure_tile = Some(sidx);
                col.target_x = sx;
                col.target_y = sy;
            }
            Target::BenchCraft(bid, sx, sy) => {
                col.intent = ColonistIntent::SupplyBench;
                col.target_bench_id = Some(bid);
                col.target_x = sx;
                col.target_y = sy;
            }
        }
        col.last_dist_to_target = ((col.target_x - col.x).powi(2) + (col.target_y - col.y).powi(2)).sqrt();
        true
    })
    .unwrap_or(false);

    unsafe { lua_pushboolean(L, if ok { 1 } else { 0 }) };
    1
}
