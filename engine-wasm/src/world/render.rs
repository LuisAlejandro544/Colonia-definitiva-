// world/render.rs — Renderizador por software 2.5D en Vista Centinela con punto fijo 16.16,
// ordenamiento por profundidad Y, suelo de tablones, puertas que se abren al pasar y mesas del carpintero.

use crate::pixel_art::{rgba, ColonistAnim, Sprite};

use super::types::{
    BenchKind, BenchState, CropKind, CropStage, FloorItemKind, FloorState, PropKind,
    StructureState, TileKind, WallState, TILE_SIZE,
};
use super::World;

impl World {
    pub fn render_to_buffer(&mut self) {
        let w = self.fb_w;
        let h = self.fb_h;
        for px in self.framebuffer.chunks_exact_mut(4) {
            px[0] = 18;
            px[1] = 44;
            px[2] = 54;
            px[3] = 255;
        }

        let zoom = self.zoom.clamp(0.65, 2.2);
        let half_w = (w as f32 * 0.5) / zoom;
        let half_h = (h as f32 * 0.5) / zoom;
        let view_l = self.cam_x - half_w;
        let view_t = self.cam_y - half_h;
        let view_r = self.cam_x + half_w;
        let view_b = self.cam_y + half_h;

        let min_tx = ((view_l / TILE_SIZE as f32).floor() as i32 - 1).max(0);
        let max_tx = ((view_r / TILE_SIZE as f32).ceil() as i32 + 1).min(self.grid_w as i32 - 1);
        let min_ty = ((view_t / TILE_SIZE as f32).floor() as i32 - 1).max(0);
        let max_ty = ((view_b / TILE_SIZE as f32).ceil() as i32 + 1).min(self.grid_h as i32 - 1);

        let refuge_frame = ((self.sim_time * 5.0) as usize) % 2;

        // 1. Terreno base, suelo de tablones, zonas de almacenamiento y parcelas de cultivo
        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let utx = tx as usize;
                let uty = ty as usize;
                let idx = uty * self.grid_w + utx;
                let cell = self.tiles[idx];
                let sprite = match cell.kind {
                    TileKind::Sea => &self.atlas.sea[(cell.variant as usize) % self.atlas.sea.len()],
                    TileKind::Earth => &self.atlas.earth[(cell.variant as usize) % self.atlas.earth.len()],
                    TileKind::Stone => &self.atlas.stone[(cell.variant as usize) % self.atlas.stone.len()],
                };
                let wx = (tx * TILE_SIZE) as f32;
                let wy = (ty * TILE_SIZE) as f32;
                blit_sprite(&mut self.framebuffer, w, h, sprite, wx, wy, view_l, view_t, zoom);

                // Transición orgánica suave entre variantes distintas de Tierra (arena costera, lodo, césped)
                if cell.kind == TileKind::Earth {
                    if (utx + 1) < self.grid_w {
                        let east = self.tiles[uty * self.grid_w + (utx + 1)];
                        if east.kind == TileKind::Earth && east.variant != cell.variant {
                            let ecol = earth_variant_tint(east.variant);
                            for step in 0..8 {
                                let py_off = step as f32 * 8.0 + ((utx * 5 + step * 3) % 4) as f32;
                                let px_off = 61.5 - ((step + uty) % 2) as f32 * 2.0;
                                fill_world_rect(&mut self.framebuffer, w, h, wx + px_off, wy + py_off, 2.5, 4.0, ecol, view_l, view_t, zoom);
                            }
                        }
                    }
                    if (uty + 1) < self.grid_h {
                        let south = self.tiles[(uty + 1) * self.grid_w + utx];
                        if south.kind == TileKind::Earth && south.variant != cell.variant {
                            let scol = earth_variant_tint(south.variant);
                            for step in 0..8 {
                                let px_off = step as f32 * 8.0 + ((uty * 7 + step * 3) % 4) as f32;
                                let py_off = 61.5 - ((step + utx) % 2) as f32 * 2.0;
                                fill_world_rect(&mut self.framebuffer, w, h, wx + px_off, wy + py_off, 4.0, 2.5, scol, view_l, view_t, zoom);
                            }
                        }
                    }
                }

                if cell.kind != TileKind::Sea {
                    let north_sea =
                        uty > 0 && self.tiles[(uty - 1) * self.grid_w + utx].kind == TileKind::Sea;
                    let west_sea =
                        utx > 0 && self.tiles[uty * self.grid_w + (utx - 1)].kind == TileKind::Sea;
                    let east_sea = (utx + 1) < self.grid_w
                        && self.tiles[uty * self.grid_w + (utx + 1)].kind == TileKind::Sea;

                    if north_sea {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy, 64.0, 4.0, rgba(96, 82, 62, 210), view_l, view_t, zoom);
                    }
                    if west_sea {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy, 4.0, 64.0, rgba(96, 82, 62, 210), view_l, view_t, zoom);
                    }
                    if east_sea {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 60.0, wy, 4.0, 64.0, rgba(84, 72, 54, 210), view_l, view_t, zoom);
                    }
                }

                if cell.kind == TileKind::Stone {
                    let n_earth = uty > 0
                        && self.tiles[(uty - 1) * self.grid_w + utx].kind == TileKind::Earth;
                    let w_earth = utx > 0
                        && self.tiles[uty * self.grid_w + (utx - 1)].kind == TileKind::Earth;
                    let e_earth = (utx + 1) < self.grid_w
                        && self.tiles[uty * self.grid_w + (utx + 1)].kind == TileKind::Earth;
                    if n_earth {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy, 64.0, 3.0, rgba(84, 110, 62, 185), view_l, view_t, zoom);
                    }
                    if w_earth {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy, 3.0, 64.0, rgba(76, 102, 58, 175), view_l, view_t, zoom);
                    }
                    if e_earth {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 61.0, wy, 3.0, 64.0, rgba(76, 102, 58, 175), view_l, view_t, zoom);
                    }
                }

                if cell.kind != TileKind::Sea && (uty + 1) < self.grid_h {
                    let south = self.tiles[(uty + 1) * self.grid_w + utx];
                    if south.kind == TileKind::Sea {
                        let cliff_col = if cell.kind == TileKind::Stone {
                            rgba(54, 60, 64, 255)
                        } else {
                            rgba(58, 42, 30, 255)
                        };
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy + 56.0, 64.0, 10.0, cliff_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 65.0, 60.0, 2.0, rgba(104, 158, 156, 150), view_l, view_t, zoom);
                    } else if cell.kind == TileKind::Stone && south.kind == TileKind::Earth {
                        fill_world_rect(&mut self.framebuffer, w, h, wx, wy + 59.0, 64.0, 6.0, rgba(48, 54, 58, 230), view_l, view_t, zoom);
                    }
                }

                // Suelo de tablones de madera con zócalo de roble en bordes expuestos
                let floor_cell = self.floors[idx];
                match floor_cell.state {
                    FloorState::WoodPlank => {
                        blit_sprite(&mut self.framebuffer, w, h, &self.atlas.wood_floor, wx, wy, view_l, view_t, zoom);
                        let is_covered = |nx: usize, ny: usize| -> bool {
                            let nidx = ny * self.grid_w + nx;
                            self.floors[nidx].state == FloorState::WoodPlank
                                || matches!(self.walls[nidx].state, WallState::WoodWall | WallState::WoodDoor)
                        };
                        let fn_n = uty > 0 && is_covered(utx, uty - 1);
                        let fn_s = (uty + 1) < self.grid_h && is_covered(utx, uty + 1);
                        let fn_w = utx > 0 && is_covered(utx - 1, uty);
                        let fn_e = (utx + 1) < self.grid_w && is_covered(utx + 1, uty);
                        draw_zone_border(&mut self.framebuffer, w, h, wx, wy, 2.0, rgba(66, 42, 24, 225), fn_n, fn_s, fn_w, fn_e, view_l, view_t, zoom);
                        if self.selected_floor_tile == Some(idx) {
                            draw_zone_border(&mut self.framebuffer, w, h, wx, wy, 2.0, rgba(242, 214, 102, 235), false, false, false, false, view_l, view_t, zoom);
                        }
                    }
                    FloorState::WoodPlankBlueprint => {
                        blit_sprite(&mut self.framebuffer, w, h, &self.atlas.wood_floor_blueprint, wx, wy, view_l, view_t, zoom);
                        if floor_cell.progress > 0.02 {
                            let pct = (floor_cell.progress / 1.05).clamp(0.0, 1.0);
                            fill_world_rect(&mut self.framebuffer, w, h, wx + 14.0, wy + 52.0, 36.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                            fill_world_rect(&mut self.framebuffer, w, h, wx + 15.0, wy + 53.0, 34.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                        }
                        if self.selected_floor_tile == Some(idx) {
                            draw_zone_border(&mut self.framebuffer, w, h, wx, wy, 2.0, rgba(242, 214, 102, 235), false, false, false, false, view_l, view_t, zoom);
                        }
                    }
                    FloorState::None => {}
                }

                // Zona de Almacenamiento estilo RimWorld
                if self.storage_zones[idx] {
                    fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 2.0, 60.0, 60.0, rgba(218, 168, 72, 46), view_l, view_t, zoom);
                    let zn = uty > 0 && self.storage_zones[(uty - 1) * self.grid_w + utx];
                    let zs = (uty + 1) < self.grid_h && self.storage_zones[(uty + 1) * self.grid_w + utx];
                    let zw = utx > 0 && self.storage_zones[uty * self.grid_w + (utx - 1)];
                    let ze = (utx + 1) < self.grid_w && self.storage_zones[uty * self.grid_w + (utx + 1)];
                    draw_zone_border(&mut self.framebuffer, w, h, wx, wy, 2.5, rgba(236, 188, 86, 205), zn, zs, zw, ze, view_l, view_t, zoom);
                }

                // Zona de Cultivo (Tierra labrada + Papas / Zanahorias + borde unificado)
                let fp = self.farm_plots[idx];
                if fp.active {
                    blit_sprite(&mut self.framebuffer, w, h, &self.atlas.tilled_soil, wx, wy, view_l, view_t, zoom);
                    if fp.stage != CropStage::Untilled {
                        let st_idx = match fp.stage {
                            CropStage::Planted => 0,
                            CropStage::Growing => 1,
                            _ => 2,
                        };
                        let crop_sp = match fp.crop {
                            CropKind::Potato => &self.atlas.crop_potato[st_idx],
                            CropKind::Carrot => &self.atlas.crop_carrot[st_idx],
                        };
                        blit_sprite(&mut self.framebuffer, w, h, crop_sp, wx, wy, view_l, view_t, zoom);
                    }
                    let border_col = if self.selected_farm_tile == Some(idx) {
                        rgba(242, 214, 102, 235)
                    } else if fp.crop == CropKind::Potato {
                        rgba(146, 198, 92, 180)
                    } else {
                        rgba(232, 146, 68, 190)
                    };
                    let fn_n = uty > 0 && self.farm_plots[(uty - 1) * self.grid_w + utx].active;
                    let fn_s = (uty + 1) < self.grid_h && self.farm_plots[(uty + 1) * self.grid_w + utx].active;
                    let fn_w = utx > 0 && self.farm_plots[uty * self.grid_w + (utx - 1)].active;
                    let fn_e = (utx + 1) < self.grid_w && self.farm_plots[uty * self.grid_w + (utx + 1)].active;
                    draw_zone_border(&mut self.framebuffer, w, h, wx, wy, 2.0, border_col, fn_n, fn_s, fn_w, fn_e, view_l, view_t, zoom);
                }

                // Parcela persistente de siembra forestal (mantiene borde continuo tras crecer el árbol)
                let sp_cell = self.sapling_plots[idx];
                if sp_cell.active {
                    fill_world_rect(&mut self.framebuffer, w, h, wx + 4.0, wy + 4.0, 56.0, 56.0, rgba(98, 168, 86, 36), view_l, view_t, zoom);
                    let sn = uty > 0 && self.sapling_plots[(uty - 1) * self.grid_w + utx].active;
                    let ss = (uty + 1) < self.grid_h && self.sapling_plots[(uty + 1) * self.grid_w + utx].active;
                    let sw = utx > 0 && self.sapling_plots[uty * self.grid_w + (utx - 1)].active;
                    let se = (utx + 1) < self.grid_w && self.sapling_plots[uty * self.grid_w + (utx + 1)].active;
                    draw_zone_border(&mut self.framebuffer, w, h, wx, wy, 2.0, rgba(128, 206, 102, 195), sn, ss, sw, se, view_l, view_t, zoom);
                    if !sp_cell.planted && !self.has_tree_on_tile(utx, uty) {
                        fill_world_rect(&mut self.framebuffer, w, h, wx + 29.0, wy + 29.0, 6.0, 6.0, rgba(164, 224, 128, 185), view_l, view_t, zoom);
                    }
                }
            }
        }

        // 2. Ordenación por profundidad Y (0=Prop, 1=FloorItem, 2=Colonist, 3=Wall/Door, 4=Bench, 5=Structure, 6=PlantedSapling)
        self.draw_list_scratch.clear();
        for (idx, prop) in self.props.iter().enumerate() {
            if prop.x >= view_l - 80.0
                && prop.x <= view_r + 80.0
                && prop.y >= view_t - 80.0
                && prop.y <= view_b + 80.0
            {
                self.draw_list_scratch.push((prop.y, 0, idx));
            }
        }
        for (idx, item) in self.floor_items.iter().enumerate() {
            if item.x >= view_l - 64.0
                && item.x <= view_r + 64.0
                && item.y >= view_t - 64.0
                && item.y <= view_b + 64.0
            {
                self.draw_list_scratch.push((item.y, 1, idx));
            }
        }
        for (idx, col) in self.colonists.iter().enumerate() {
            if col.x >= view_l - 64.0
                && col.x <= view_r + 64.0
                && col.y >= view_t - 64.0
                && col.y <= view_b + 64.0
            {
                self.draw_list_scratch.push((col.y, 2, idx));
            }
        }
        for (idx, bench) in self.benches.iter().enumerate() {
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
                self.draw_list_scratch.push((y_sort, 4, idx));
            }
        }
        for ty in min_ty..=max_ty {
            for tx in min_tx..=max_tx {
                let widx = (ty as usize) * self.grid_w + (tx as usize);
                match self.walls[widx].state {
                    WallState::WoodBlueprint | WallState::DoorBlueprint => {
                        let wy_sort = (ty as f32 + 0.04) * TILE_SIZE as f32;
                        self.draw_list_scratch.push((wy_sort, 3, widx));
                    }
                    WallState::WoodWall | WallState::WoodDoor => {
                        let wy_sort = (ty as f32 + 0.88) * TILE_SIZE as f32;
                        self.draw_list_scratch.push((wy_sort, 3, widx));
                    }
                    WallState::None => {}
                }
                match self.structures[widx].state {
                    StructureState::FurnaceBlueprint | StructureState::StatueBlueprint => {
                        let sy_sort = (ty as f32 + 0.08) * TILE_SIZE as f32;
                        self.draw_list_scratch.push((sy_sort, 5, widx));
                    }
                    StructureState::Furnace | StructureState::Statue => {
                        let sy_sort = (ty as f32 + 0.84) * TILE_SIZE as f32;
                        self.draw_list_scratch.push((sy_sort, 5, widx));
                    }
                    StructureState::None => {}
                }
                let sp_cell = self.sapling_plots[widx];
                if sp_cell.active && sp_cell.planted {
                    let sy_sort = (ty as f32 + 0.72) * TILE_SIZE as f32;
                    self.draw_list_scratch.push((sy_sort, 6, widx));
                }
            }
        }
        self.draw_list_scratch
            .sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        // 3. Dibujar todos los sprites ordenados
        let draw_len = self.draw_list_scratch.len();
        for di in 0..draw_len {
            let (_, kind, idx) = self.draw_list_scratch[di];
            match kind {
                0 => {
                    let prop = &self.props[idx];
                    let sway = if prop.kind == PropKind::Tree || prop.kind == PropKind::Shrub {
                        ((self.sim_time * 1.8 + prop.sway_phase).sin() * 1.3).round()
                    } else {
                        0.0
                    };
                    let sp = match prop.kind {
                        PropKind::Tree => {
                            &self.atlas.trees[(prop.subtype as usize) % self.atlas.trees.len()]
                        }
                        PropKind::Refuge => &self.atlas.refuge[refuge_frame],
                        PropKind::Shrub => {
                            &self.atlas.shrubs[(prop.subtype as usize) % self.atlas.shrubs.len()]
                        }
                        PropKind::Resource => {
                            &self.atlas.resources[(prop.subtype as usize) % self.atlas.resources.len()]
                        }
                        PropKind::OreVein => {
                            &self.atlas.ores[(prop.subtype as usize) % self.atlas.ores.len()]
                        }
                    };
                    let ox = prop.x - (sp.w as f32 * 0.5) + sway;
                    let oy = prop.y - (sp.h as f32 * 0.84);
                    blit_sprite(&mut self.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);

                    if prop.designated {
                        let mark_col = match prop.kind {
                            PropKind::Tree => rgba(242, 162, 64, 240),
                            PropKind::Shrub => rgba(154, 214, 92, 240),
                            _ => rgba(112, 212, 238, 240),
                        };
                        let bx = prop.x - 16.0;
                        let by = prop.y - 30.0;
                        fill_world_rect(&mut self.framebuffer, w, h, bx, by, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx, by, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 25.0, by, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 30.0, by, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx, by + 28.0, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx, by + 23.0, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 25.0, by + 28.0, 7.0, 2.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 30.0, by + 23.0, 2.0, 7.0, mark_col, view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, prop.x - 3.0, by - 6.0, 6.0, 4.0, mark_col, view_l, view_t, zoom);
                    }

                    if self.selected_prop_id == Some(prop.id) {
                        draw_selection_ring(&mut self.framebuffer, w, h, prop.x, prop.y, 18.0, rgba(242, 198, 92, 240), view_l, view_t, zoom);
                    }
                }
                1 => {
                    let item = &self.floor_items[idx];
                    let sp = match item.kind {
                        FloorItemKind::Wood => &self.atlas.wood_items[0],
                        FloorItemKind::WoodPine => &self.atlas.wood_items[1],
                        FloorItemKind::WoodWillow => &self.atlas.wood_items[2],
                        FloorItemKind::WoodPalm => &self.atlas.wood_items[3],
                        FloorItemKind::Sticks => &self.atlas.stick_item,
                        FloorItemKind::Stone => &self.atlas.resources[1],
                        FloorItemKind::Berries => &self.atlas.resources[2],
                        FloorItemKind::Shovel => &self.atlas.tools[0],
                        FloorItemKind::Pickaxe => &self.atlas.tools[1],
                        FloorItemKind::Sword => &self.atlas.tools[2],
                        FloorItemKind::Axe => &self.atlas.tools[3],
                        FloorItemKind::Hoe => &self.atlas.tools[4],
                        FloorItemKind::Potato => &self.atlas.crop_items[0],
                        FloorItemKind::Carrot => &self.atlas.crop_items[1],
                        FloorItemKind::Plank => &self.atlas.plank_item,
                        FloorItemKind::WoodenCup => &self.atlas.cup_item,
                        FloorItemKind::WoodenBucket => &self.atlas.bucket_item,
                        FloorItemKind::WoodenDoor => &self.atlas.door_item,
                        FloorItemKind::WoodenBarrel => &self.atlas.barrel_item,
                        FloorItemKind::PotatoSeed => &self.atlas.seed_items[0],
                        FloorItemKind::CarrotSeed => &self.atlas.seed_items[1],
                        FloorItemKind::Coal => &self.atlas.coal_item,
                        FloorItemKind::Chisel => &self.atlas.tools[5],
                        FloorItemKind::StoneBrick => &self.atlas.stone_brick_item,
                        FloorItemKind::FurnaceItem => &self.atlas.furnace_item,
                        FloorItemKind::StatueItem => &self.atlas.statue_item,
                        FloorItemKind::TreeSapling => &self.atlas.tree_sapling_item,
                    };
                    let ox = item.x - 24.0;
                    let oy = item.y - 36.0;
                    blit_sprite(&mut self.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);
                    if self.selected_item_id == Some(item.id) {
                        draw_selection_ring(&mut self.framebuffer, w, h, item.x, item.y, 13.0, rgba(235, 192, 88, 240), view_l, view_t, zoom);
                    }
                }
                2 => {
                    let (cx, cy, cid, canim, wprog, morale, is_leader, awaiting_order, relaying) = {
                        let col = &self.colonists[idx];
                        (
                            col.x,
                            col.y,
                            col.id,
                            col.anim,
                            col.work_progress,
                            col.morale_bonus,
                            Some(col.id) == self.leader_id,
                            !col.order_confirmed,
                            col.intent == super::types::ColonistIntent::RelayOrder,
                        )
                    };
                    if morale > 0.04 {
                        draw_selection_ring(&mut self.framebuffer, w, h, cx, cy + 2.0, 12.0, rgba(242, 202, 92, 110), view_l, view_t, zoom);
                    }
                    if is_leader {
                        let ring_col = if relaying {
                            rgba(252, 214, 96, 220)
                        } else {
                            rgba(229, 184, 105, 165)
                        };
                        draw_selection_ring(&mut self.framebuffer, w, h, cx, cy + 2.0, 13.5, ring_col, view_l, view_t, zoom);
                    }
                    if self.selected_colonist_id == Some(cid) {
                        draw_selection_ring(&mut self.framebuffer, w, h, cx, cy + 2.0, 15.0, rgba(132, 224, 152, 245), view_l, view_t, zoom);
                    }
                    let ox = cx - 24.0;
                    let oy = cy - 40.0;
                    let sp = self.colonists[idx].get_or_build_sprite();
                    blit_sprite(&mut self.framebuffer, w, h, sp, ox, oy, view_l, view_t, zoom);

                    // Corona dorada sobre la cabeza del Líder elegido por la colonia
                    if is_leader && canim != ColonistAnim::Sleep {
                        draw_leader_crown(&mut self.framebuffer, w, h, cx, cy - 30.0, view_l, view_t, zoom);
                    } else if awaiting_order && canim != ColonistAnim::Sleep {
                        // Indicador sutil sobre el colono que aguarda confirmación del líder
                        fill_world_rect(&mut self.framebuffer, w, h, cx - 2.5, cy - 32.0, 5.0, 4.0, rgba(242, 192, 82, 220), view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, cx - 1.5, cy - 31.0, 3.0, 2.0, rgba(255, 242, 192, 240), view_l, view_t, zoom);
                    }

                    if canim == ColonistAnim::Work && wprog > 0.02 {
                        let pct = (wprog / 1.8).clamp(0.0, 1.0);
                        fill_world_rect(&mut self.framebuffer, w, h, cx - 9.0, cy - 43.0, 18.0, 3.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, cx - 8.0, cy - 42.0, 16.0 * pct, 1.5, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                    }
                }
                3 => {
                    let wc = self.walls[idx];
                    let gx_u = idx % self.grid_w;
                    let gy_u = idx / self.grid_w;
                    let wx = gx_u as f32 * TILE_SIZE as f32;
                    let wy = gy_u as f32 * TILE_SIZE as f32;
                    let center_x = wx + 32.0;
                    let center_y = wy + 32.0;
                    match wc.state {
                        WallState::WoodWall => {
                            let mask = self.wall_connection_mask(gx_u, gy_u, false);
                            let sp = &self.atlas.wall_wood[(mask as usize) % 16];
                            blit_sprite(&mut self.framebuffer, w, h, sp, wx, wy, view_l, view_t, zoom);
                        }
                        WallState::WoodBlueprint => {
                            let mask = self.wall_connection_mask(gx_u, gy_u, true);
                            let sp = &self.atlas.wall_blueprint[(mask as usize) % 16];
                            blit_sprite(&mut self.framebuffer, w, h, sp, wx, wy, view_l, view_t, zoom);
                            if wc.progress > 0.02 {
                                let pct = (wc.progress / 1.35).clamp(0.0, 1.0);
                                fill_world_rect(&mut self.framebuffer, w, h, wx + 14.0, wy + 8.0, 36.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                                fill_world_rect(&mut self.framebuffer, w, h, wx + 15.0, wy + 9.0, 34.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                            }
                        }
                        WallState::DoorBlueprint => {
                            blit_sprite(&mut self.framebuffer, w, h, &self.atlas.door_blueprint, wx, wy, view_l, view_t, zoom);
                            if wc.progress > 0.02 {
                                let pct = (wc.progress / 1.35).clamp(0.0, 1.0);
                                fill_world_rect(&mut self.framebuffer, w, h, wx + 14.0, wy + 8.0, 36.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                                fill_world_rect(&mut self.framebuffer, w, h, wx + 15.0, wy + 9.0, 34.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                            }
                        }
                        WallState::WoodDoor => {
                            let mask = self.wall_connection_mask(gx_u, gy_u, false);
                            let vertical = (mask & (1 | 4)) != 0 && (mask & (2 | 8)) == 0;
                            let is_open = self.colonists.iter().any(|c| {
                                (c.x - center_x).powi(2) + (c.y - center_y).powi(2) <= 44.0 * 44.0
                            });
                            let sp = match (vertical, is_open) {
                                (false, false) => &self.atlas.wood_door_h,
                                (false, true) => &self.atlas.wood_door_open_h,
                                (true, false) => &self.atlas.wood_door_v,
                                (true, true) => &self.atlas.wood_door_open_v,
                            };
                            blit_sprite(&mut self.framebuffer, w, h, sp, wx, wy, view_l, view_t, zoom);
                        }
                        WallState::None => {}
                    }
                    if self.selected_wall_tile == Some(idx) {
                        draw_zone_border(&mut self.framebuffer, w, h, wx, wy, 2.0, rgba(242, 214, 102, 240), false, false, false, false, view_l, view_t, zoom);
                    }
                }
                4 => {
                    let bench = &self.benches[idx];
                    let bx = bench.gx as f32 * TILE_SIZE as f32;
                    let by = bench.gy as f32 * TILE_SIZE as f32;
                    let sp = match (bench.kind, bench.state) {
                        (BenchKind::Carpenter, BenchState::Built) => &self.atlas.carpenter_bench[1],
                        (BenchKind::Carpenter, BenchState::Blueprint) => &self.atlas.carpenter_bench[0],
                        (BenchKind::Mason, BenchState::Built) => &self.atlas.mason_bench[1],
                        (BenchKind::Mason, BenchState::Blueprint) => &self.atlas.mason_bench[0],
                    };
                    blit_sprite(&mut self.framebuffer, w, h, sp, bx, by, view_l, view_t, zoom);

                    if self.selected_bench_id == Some(bench.id) {
                        draw_selection_ring(&mut self.framebuffer, w, h, bench.x, bench.y + 12.0, 22.0, rgba(229, 184, 105, 245), view_l, view_t, zoom);
                    }
                    if bench.state == BenchState::Blueprint && bench.build_progress > 0.02 {
                        let pct = (bench.build_progress / 1.5).clamp(0.0, 1.0);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 12.0, by + 6.0, 40.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 13.0, by + 7.0, 38.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                    } else if bench.state == BenchState::Built && bench.craft_progress > 0.02 {
                        let pct = (bench.craft_progress / bench.active_recipe.work_time()).clamp(0.0, 1.0);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 12.0, by + 6.0, 40.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, bx + 13.0, by + 7.0, 38.0 * pct, 2.0, rgba(139, 194, 122, 255), view_l, view_t, zoom);
                    }
                }
                5 => {
                    let sc = self.structures[idx];
                    let gx_u = idx % self.grid_w;
                    let gy_u = idx / self.grid_w;
                    let sx = gx_u as f32 * TILE_SIZE as f32;
                    let sy = gy_u as f32 * TILE_SIZE as f32;
                    let f_frame = 1 + ((self.sim_time * 5.0) as usize % 2);
                    let sp = match sc.state {
                        StructureState::FurnaceBlueprint => &self.atlas.furnace[0],
                        StructureState::Furnace => &self.atlas.furnace[f_frame],
                        StructureState::StatueBlueprint => &self.atlas.statue[0],
                        StructureState::Statue => &self.atlas.statue[1],
                        StructureState::None => continue,
                    };
                    blit_sprite(&mut self.framebuffer, w, h, sp, sx, sy, view_l, view_t, zoom);
                    if matches!(
                        sc.state,
                        StructureState::FurnaceBlueprint | StructureState::StatueBlueprint
                    ) && sc.progress > 0.02
                    {
                        let pct = (sc.progress / 1.35).clamp(0.0, 1.0);
                        fill_world_rect(&mut self.framebuffer, w, h, sx + 12.0, sy + 6.0, 40.0, 4.0, rgba(16, 20, 20, 210), view_l, view_t, zoom);
                        fill_world_rect(&mut self.framebuffer, w, h, sx + 13.0, sy + 7.0, 38.0 * pct, 2.0, rgba(229, 184, 105, 255), view_l, view_t, zoom);
                    }
                    if self.selected_structure_tile == Some(idx) {
                        draw_selection_ring(&mut self.framebuffer, w, h, sx + 32.0, sy + 42.0, 20.0, rgba(242, 214, 102, 240), view_l, view_t, zoom);
                    }
                }
                _ => {
                    let sp_cell = self.sapling_plots[idx];
                    if !sp_cell.active || !sp_cell.planted {
                        continue;
                    }
                    let gx_u = idx % self.grid_w;
                    let gy_u = idx / self.grid_w;
                    let sx = gx_u as f32 * TILE_SIZE as f32;
                    let sy = gy_u as f32 * TILE_SIZE as f32;
                    let sp_idx = (sp_cell.species as usize) % self.atlas.trees_small.len();
                    let sway = ((self.sim_time * 2.1 + idx as f32).sin() * 1.1).round();
                    let sprite = if sp_cell.stage == 0 {
                        &self.atlas.trees_small[sp_idx]
                    } else {
                        &self.atlas.trees_medium[sp_idx]
                    };
                    blit_sprite(&mut self.framebuffer, w, h, sprite, sx + sway, sy, view_l, view_t, zoom);
                }
            }
        }

        // 3b. Previsualización táctica de arrastre estilo RimWorld
        if self.drag_preview.active && self.drag_preview.tool_code > 0 {
            let dp = self.drag_preview;
            let preview_tiles: Vec<(usize, usize)> = if dp.tool_code == 6 || dp.tool_code == 7 {
                self.orthogonal_line_tiles(dp.start_gx, dp.start_gy, dp.end_gx, dp.end_gy)
            } else if matches!(dp.tool_code, 9..=12) {
                vec![(
                    dp.end_gx.min(self.grid_w.saturating_sub(1)),
                    dp.end_gy.min(self.grid_h.saturating_sub(1)),
                )]
            } else {
                let min_x = dp.start_gx.min(dp.end_gx).min(self.grid_w.saturating_sub(1));
                let max_x = dp.start_gx.max(dp.end_gx).min(self.grid_w.saturating_sub(1));
                let min_y = dp.start_gy.min(dp.end_gy).min(self.grid_h.saturating_sub(1));
                let max_y = dp.start_gy.max(dp.end_gy).min(self.grid_h.saturating_sub(1));
                let mut v = Vec::new();
                for gy in min_y..=max_y {
                    for gx in min_x..=max_x {
                        v.push((gx, gy));
                    }
                }
                v
            };
            let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as usize;
            let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as usize;
            for (gx, gy) in preview_tiles {
                let idx = gy * self.grid_w + gx;
                let wx = gx as f32 * TILE_SIZE as f32;
                let wy = gy as f32 * TILE_SIZE as f32;
                let not_sea = self.tiles[idx].kind != TileKind::Sea;
                let is_earth = self.tiles[idx].kind == TileKind::Earth;
                let valid = match dp.tool_code {
                    2 | 3 | 4 | 5 => true,
                    8 => {
                        not_sea
                            && self.floors[idx].state == FloorState::None
                            && self.walls[idx].state != WallState::WoodWall
                            && !self.farm_plots[idx].active
                            && !self.sapling_plots[idx].active
                            && !(gx == rx_tile && gy == ry_tile)
                    }
                    13 | 14 => {
                        is_earth
                            && self.walls[idx].state == WallState::None
                            && self.floors[idx].state == FloorState::None
                            && !self.storage_zones[idx]
                            && self.structures[idx].state == StructureState::None
                            && !self.sapling_plots[idx].active
                            && !self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
                            && !(gx == rx_tile && gy == ry_tile)
                    }
                    _ => {
                        not_sea
                            && self.walls[idx].state == WallState::None
                            && !self.storage_zones[idx]
                            && !self.farm_plots[idx].active
                            && self.structures[idx].state == StructureState::None
                            && !self.sapling_plots[idx].active
                            && !self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
                            && !(gx == rx_tile && gy == ry_tile)
                    }
                };
                let (fill_c, edge_c) = if dp.tool_code == 2 {
                    (rgba(232, 134, 96, 86), rgba(246, 172, 134, 220))
                } else if valid {
                    (rgba(134, 214, 128, 86), rgba(196, 242, 168, 225))
                } else {
                    (rgba(214, 82, 74, 82), rgba(242, 126, 118, 210))
                };
                fill_world_rect(&mut self.framebuffer, w, h, wx + 2.0, wy + 2.0, 60.0, 60.0, fill_c, view_l, view_t, zoom);
                draw_zone_border(&mut self.framebuffer, w, h, wx, wy, 2.0, edge_c, false, false, false, false, view_l, view_t, zoom);
            }
        }

        // 4. Partículas ambientales
        for p in &self.particles {
            if !p.active {
                continue;
            }
            fill_world_rect(&mut self.framebuffer, w, h, p.x, p.y, p.size as f32, p.size as f32, p.color, view_l, view_t, zoom);
        }

        // 5. Luz atmosférica sutil de atardecer / alba en aritmética entera fija
        let dusk = ((self.time_of_day - 0.5).abs() * 2.0).clamp(0.0, 1.0);
        if dusk > 0.55 {
            let tint = ((dusk - 0.55) * 0.45).clamp(0.0, 0.22);
            let inv = 1.0 - tint;
            let mr = ((inv + tint * 0.65) * 256.0) as u32;
            let mg = ((inv + tint * 0.72) * 256.0) as u32;
            let mb = ((inv + tint * 1.10) * 256.0) as u32;
            for px in self.framebuffer.chunks_exact_mut(4) {
                px[0] = ((px[0] as u32 * mr) >> 8) as u8;
                px[1] = ((px[1] as u32 * mg) >> 8) as u8;
                let b = (px[2] as u32 * mb) >> 8;
                px[2] = if b > 255 { 255 } else { b as u8 };
            }
        }
    }
}

/// Dibuja el contorno perimetral compartido de zonas de almacenamiento o cultivo.
fn draw_zone_border(
    fb: &mut [u8],
    w: usize,
    h: usize,
    wx: f32,
    wy: f32,
    thick: f32,
    col: [u8; 4],
    has_n: bool,
    has_s: bool,
    has_w: bool,
    has_e: bool,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    if !has_n {
        fill_world_rect(fb, w, h, wx + 2.0, wy + 2.0, 60.0, thick, col, view_l, view_t, zoom);
    }
    if !has_s {
        fill_world_rect(fb, w, h, wx + 2.0, wy + 62.0 - thick, 60.0, thick, col, view_l, view_t, zoom);
    }
    if !has_w {
        fill_world_rect(fb, w, h, wx + 2.0, wy + 2.0, thick, 60.0, col, view_l, view_t, zoom);
    }
    if !has_e {
        fill_world_rect(fb, w, h, wx + 62.0 - thick, wy + 2.0, thick, 60.0, col, view_l, view_t, zoom);
    }
}

/// Blit optimizado en punto fijo 16.16 (sin divisiones ni floor() dentro del bucle interno de píxeles).
fn blit_sprite(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    sp: &Sprite,
    wx: f32,
    wy: f32,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let sx0 = ((wx - view_l) * zoom).floor() as i32;
    let sy0 = ((wy - view_t) * zoom).floor() as i32;
    let sx1 = ((wx + sp.w as f32 - view_l) * zoom).ceil() as i32;
    let sy1 = ((wy + sp.h as f32 - view_t) * zoom).ceil() as i32;

    if sx1 <= 0 || sy1 <= 0 || sx0 >= fb_w as i32 || sy0 >= fb_h as i32 {
        return;
    }

    let cx0 = sx0.max(0);
    let cy0 = sy0.max(0);
    let cx1 = sx1.min(fb_w as i32);
    let cy1 = sy1.min(fb_h as i32);
    let inv_zoom = 1.0 / zoom;
    let step_fp = (inv_zoom * 65536.0) as i32;
    let start_src_x_fp = (((cx0 as f32 + 0.5) * inv_zoom + view_l - wx) * 65536.0) as i32;
    let mut src_y_fp = (((cy0 as f32 + 0.5) * inv_zoom + view_t - wy) * 65536.0) as i32;
    let sp_w_i = sp.w as i32;
    let sp_h_i = sp.h as i32;

    for py in cy0..cy1 {
        let src_y = src_y_fp >> 16;
        src_y_fp += step_fp;
        if src_y < 0 || src_y >= sp_h_i {
            continue;
        }
        let dst_row = (py as usize) * fb_w;
        let src_row = (src_y as usize) * sp.w;
        let mut src_x_fp = start_src_x_fp;

        for px in cx0..cx1 {
            let src_x = src_x_fp >> 16;
            src_x_fp += step_fp;
            if src_x < 0 || src_x >= sp_w_i {
                continue;
            }
            let sidx = (src_row + src_x as usize) * 4;
            let a = sp.pixels[sidx + 3];
            if a == 0 {
                continue;
            }
            let didx = (dst_row + px as usize) * 4;
            if a == 255 {
                fb[didx] = sp.pixels[sidx];
                fb[didx + 1] = sp.pixels[sidx + 1];
                fb[didx + 2] = sp.pixels[sidx + 2];
                fb[didx + 3] = 255;
            } else {
                let sa = a as u16;
                let da = 255 - sa;
                fb[didx] = ((sp.pixels[sidx] as u16 * sa + fb[didx] as u16 * da) / 255) as u8;
                fb[didx + 1] = ((sp.pixels[sidx + 1] as u16 * sa + fb[didx + 1] as u16 * da) / 255) as u8;
                fb[didx + 2] = ((sp.pixels[sidx + 2] as u16 * sa + fb[didx + 2] as u16 * da) / 255) as u8;
                fb[didx + 3] = 255;
            }
        }
    }
}

fn fill_world_rect(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    wx: f32,
    wy: f32,
    ww: f32,
    wh: f32,
    c: [u8; 4],
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let x0 = ((wx - view_l) * zoom).floor() as i32;
    let y0 = ((wy - view_t) * zoom).floor() as i32;
    let x1 = ((wx + ww - view_l) * zoom).ceil() as i32;
    let y1 = ((wy + wh - view_t) * zoom).ceil() as i32;
    let cx0 = x0.max(0);
    let cy0 = y0.max(0);
    let cx1 = x1.min(fb_w as i32);
    let cy1 = y1.min(fb_h as i32);
    let sa = c[3] as u16;
    let da = 255 - sa;
    for y in cy0..cy1 {
        let row = (y as usize) * fb_w;
        for x in cx0..cx1 {
            let idx = (row + x as usize) * 4;
            if sa == 255 {
                fb[idx] = c[0];
                fb[idx + 1] = c[1];
                fb[idx + 2] = c[2];
                fb[idx + 3] = 255;
            } else {
                fb[idx] = ((c[0] as u16 * sa + fb[idx] as u16 * da) / 255) as u8;
                fb[idx + 1] = ((c[1] as u16 * sa + fb[idx + 1] as u16 * da) / 255) as u8;
                fb[idx + 2] = ((c[2] as u16 * sa + fb[idx + 2] as u16 * da) / 255) as u8;
            }
        }
    }
}

fn draw_selection_ring(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    wx: f32,
    wy: f32,
    radius: f32,
    c: [u8; 4],
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let steps = 24;
    for i in 0..steps {
        let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let px = wx + a.cos() * radius;
        let py = wy + a.sin() * (radius * 0.45);
        fill_world_rect(fb, fb_w, fb_h, px - 1.0, py - 1.0, 2.0, 2.0, c, view_l, view_t, zoom);
    }
}

/// Dibuja la corona dorada en pixel art sobre la cabeza del Líder elegido por la colonia.
fn draw_leader_crown(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    cx: f32,
    cy: f32,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let gold_dark = rgba(168, 114, 34, 255);
    let gold = rgba(238, 192, 68, 255);
    let gold_hi = rgba(254, 232, 138, 255);
    let gem = rgba(214, 68, 64, 255);
    fill_world_rect(fb, fb_w, fb_h, cx - 5.0, cy - 2.0, 10.0, 2.5, gold_dark, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx - 4.0, cy - 3.0, 8.0, 2.0, gold, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx - 4.5, cy - 5.5, 2.0, 3.0, gold_hi, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx - 1.0, cy - 6.0, 2.0, 3.5, gold_hi, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx + 2.5, cy - 5.5, 2.0, 3.0, gold_hi, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx - 0.8, cy - 2.5, 1.6, 1.6, gem, view_l, view_t, zoom);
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
