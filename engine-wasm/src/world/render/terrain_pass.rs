// world/render/terrain_pass.rs — Pasada base del terreno y capas del suelo:
// losetas base, transiciones orgánicas, orillas/acantilados, suelos de tablones, almacenes, cultivos y parcelas forestales.

use crate::pixel_art::rgba;

use super::super::types::{CropKind, CropStage, FloorState, TileKind, WallState, TILE_SIZE};
use super::super::World;
use super::primitives::{
    blit_sprite, draw_pixel_text_badge, draw_zone_border, fill_world_rect,
};
use super::RenderView;

/// Dibuja todas las losetas visibles de terreno, bordes costeros, suelos, zonas y cultivos.
pub(super) fn render_terrain_and_zones(world: &mut World, view: &RenderView) {
    let w = view.w;
    let h = view.h;
    let view_l = view.view_l;
    let view_t = view.view_t;
    let zoom = view.zoom;

    for ty in view.min_ty..=view.max_ty {
        for tx in view.min_tx..=view.max_tx {
            let utx = tx as usize;
            let uty = ty as usize;
            let idx = uty * world.grid_w + utx;
            let cell = world.tiles[idx];
            let sprite = match cell.kind {
                TileKind::Sea => &world.atlas.sea[(cell.variant as usize) % world.atlas.sea.len()],
                TileKind::River => {
                    &world.atlas.river[(cell.variant as usize) % world.atlas.river.len()]
                }
                TileKind::Earth => {
                    &world.atlas.earth[(cell.variant as usize) % world.atlas.earth.len()]
                }
                TileKind::Stone => {
                    &world.atlas.stone[(cell.variant as usize) % world.atlas.stone.len()]
                }
            };
            let wx = (tx * TILE_SIZE) as f32;
            let wy = (ty * TILE_SIZE) as f32;
            blit_sprite(&mut world.framebuffer, w, h, sprite, wx, wy, view_l, view_t, zoom);

            // Transición orgánica suave entre variantes distintas de Tierra (arena costera, lodo, césped)
            if cell.kind == TileKind::Earth {
                if (utx + 1) < world.grid_w {
                    let east = world.tiles[uty * world.grid_w + (utx + 1)];
                    if east.kind == TileKind::Earth && east.variant != cell.variant {
                        let ecol = earth_variant_tint(east.variant);
                        for step in 0..8 {
                            let py_off = step as f32 * 8.0 + ((utx * 5 + step * 3) % 4) as f32;
                            let px_off = 61.5 - ((step + uty) % 2) as f32 * 2.0;
                            fill_world_rect(
                                &mut world.framebuffer,
                                w,
                                h,
                                wx + px_off,
                                wy + py_off,
                                2.5,
                                4.0,
                                ecol,
                                view_l,
                                view_t,
                                zoom,
                            );
                        }
                    }
                }
                if (uty + 1) < world.grid_h {
                    let south = world.tiles[(uty + 1) * world.grid_w + utx];
                    if south.kind == TileKind::Earth && south.variant != cell.variant {
                        let scol = earth_variant_tint(south.variant);
                        for step in 0..8 {
                            let px_off = step as f32 * 8.0 + ((uty * 7 + step * 3) % 4) as f32;
                            let py_off = 61.5 - ((step + utx) % 2) as f32 * 2.0;
                            fill_world_rect(
                                &mut world.framebuffer,
                                w,
                                h,
                                wx + px_off,
                                wy + py_off,
                                4.0,
                                2.5,
                                scol,
                                view_l,
                                view_t,
                                zoom,
                            );
                        }
                    }
                }
            }

            if cell.kind.is_land() {
                let north_kind = if uty > 0 {
                    Some(world.tiles[(uty - 1) * world.grid_w + utx].kind)
                } else {
                    None
                };
                let west_kind = if utx > 0 {
                    Some(world.tiles[uty * world.grid_w + (utx - 1)].kind)
                } else {
                    None
                };
                let east_kind = if (utx + 1) < world.grid_w {
                    Some(world.tiles[uty * world.grid_w + (utx + 1)].kind)
                } else {
                    None
                };

                if let Some(nk) = north_kind
                    && nk.is_water()
                {
                    let edge_c = if nk == TileKind::River {
                        rgba(82, 108, 72, 190)
                    } else {
                        rgba(96, 82, 62, 210)
                    };
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy,
                        64.0,
                        4.0,
                        edge_c,
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                if let Some(wk) = west_kind
                    && wk.is_water()
                {
                    let edge_c = if wk == TileKind::River {
                        rgba(82, 108, 72, 190)
                    } else {
                        rgba(96, 82, 62, 210)
                    };
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy,
                        4.0,
                        64.0,
                        edge_c,
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                if let Some(ek) = east_kind
                    && ek.is_water()
                {
                    let edge_c = if ek == TileKind::River {
                        rgba(74, 98, 66, 190)
                    } else {
                        rgba(84, 72, 54, 210)
                    };
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx + 60.0,
                        wy,
                        4.0,
                        64.0,
                        edge_c,
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }

            if cell.kind == TileKind::Stone {
                let n_earth =
                    uty > 0 && world.tiles[(uty - 1) * world.grid_w + utx].kind == TileKind::Earth;
                let w_earth =
                    utx > 0 && world.tiles[uty * world.grid_w + (utx - 1)].kind == TileKind::Earth;
                let e_earth = (utx + 1) < world.grid_w
                    && world.tiles[uty * world.grid_w + (utx + 1)].kind == TileKind::Earth;
                if n_earth {
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy,
                        64.0,
                        3.0,
                        rgba(84, 110, 62, 185),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                if w_earth {
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy,
                        3.0,
                        64.0,
                        rgba(76, 102, 58, 175),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                if e_earth {
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx + 61.0,
                        wy,
                        3.0,
                        64.0,
                        rgba(76, 102, 58, 175),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }

            if cell.kind.is_land() && (uty + 1) < world.grid_h {
                let south = world.tiles[(uty + 1) * world.grid_w + utx];
                if south.kind == TileKind::Sea {
                    let cliff_col = if cell.kind == TileKind::Stone {
                        rgba(54, 60, 64, 255)
                    } else {
                        rgba(58, 42, 30, 255)
                    };
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy + 56.0,
                        64.0,
                        10.0,
                        cliff_col,
                        view_l,
                        view_t,
                        zoom,
                    );
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx + 2.0,
                        wy + 65.0,
                        60.0,
                        2.0,
                        rgba(104, 158, 156, 150),
                        view_l,
                        view_t,
                        zoom,
                    );
                } else if south.kind == TileKind::River {
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy + 58.0,
                        64.0,
                        6.0,
                        rgba(62, 74, 58, 220),
                        view_l,
                        view_t,
                        zoom,
                    );
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx + 2.0,
                        wy + 64.0,
                        60.0,
                        2.0,
                        rgba(128, 206, 222, 150),
                        view_l,
                        view_t,
                        zoom,
                    );
                } else if cell.kind == TileKind::Stone && south.kind == TileKind::Earth {
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy + 59.0,
                        64.0,
                        6.0,
                        rgba(48, 54, 58, 230),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }

            // Suelo de tablones de madera con zócalo de roble en bordes expuestos
            let floor_cell = world.floors[idx];
            match floor_cell.state {
                FloorState::WoodPlank => {
                    blit_sprite(
                        &mut world.framebuffer,
                        w,
                        h,
                        &world.atlas.wood_floor,
                        wx,
                        wy,
                        view_l,
                        view_t,
                        zoom,
                    );
                    let is_covered = |nx: usize, ny: usize| -> bool {
                        let nidx = ny * world.grid_w + nx;
                        world.floors[nidx].state == FloorState::WoodPlank
                            || matches!(
                                world.walls[nidx].state,
                                WallState::WoodWall | WallState::WoodDoor
                            )
                    };
                    let fn_n = uty > 0 && is_covered(utx, uty - 1);
                    let fn_s = (uty + 1) < world.grid_h && is_covered(utx, uty + 1);
                    let fn_w = utx > 0 && is_covered(utx - 1, uty);
                    let fn_e = (utx + 1) < world.grid_w && is_covered(utx + 1, uty);
                    draw_zone_border(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx,
                        wy,
                        2.0,
                        rgba(66, 42, 24, 225),
                        fn_n,
                        fn_s,
                        fn_w,
                        fn_e,
                        view_l,
                        view_t,
                        zoom,
                    );
                    if world.selected_floor_tile == Some(idx) {
                        draw_zone_border(
                            &mut world.framebuffer,
                            w,
                            h,
                            wx,
                            wy,
                            2.0,
                            rgba(242, 214, 102, 235),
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
                FloorState::WoodPlankBlueprint => {
                    blit_sprite(
                        &mut world.framebuffer,
                        w,
                        h,
                        &world.atlas.wood_floor_blueprint,
                        wx,
                        wy,
                        view_l,
                        view_t,
                        zoom,
                    );
                    if floor_cell.delivered_materials > 0 {
                        let mat_txt = format!(
                            "{}/{}",
                            floor_cell.delivered_materials,
                            floor_cell.required_materials()
                        );
                        draw_pixel_text_badge(
                            &mut world.framebuffer,
                            w,
                            h,
                            wx + 18.0,
                            wy + 40.0,
                            &mat_txt,
                            rgba(246, 224, 148, 255),
                            rgba(14, 18, 18, 210),
                            view_l,
                            view_t,
                            zoom,
                        );
                    }
                    if floor_cell.delivered_materials > 0 {
                        let mat_txt = format!(
                            "{}/{}",
                            floor_cell.delivered_materials,
                            floor_cell.required_materials()
                        );
                        draw_pixel_text_badge(
                            &mut world.framebuffer,
                            w,
                            h,
                            wx + 18.0,
                            wy + 40.0,
                            &mat_txt,
                            rgba(246, 224, 148, 255),
                            rgba(14, 18, 18, 210),
                            view_l,
                            view_t,
                            zoom,
                        );
                    }
                    if floor_cell.progress > 0.02 {
                        let pct = (floor_cell.progress / 1.05).clamp(0.0, 1.0);
                        fill_world_rect(
                            &mut world.framebuffer,
                            w,
                            h,
                            wx + 14.0,
                            wy + 52.0,
                            36.0,
                            4.0,
                            rgba(16, 20, 20, 210),
                            view_l,
                            view_t,
                            zoom,
                        );
                        fill_world_rect(
                            &mut world.framebuffer,
                            w,
                            h,
                            wx + 15.0,
                            wy + 53.0,
                            34.0 * pct,
                            2.0,
                            rgba(229, 184, 105, 255),
                            view_l,
                            view_t,
                            zoom,
                        );
                    }
                    if world.selected_floor_tile == Some(idx) {
                        draw_zone_border(
                            &mut world.framebuffer,
                            w,
                            h,
                            wx,
                            wy,
                            2.0,
                            rgba(242, 214, 102, 235),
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
                FloorState::None => {}
            }

            // Zona de Almacenamiento estilo RimWorld
            if world.storage_zones[idx] {
                fill_world_rect(
                    &mut world.framebuffer,
                    w,
                    h,
                    wx + 2.0,
                    wy + 2.0,
                    60.0,
                    60.0,
                    rgba(218, 168, 72, 46),
                    view_l,
                    view_t,
                    zoom,
                );
                let zn = uty > 0 && world.storage_zones[(uty - 1) * world.grid_w + utx];
                let zs =
                    (uty + 1) < world.grid_h && world.storage_zones[(uty + 1) * world.grid_w + utx];
                let zw = utx > 0 && world.storage_zones[uty * world.grid_w + (utx - 1)];
                let ze =
                    (utx + 1) < world.grid_w && world.storage_zones[uty * world.grid_w + (utx + 1)];
                draw_zone_border(
                    &mut world.framebuffer,
                    w,
                    h,
                    wx,
                    wy,
                    2.5,
                    rgba(236, 188, 86, 205),
                    zn,
                    zs,
                    zw,
                    ze,
                    view_l,
                    view_t,
                    zoom,
                );
            }

            // Zona de Cultivo (Tierra labrada + Papas / Zanahorias + borde unificado)
            let fp = world.farm_plots[idx];
            if fp.active {
                blit_sprite(
                    &mut world.framebuffer,
                    w,
                    h,
                    &world.atlas.tilled_soil,
                    wx,
                    wy,
                    view_l,
                    view_t,
                    zoom,
                );
                if fp.stage != CropStage::Untilled {
                    let st_idx = match fp.stage {
                        CropStage::Planted => 0,
                        CropStage::Growing => 1,
                        _ => 2,
                    };
                    let crop_sp = match fp.crop {
                        CropKind::Potato => &world.atlas.crop_potato[st_idx],
                        CropKind::Carrot => &world.atlas.crop_carrot[st_idx],
                    };
                    blit_sprite(
                        &mut world.framebuffer,
                        w,
                        h,
                        crop_sp,
                        wx,
                        wy,
                        view_l,
                        view_t,
                        zoom,
                    );
                }
                let border_col = if world.selected_farm_tile == Some(idx) {
                    rgba(242, 214, 102, 235)
                } else if fp.crop == CropKind::Potato {
                    rgba(146, 198, 92, 180)
                } else {
                    rgba(232, 146, 68, 190)
                };
                let fn_n = uty > 0 && world.farm_plots[(uty - 1) * world.grid_w + utx].active;
                let fn_s = (uty + 1) < world.grid_h
                    && world.farm_plots[(uty + 1) * world.grid_w + utx].active;
                let fn_w = utx > 0 && world.farm_plots[uty * world.grid_w + (utx - 1)].active;
                let fn_e = (utx + 1) < world.grid_w
                    && world.farm_plots[uty * world.grid_w + (utx + 1)].active;
                draw_zone_border(
                    &mut world.framebuffer,
                    w,
                    h,
                    wx,
                    wy,
                    2.0,
                    border_col,
                    fn_n,
                    fn_s,
                    fn_w,
                    fn_e,
                    view_l,
                    view_t,
                    zoom,
                );
            }

            // Parcela persistente de siembra forestal (mantiene borde continuo tras crecer el árbol)
            let sp_cell = world.sapling_plots[idx];
            if sp_cell.active {
                let has_tree = world.has_tree_on_tile(utx, uty);
                fill_world_rect(
                    &mut world.framebuffer,
                    w,
                    h,
                    wx + 4.0,
                    wy + 4.0,
                    56.0,
                    56.0,
                    rgba(98, 168, 86, 36),
                    view_l,
                    view_t,
                    zoom,
                );
                let sn = uty > 0 && world.sapling_plots[(uty - 1) * world.grid_w + utx].active;
                let ss = (uty + 1) < world.grid_h
                    && world.sapling_plots[(uty + 1) * world.grid_w + utx].active;
                let sw = utx > 0 && world.sapling_plots[uty * world.grid_w + (utx - 1)].active;
                let se = (utx + 1) < world.grid_w
                    && world.sapling_plots[uty * world.grid_w + (utx + 1)].active;
                draw_zone_border(
                    &mut world.framebuffer,
                    w,
                    h,
                    wx,
                    wy,
                    2.0,
                    rgba(128, 206, 102, 195),
                    sn,
                    ss,
                    sw,
                    se,
                    view_l,
                    view_t,
                    zoom,
                );
                if !sp_cell.planted && !has_tree {
                    fill_world_rect(
                        &mut world.framebuffer,
                        w,
                        h,
                        wx + 29.0,
                        wy + 29.0,
                        6.0,
                        6.0,
                        rgba(164, 224, 128, 185),
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }
        }
    }
}

fn earth_variant_tint(variant: u8) -> [u8; 4] {
    match variant % 5 {
        0 => rgba(92, 130, 62, 76),
        1 => rgba(74, 102, 54, 76),
        2 => rgba(68, 52, 40, 82),
        3 => rgba(124, 92, 64, 78),
        _ => rgba(208, 182, 130, 96),
    }
}
