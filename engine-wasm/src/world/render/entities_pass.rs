// world/render/entities_pass.rs — Ordenación por profundidad Y y renderizado de entidades 2.5D:
// props naturales, ítems del suelo, colonos con corona y barras, paredes/puertas conectadas, talleres, hornos, estatuas y brotes.

use crate::pixel_art::{rgba, ColonistAnim};

use super::super::types::{
    BenchKind, BenchState, ColonistIntent, FloorItemKind, PropKind, StructureState, WallState,
    TILE_SIZE,
};
use super::super::World;
use super::primitives::{
    blit_sprite, draw_leader_crown, draw_pixel_number_badge, draw_pixel_text_badge,
    draw_selection_ring, draw_zone_border, fill_world_rect,
};
use super::RenderView;

/// Recopila las entidades visibles en `world.draw_list_scratch` y las ordena por profundidad Y.
pub(super) fn build_and_sort_draw_list(world: &mut World, view: &RenderView) {
    let view_l = view.view_l;
    let view_r = view.view_r;
    let view_t = view.view_t;
    let view_b = view.view_b;

    // 0=Prop, 1=FloorItem, 2=Colonist, 3=Wall/Door, 4=Bench, 5=Structure, 6=PlantedSapling
    world.draw_list_scratch.clear();
    for (idx, prop) in world.props.iter().enumerate() {
        if prop.x >= view_l - 80.0
            && prop.x <= view_r + 80.0
            && prop.y >= view_t - 80.0
            && prop.y <= view_b + 80.0
        {
            world.draw_list_scratch.push((prop.y, 0, idx));
        }
    }
    for (idx, item) in world.floor_items.iter().enumerate() {
        if item.x >= view_l - 64.0
            && item.x <= view_r + 64.0
            && item.y >= view_t - 64.0
            && item.y <= view_b + 64.0
        {
            world.draw_list_scratch.push((item.y, 1, idx));
        }
    }
    for (idx, col) in world.colonists.iter().enumerate() {
        if col.x >= view_l - 64.0
            && col.x <= view_r + 64.0
            && col.y >= view_t - 64.0
            && col.y <= view_b + 64.0
        {
            world.draw_list_scratch.push((col.y, 2, idx));
        }
    }
    for (idx, bench) in world.benches.iter().enumerate() {
        if bench.x >= view_l - 72.0
            && bench.x <= view_r + 72.0
            && bench.y >= view_t - 72.0
            && bench.y <= view_b + 72.0
        {
            let y_sort = if bench.state == BenchState::Blueprint {
                (bench.gy as f32 + 0.08) * TILE_SIZE as f32
            } else {
                bench.y + 20.0
            };
            world.draw_list_scratch.push((y_sort, 4, idx));
        }
    }
    for ty in view.min_ty..=view.max_ty {
        for tx in view.min_tx..=view.max_tx {
            let widx = (ty as usize) * world.grid_w + (tx as usize);
            match world.walls[widx].state {
                WallState::WoodBlueprint | WallState::DoorBlueprint => {
                    let wy_sort = (ty as f32 + 0.04) * TILE_SIZE as f32;
                    world.draw_list_scratch.push((wy_sort, 3, widx));
                }
                WallState::WoodWall | WallState::WoodDoor => {
                    let wy_sort = (ty as f32 + 0.88) * TILE_SIZE as f32;
                    world.draw_list_scratch.push((wy_sort, 3, widx));
                }
                WallState::None => {}
            }
            match world.structures[widx].state {
                StructureState::FurnaceBlueprint | StructureState::StatueBlueprint => {
                    let sy_sort = (ty as f32 + 0.08) * TILE_SIZE as f32;
                    world.draw_list_scratch.push((sy_sort, 5, widx));
                }
                StructureState::Furnace | StructureState::Statue => {
                    let sy_sort = (ty as f32 + 0.84) * TILE_SIZE as f32;
                    world.draw_list_scratch.push((sy_sort, 5, widx));
                }
                StructureState::None => {}
            }
            let sp_cell = world.sapling_plots[widx];
            if sp_cell.active && sp_cell.planted {
                let sy_sort = (ty as f32 + 0.72) * TILE_SIZE as f32;
                world.draw_list_scratch.push((sy_sort, 6, widx));
            }
        }
    }
    world
        .draw_list_scratch
        .sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
}

/// Dibuja todas las entidades de `world.draw_list_scratch` en orden de profundidad Y.
pub(super) fn render_sorted_entities(world: &mut World, view: &RenderView) {
    let w = view.w;
    let h = view.h;
    let view_l = view.view_l;
    let view_t = view.view_t;
    let zoom = view.zoom;
    let refuge_frame = ((world.sim_time * 5.0) as usize) % 2;

    let draw_len = world.draw_list_scratch.len();
    for di in 0..draw_len {
        let (_, kind, idx) = world.draw_list_scratch[di];
        match kind {
            0 => {
                let prop = &world.props[idx];
                let sway = if prop.kind == PropKind::Tree || prop.kind == PropKind::Shrub {
                    ((world.sim_time * 1.8 + prop.sway_phase).sin() * 1.3).round()
                } else {
                    0.0
                };
                let sp = match prop.kind {
                    PropKind::Tree => {
                        &world.atlas.trees[(prop.subtype as usize) % world.atlas.trees.len()]
                    }
                    PropKind::Refuge => &world.atlas.refuge[refuge_frame],
                    PropKind::Shrub => {
                        &world.atlas.shrubs[(prop.subtype as usize) % world.atlas.shrubs.len()]
                    }
                    PropKind::Resource => {
                        &world.atlas.resources[(prop.subtype as usize) % world.atlas.resources.len()]
                    }
                    PropKind::OreVein => {
                        &world.atlas.ores[(prop.subtype as usize) % world.atlas.ores.len()]
                    }
                };
                let ox = prop.x - (sp.w as f32 * 0.5) + sway;
                let oy = prop.y - (sp.h as f32 * 0.84);
                blit_sprite(&mut world.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);

                if prop.designated {
                    let mark_col = match prop.kind {
                        PropKind::Tree => rgba(242, 162, 64, 240),
                        PropKind::Shrub => rgba(154, 214, 92, 240),
                        _ => rgba(112, 212, 238, 240),
                    };
                    let bx = prop.x - 16.0;
                    let by = prop.y - 30.0;
                    fill_world_rect(&mut world.framebuffer, w, h, bx, by, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, bx, by, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, bx + 25.0, by, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, bx + 30.0, by, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, bx, by + 28.0, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, bx, by + 23.0, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, bx + 25.0, by + 28.0, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, bx + 30.0, by + 23.0, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, prop.x - 3.0, by - 6.0, 6.0, 4.0, mark_col, view_l, view_t, zoom);
                }

                if world.selected_prop_id == Some(prop.id) {
                    draw_selection_ring(
                        &mut world.framebuffer,
                        w,
                        h,
                        prop.x,
                        prop.y,
                        18.0,
                        rgba(242, 198, 92, 240),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }
            1 => {
                let item = &world.floor_items[idx];
                let sp = match item.kind {
                    FloorItemKind::Wood => &world.atlas.wood_items[0],
                    FloorItemKind::WoodPine => &world.atlas.wood_items[1],
                    FloorItemKind::WoodWillow => &world.atlas.wood_items[2],
                    FloorItemKind::WoodPalm => &world.atlas.wood_items[3],
                    FloorItemKind::Sticks => &world.atlas.stick_item,
                    FloorItemKind::Stone => &world.atlas.resources[1],
                    FloorItemKind::Berries => &world.atlas.resources[2],
                    FloorItemKind::Shovel => &world.atlas.tools[0],
                    FloorItemKind::Pickaxe => &world.atlas.tools[1],
                    FloorItemKind::Sword => &world.atlas.tools[2],
                    FloorItemKind::Axe => &world.atlas.tools[3],
                    FloorItemKind::Hoe => &world.atlas.tools[4],
                    FloorItemKind::Potato => &world.atlas.crop_items[0],
                    FloorItemKind::Carrot => &world.atlas.crop_items[1],
                    FloorItemKind::Plank => &world.atlas.plank_item,
                    FloorItemKind::WoodenCup => &world.atlas.cup_item,
                    FloorItemKind::WoodenBucket => &world.atlas.bucket_item,
                    FloorItemKind::WoodenDoor => &world.atlas.door_item,
                    FloorItemKind::WoodenBarrel => &world.atlas.barrel_item,
                    FloorItemKind::PotatoSeed => &world.atlas.seed_items[0],
                    FloorItemKind::CarrotSeed => &world.atlas.seed_items[1],
                    FloorItemKind::Coal => &world.atlas.coal_item,
                    FloorItemKind::Chisel => &world.atlas.tools[5],
                    FloorItemKind::StoneBrick => &world.atlas.stone_brick_item,
                    FloorItemKind::FurnaceItem => &world.atlas.furnace_item,
                    FloorItemKind::StatueItem => &world.atlas.statue_item,
                    FloorItemKind::TreeSapling => &world.atlas.tree_sapling_item,
                };
                let ox = item.x - 24.0;
                let oy = item.y - 36.0;
                blit_sprite(&mut world.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);
                let num_fg = if world.selected_item_id == Some(item.id) {
                    rgba(252, 224, 118, 255)
                } else {
                    rgba(250, 244, 224, 255)
                };
                draw_pixel_number_badge(
                    &mut world.framebuffer,
                    w,
                    h,
                    item.x + 3.0,
                    item.y - 3.0,
                    item.amount,
                    num_fg,
                    rgba(14, 18, 18, 215),
                    view_l,
                    view_t,
                    zoom,
                );
                if world.selected_item_id == Some(item.id) {
                    draw_selection_ring(
                        &mut world.framebuffer,
                        w,
                        h,
                        item.x,
                        item.y,
                        13.0,
                        rgba(235, 192, 88, 240),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }
            2 => {
                let (cx, cy, cid, canim, wprog, morale, is_leader, awaiting_order, relaying) = {
                    let col = &world.colonists[idx];
                    (
                        col.x,
                        col.y,
                        col.id,
                        col.anim,
                        col.work_progress,
                        col.morale_bonus,
                        Some(col.id) == world.leader_id,
                        !col.order_confirmed,
                        col.intent == ColonistIntent::RelayOrder,
                    )
                };
                if morale > 0.04 {
                    draw_selection_ring(
                        &mut world.framebuffer,
                        w,
                        h,
                        cx,
                        cy + 2.0,
                        12.0,
                        rgba(242, 202, 92, 110),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                if is_leader {
                    let ring_col = if relaying {
                        rgba(252, 214, 96, 220)
                    } else {
                        rgba(229, 184, 105, 165)
                    };
                    draw_selection_ring(
                        &mut world.framebuffer,
                        w,
                        h,
                        cx,
                        cy + 2.0,
                        13.5,
                        ring_col,
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                if world.selected_colonist_id == Some(cid) {
                    draw_selection_ring(
                        &mut world.framebuffer,
                        w,
                        h,
                        cx,
                        cy + 2.0,
                        15.0,
                        rgba(132, 224, 152, 245),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                let ox = cx - 24.0;
                let oy = cy - 40.0;
                let sp = world.colonists[idx].get_or_build_sprite();
                blit_sprite(&mut world.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);

                if is_leader && canim != ColonistAnim::Sleep {
                    draw_leader_crown(&mut world.framebuffer, w, h, cx, cy - 30.0, view_l, view_t, zoom);
                } else if awaiting_order && canim != ColonistAnim::Sleep {
                    fill_world_rect(&mut world.framebuffer, w, h, cx - 2.5, cy - 32.0, 5.0, 4.0, rgba(242, 192, 82, 220), view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, cx - 1.5, cy - 31.0, 3.0, 2.0, rgba(255, 242, 192, 240), view_l, view_t, zoom);
                }

                if canim == ColonistAnim::Work && wprog > 0.02 {
                    let pct = (wprog / 1.8).clamp(0.0, 1.0);
                    fill_world_rect(&mut world.framebuffer, w, h, cx - 9.0, cy - 43.0, 18.0, 3.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                    fill_world_rect(&mut world.framebuffer, w, h, cx - 8.0, cy - 42.0, 16.0 * pct, 1.5, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                }
            }
            3 => {
                let wc = world.walls[idx];
                let gx_u = idx % world.grid_w;
                let gy_u = idx / world.grid_w;
                let wx = gx_u as f32 * TILE_SIZE as f32;
                let wy = gy_u as f32 * TILE_SIZE as f32;
                let center_x = wx + 32.0;
                let center_y = wy + 32.0;
                match wc.state {
                    WallState::WoodWall => {
                        let mask = world.wall_connection_mask(gx_u, gy_u, false);
                        let sp = &world.atlas.wall_wood[(mask as usize) % 16];
                        blit_sprite(&mut world.framebuffer, w, h, sp, wx, wy, view_l, view_t, zoom);
                    }
                    WallState::WoodBlueprint => {
                        let mask = world.wall_connection_mask(gx_u, gy_u, true);
                        let sp = &world.atlas.wall_blueprint[(mask as usize) % 16];
                        blit_sprite(&mut world.framebuffer, w, h, sp, wx, wy, view_l, view_t, zoom);
                        if wc.delivered_materials > 0 {
                            let mat_txt = format!("{}/{}", wc.delivered_materials, wc.required_materials());
                            draw_pixel_text_badge(&mut world.framebuffer, w, h, wx + 20.0, wy + 46.0, &mat_txt, rgba(246, 224, 148, 255), rgba(14, 18, 18, 210), view_l, view_t, zoom);
                        }
                        if wc.progress > 0.02 {
                            let pct = (wc.progress / 1.35).clamp(0.0, 1.0);
                            fill_world_rect(&mut world.framebuffer, w, h, wx + 14.0, wy + 8.0, 36.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                            fill_world_rect(&mut world.framebuffer, w, h, wx + 15.0, wy + 9.0, 34.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                        }
                    }
                    WallState::DoorBlueprint => {
                        blit_sprite(&mut world.framebuffer, w, h, &world.atlas.door_blueprint, wx, wy, view_l, view_t, zoom);
                        if wc.delivered_door || wc.delivered_materials > 0 {
                            let mat_txt = if wc.delivered_door {
                                "1/1".to_string()
                            } else {
                                format!("{}/{}", wc.delivered_materials, wc.required_materials())
                            };
                            draw_pixel_text_badge(&mut world.framebuffer, w, h, wx + 20.0, wy + 46.0, &mat_txt, rgba(246, 224, 148, 255), rgba(14, 18, 18, 210), view_l, view_t, zoom);
                        }
                        if wc.progress > 0.02 {
                            let pct = (wc.progress / 1.35).clamp(0.0, 1.0);
                            fill_world_rect(&mut world.framebuffer, w, h, wx + 14.0, wy + 8.0, 36.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                            fill_world_rect(&mut world.framebuffer, w, h, wx + 15.0, wy + 9.0, 34.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                        }
                    }
                    WallState::WoodDoor => {
                        let mask = world.wall_connection_mask(gx_u, gy_u, false);
                        let vertical = (mask & (1 | 4)) != 0 && (mask & (2 | 8)) == 0;
                        let is_open = world.colonists.iter().any(|c| {
                            (c.x - center_x).powi(2) + (c.y - center_y).powi(2) <= 44.0 * 44.0
                        });
                        let sp = match (vertical, is_open) {
                            (false, false) => &world.atlas.wood_door_h,
                            (false, true) => &world.atlas.wood_door_open_h,
                            (true, false) => &world.atlas.wood_door_v,
                            (true, true) => &world.atlas.wood_door_open_v,
                        };
                        blit_sprite(&mut world.framebuffer, w, h, sp, wx, wy, view_l, view_t, zoom);
                    }
                    WallState::None => {}
                }
                if world.selected_wall_tile == Some(idx) {
                    draw_zone_border(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy,
                        2.0,
                        rgba(242, 214, 102, 240),
                        false,
                        false,
                        false,
                        false,
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }
            4 => {
                let bench = &world.benches[idx];
                let bx = bench.gx as f32 * TILE_SIZE as f32;
                let by = bench.gy as f32 * TILE_SIZE as f32;
                let rot_idx = (bench.rotation as usize % 4)
                    + if bench.state == BenchState::Built { 4 } else { 0 };
                let sp = match bench.kind {
                    BenchKind::Carpenter => &world.atlas.carpenter_bench_rot[rot_idx],
                    BenchKind::Mason => &world.atlas.mason_bench_rot[rot_idx],
                };
                blit_sprite(&mut world.framebuffer, w, h, sp, bx, by, view_l, view_t, zoom);

                if world.selected_bench_id == Some(bench.id) {
                    draw_selection_ring(
                        &mut world.framebuffer,
                        w,
                        h,
                        bench.x,
                        bench.y + 12.0,
                        22.0,
                        rgba(229, 184, 105, 245),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                if bench.state == BenchState::Blueprint {
                    if bench.build_delivered > 0 {
                        let mat_txt = format!("{}/{}", bench.build_delivered, bench.build_required());
                        draw_pixel_text_badge(&mut world.framebuffer, w, h, bx + 18.0, by + 48.0, &mat_txt, rgba(246, 224, 148, 255), rgba(14, 18, 18, 210), view_l, view_t, zoom);
                    }
                    if bench.build_progress > 0.02 {
                        let pct = (bench.build_progress / 1.5).clamp(0.0, 1.0);
                        fill_world_rect(&mut world.framebuffer, w, h, bx + 12.0, by + 6.0, 40.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut world.framebuffer, w, h, bx + 13.0, by + 7.0, 38.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                    }
                } else if bench.state == BenchState::Built {
                    if bench.craft_input_stock > 0 {
                        let stock_txt = format!("{}/{}", bench.craft_input_stock, bench.active_recipe.ingredient_cost());
                        draw_pixel_text_badge(&mut world.framebuffer, w, h, bx + 18.0, by + 48.0, &stock_txt, rgba(168, 226, 152, 255), rgba(14, 18, 18, 210), view_l, view_t, zoom);
                    }
                    if bench.craft_progress > 0.02 {
                        let pct = (bench.craft_progress / bench.active_recipe.work_time()).clamp(0.0, 1.0);
                        fill_world_rect(&mut world.framebuffer, w, h, bx + 12.0, by + 6.0, 40.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut world.framebuffer, w, h, bx + 13.0, by + 7.0, 38.0 * pct, 2.0, rgba(139, 194, 122, 255), view_l, view_t, zoom);
                    }
                }
            }
            5 => {
                let sc = world.structures[idx];
                let gx_u = idx % world.grid_w;
                let gy_u = idx / world.grid_w;
                let sx = gx_u as f32 * TILE_SIZE as f32;
                let sy = gy_u as f32 * TILE_SIZE as f32;
                let f_frame = 1 + ((world.sim_time * 5.0) as usize % 2);
                let sp = match sc.state {
                    StructureState::FurnaceBlueprint => &world.atlas.furnace[0],
                    StructureState::Furnace => &world.atlas.furnace[f_frame],
                    StructureState::StatueBlueprint => &world.atlas.statue[0],
                    StructureState::Statue => &world.atlas.statue[1],
                    StructureState::None => continue,
                };
                blit_sprite(&mut world.framebuffer, w, h, sp, sx, sy, view_l, view_t, zoom);
                if matches!(
                    sc.state,
                    StructureState::FurnaceBlueprint | StructureState::StatueBlueprint
                ) {
                    if sc.delivered_materials > 0 {
                        let mat_txt = format!("{}/1", sc.delivered_materials);
                        draw_pixel_text_badge(&mut world.framebuffer, w, h, sx + 22.0, sy + 48.0, &mat_txt, rgba(246, 224, 148, 255), rgba(14, 18, 18, 210), view_l, view_t, zoom);
                    }
                    if sc.progress > 0.02 {
                        let pct = (sc.progress / 1.35).clamp(0.0, 1.0);
                        fill_world_rect(&mut world.framebuffer, w, h, sx + 12.0, sy + 6.0, 40.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut world.framebuffer, w, h, sx + 13.0, sy + 7.0, 38.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                    }
                }
                if world.selected_structure_tile == Some(idx) {
                    draw_selection_ring(
                        &mut world.framebuffer,
                        w,
                        h,
                        sx + 32.0,
                        sy + 42.0,
                        20.0,
                        rgba(242, 214, 102, 240),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }
            _ => {
                let sp_cell = world.sapling_plots[idx];
                if !sp_cell.active || !sp_cell.planted {
                    continue;
                }
                let gx_u = idx % world.grid_w;
                let gy_u = idx / world.grid_w;
                let sx = gx_u as f32 * TILE_SIZE as f32;
                let sy = gy_u as f32 * TILE_SIZE as f32;
                let sp_idx = (sp_cell.species as usize) % world.atlas.trees_small.len();
                let sway = ((world.sim_time * 2.1 + idx as f32).sin() * 1.1).round();
                let sprite = if sp_cell.stage == 0 {
                    &world.atlas.trees_small[sp_idx]
                } else {
                    &world.atlas.trees_medium[sp_idx]
                };
                blit_sprite(&mut world.framebuffer, w, h, sprite, sx + sway, sy, view_l, view_t, zoom);
            }
        }
    }
}
