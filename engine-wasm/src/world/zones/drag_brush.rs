// world/zones/drag_brush.rs — Herramientas tácticas estilo RimWorld y borrado de capas:
// trazado de líneas ortogonales, rectángulos de designación/zonas y reembolso al demoler estructuras.

use super::super::types::{
    BenchKind, BenchState, CropKind, FarmCell, FloorCell, FloorItemKind, FloorState, PropKind,
    SaplingCell, StructureCell, StructureState, WallCell, WallState, TILE_SIZE,
};
use super::super::World;

impl World {
    /// Borra zona de almacenamiento, plano/pared/puerta, suelo de tablones, mesa del carpintero o cultivo.
    pub fn erase_tile_layers(&mut self, gx: usize, gy: usize) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
        let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
        let mut changed = false;

        if self.storage_zones[idx] {
            self.storage_zones[idx] = false;
            changed = true;
        }
        if self.farm_plots[idx].active {
            self.farm_plots[idx] = FarmCell::default();
            if self.selected_farm_tile == Some(idx) {
                self.selected_farm_tile = None;
            }
            changed = true;
        }
        if self.walls[idx].state != WallState::None {
            let wc = self.walls[idx];
            self.walls[idx] = WallCell::default();
            if self.selected_wall_tile == Some(idx) {
                self.selected_wall_tile = None;
            }
            if wc.state == WallState::WoodWall {
                self.spawn_floor_item(FloorItemKind::Wood, wx, wy, 2, false);
            } else if wc.state == WallState::WoodDoor {
                self.spawn_floor_item(FloorItemKind::WoodenDoor, wx, wy, 1, false);
            } else if wc.state == WallState::WoodBlueprint && wc.delivered_materials > 0 {
                self.spawn_floor_item(FloorItemKind::Wood, wx, wy, wc.delivered_materials, false);
            } else if wc.state == WallState::DoorBlueprint {
                if wc.delivered_door {
                    self.spawn_floor_item(FloorItemKind::WoodenDoor, wx, wy, 1, false);
                } else if wc.delivered_materials > 0 {
                    self.spawn_floor_item(FloorItemKind::Plank, wx, wy, wc.delivered_materials, false);
                }
            }
            changed = true;
        }
        if self.floors[idx].state != FloorState::None {
            let fc = self.floors[idx];
            self.floors[idx] = FloorCell::default();
            if self.selected_floor_tile == Some(idx) {
                self.selected_floor_tile = None;
            }
            if fc.state == FloorState::WoodPlank {
                self.spawn_floor_item(FloorItemKind::Plank, wx, wy, 1, false);
            } else if fc.state == FloorState::WoodPlankBlueprint && fc.delivered_materials > 0 {
                self.spawn_floor_item(FloorItemKind::Plank, wx, wy, fc.delivered_materials, false);
            }
            changed = true;
        }
        if let Some(pos) = self.benches.iter().position(|b| b.gx == gx && b.gy == gy) {
            let removed = self.benches.remove(pos);
            if self.selected_bench_id == Some(removed.id) {
                self.selected_bench_id = None;
            }
            let mat_kind = match removed.kind {
                BenchKind::Carpenter => FloorItemKind::Wood,
                BenchKind::Mason => FloorItemKind::Stone,
            };
            if removed.state == BenchState::Built {
                self.spawn_floor_item(mat_kind, wx, wy, 4, false);
            } else if removed.build_delivered > 0 {
                self.spawn_floor_item(mat_kind, wx, wy, removed.build_delivered, false);
            }
            if removed.craft_input_stock > 0
                && let Some(in_kind) = removed.craft_input_kind
            {
                self.spawn_floor_item(in_kind, wx + 8.0, wy + 8.0, removed.craft_input_stock, false);
            }
            changed = true;
        }
        if let Some(sc) = self.structures.get_mut(idx)
            && sc.state != StructureState::None
        {
            let prev = *sc;
            *sc = StructureCell::default();
            if self.selected_structure_tile == Some(idx) {
                self.selected_structure_tile = None;
            }
            if prev.state == StructureState::Furnace {
                self.spawn_floor_item(FloorItemKind::FurnaceItem, wx, wy, 1, false);
            } else if prev.state == StructureState::Statue {
                self.spawn_floor_item(FloorItemKind::StatueItem, wx, wy, 1, false);
            } else if prev.state == StructureState::FurnaceBlueprint && prev.delivered_materials > 0
            {
                self.spawn_floor_item(
                    FloorItemKind::FurnaceItem,
                    wx,
                    wy,
                    prev.delivered_materials,
                    false,
                );
            } else if prev.state == StructureState::StatueBlueprint && prev.delivered_materials > 0
            {
                self.spawn_floor_item(
                    FloorItemKind::StatueItem,
                    wx,
                    wy,
                    prev.delivered_materials,
                    false,
                );
            }
            changed = true;
        }
        if let Some(sp) = self.sapling_plots.get_mut(idx)
            && sp.active
        {
            let was_planted = sp.planted;
            *sp = SaplingCell::default();
            if was_planted {
                self.spawn_floor_item(FloorItemKind::TreeSapling, wx, wy, 1, false);
            }
            changed = true;
        }
        if changed {
            self.recount_storage_totals();
        }
        changed
    }

    /// Calcula losetas de una línea ortogonal (horizontal o vertical) estilo RimWorld entre inicio y fin.
    pub fn orthogonal_line_tiles(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> Vec<(usize, usize)> {
        let sx = x0.min(self.grid_w.saturating_sub(1));
        let sy = y0.min(self.grid_h.saturating_sub(1));
        let ex = x1.min(self.grid_w.saturating_sub(1));
        let ey = y1.min(self.grid_h.saturating_sub(1));
        let dx = sx.abs_diff(ex);
        let dy = sy.abs_diff(ey);
        let mut out = Vec::new();
        if dx >= dy {
            let (a, b) = if sx <= ex { (sx, ex) } else { (ex, sx) };
            for x in a..=b {
                out.push((x, sy));
            }
        } else {
            let (a, b) = if sy <= ey { (sy, ey) } else { (ey, sy) };
            for y in a..=b {
                out.push((sx, y));
            }
        }
        out
    }

    /// Designa o desmarca recursos dentro de una loseta concreta `(gx, gy)`.
    fn designate_tile_work(&mut self, gx: usize, gy: usize, mode: u8) -> bool {
        let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
        let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
        let mut changed = false;
        for prop in &mut self.props {
            let pgx = (prop.x / TILE_SIZE as f32).floor() as isize;
            let pgy = (prop.y / TILE_SIZE as f32).floor() as isize;
            let in_tile = pgx == gx as isize && pgy == gy as isize;
            let near_center = (prop.x - wx).powi(2) + (prop.y - 12.0 - wy).powi(2) <= 32.0 * 32.0;
            if !in_tile && !near_center {
                continue;
            }
            match mode {
                1 => {
                    if prop.kind == PropKind::Tree && !prop.designated {
                        prop.designated = true;
                        changed = true;
                    }
                }
                2 => {
                    if (prop.kind == PropKind::OreVein
                        || (prop.kind == PropKind::Resource && prop.subtype == 1))
                        && !prop.designated
                    {
                        prop.designated = true;
                        changed = true;
                    }
                }
                3 => {
                    if prop.kind == PropKind::Shrub && !prop.designated {
                        prop.designated = true;
                        changed = true;
                    }
                }
                _ => {
                    if prop.designated {
                        prop.designated = false;
                        changed = true;
                    }
                }
            }
        }
        changed
    }

    /// Aplica una herramienta lineal (Pared o Puerta) a lo largo de una línea ortogonal estilo RimWorld.
    pub fn apply_brush_line_tiles(
        &mut self,
        tool_code: u8,
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
    ) -> bool {
        let coords = self.orthogonal_line_tiles(x0, y0, x1, y1);
        let mut any_changed = false;
        for (gx, gy) in coords {
            let ok = match tool_code {
                6 => self.set_wall_blueprint_tile(gx, gy),
                7 => self.set_door_blueprint_tile(gx, gy),
                _ => false,
            };
            if ok {
                any_changed = true;
            }
        }
        any_changed
    }

    /// Aplica una herramienta rectangular (Suelo, Zonas, Cultivo, Plantar, Talar, Minar, Cortar, -Zona) estilo RimWorld.
    pub fn apply_brush_rect_tiles(
        &mut self,
        tool_code: u8,
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
        crop_code: u8,
    ) -> bool {
        let min_x = x0.min(x1).min(self.grid_w.saturating_sub(1));
        let max_x = x0.max(x1).min(self.grid_w.saturating_sub(1));
        let min_y = y0.min(y1).min(self.grid_h.saturating_sub(1));
        let max_y = y0.max(y1).min(self.grid_h.saturating_sub(1));
        let mut any_changed = false;

        for gy in min_y..=max_y {
            for gx in min_x..=max_x {
                let ok = match tool_code {
                    1 => self.set_storage_zone_tile(gx, gy, true),
                    2 => {
                        let d = self.designate_tile_work(gx, gy, 0);
                        let e = self.erase_tile_layers(gx, gy);
                        d || e
                    }
                    3 => self.designate_tile_work(gx, gy, 1),
                    4 => self.designate_tile_work(gx, gy, 2),
                    5 => self.designate_tile_work(gx, gy, 3),
                    8 => self.set_floor_blueprint_tile(gx, gy),
                    13 => self.set_sapling_zone_tile(gx, gy, 4),
                    14 => self.set_farm_zone_tile(gx, gy, CropKind::from_u8(crop_code)),
                    _ => false,
                };
                if ok {
                    any_changed = true;
                }
            }
        }
        if any_changed {
            self.recount_storage_totals();
        }
        any_changed
    }
}
