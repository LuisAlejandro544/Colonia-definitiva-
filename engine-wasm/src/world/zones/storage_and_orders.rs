// world/zones/storage_and_orders.rs — Gestión de inventario físico, zonas de almacenamiento,
// consumo de materiales/semillas/brotes y designación directa de recursos sobre el mapa.

use crate::noise::Rng;

use super::super::types::{
    CropKind, FloorItem, FloorItemKind, PropKind, TileKind, WallState, TILE_SIZE,
};
use super::super::World;

impl World {
    /// Genera un ítem físico en el mundo (en el suelo o dentro de almacenamiento).
    pub fn spawn_floor_item(
        &mut self,
        kind: FloorItemKind,
        x: f32,
        y: f32,
        amount: i32,
        in_storage: bool,
    ) -> u32 {
        let id = self.next_item_id;
        self.next_item_id = self.next_item_id.wrapping_add(1);
        let max_dur = kind.default_durability();
        self.floor_items.push(FloorItem {
            id,
            kind,
            x,
            y,
            amount,
            durability: max_dur,
            max_durability: max_dur,
            in_storage,
            reserved_by: None,
        });
        id
    }

    /// Marca o borra una celda como zona de almacenamiento (sobre Tierra o Piedra libre).
    pub fn set_storage_zone_tile(&mut self, gx: usize, gy: usize, active: bool) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if active
            && (self.tiles[idx].kind == TileKind::Sea
                || self.walls[idx].state != WallState::None
                || self.farm_plots[idx].active
                || self.has_blocking_structure_or_sapling(idx)
                || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
                || self.is_refuge_tile(gx, gy))
        {
            return false;
        }
        if self.storage_zones[idx] == active {
            return false;
        }
        self.storage_zones[idx] = active;
        self.recount_storage_totals();
        true
    }

    /// Helper unificado para descontar materiales almacenados según predicado.
    fn consume_stored_matching<F>(&mut self, mut needed: i32, predicate: F) -> bool
    where
        F: Fn(FloorItemKind) -> bool,
    {
        if needed <= 0 {
            return true;
        }
        let available: i32 = self
            .floor_items
            .iter()
            .filter(|it| it.in_storage && it.amount > 0 && predicate(it.kind))
            .map(|it| it.amount)
            .sum();
        if available < needed {
            return false;
        }
        for item in &mut self.floor_items {
            if !item.in_storage || item.amount <= 0 || !predicate(item.kind) {
                continue;
            }
            let take = item.amount.min(needed);
            item.amount -= take;
            needed -= take;
            if needed <= 0 {
                break;
            }
        }
        self.floor_items.retain(|it| it.amount > 0);
        self.recount_storage_totals();
        needed <= 0
    }

    /// Consume madera almacenada en zonas de almacenamiento (Roble, Pino, Sauce o Palma).
    pub fn consume_stored_wood(&mut self, needed: i32) -> bool {
        self.consume_stored_matching(needed, |k| k.is_wood())
    }

    /// Consume tablones de madera almacenados en zonas de almacenamiento.
    pub fn consume_stored_planks(&mut self, needed: i32) -> bool {
        self.consume_stored_matching(needed, |k| k.is_plank())
    }

    /// Consume puertas de madera fabricadas almacenadas en zonas de almacenamiento.
    pub fn consume_stored_doors(&mut self, needed: i32) -> bool {
        self.consume_stored_matching(needed, |k| k == FloorItemKind::WoodenDoor)
    }

    /// Consume piedra almacenada para cantería o mesas de cantero.
    pub fn consume_stored_stone(&mut self, needed: i32) -> bool {
        self.consume_stored_matching(needed, |k| k == FloorItemKind::Stone)
    }

    /// Consume carbón almacenado para hornos.
    pub fn consume_stored_coal(&mut self, needed: i32) -> bool {
        self.consume_stored_matching(needed, |k| k == FloorItemKind::Coal)
    }

    /// Consume ladrillos de piedra almacenados.
    pub fn consume_stored_bricks(&mut self, needed: i32) -> bool {
        self.consume_stored_matching(needed, |k| k == FloorItemKind::StoneBrick)
    }

    /// Consume hornos portátiles fabricados almacenados.
    pub fn consume_stored_furnaces(&mut self, needed: i32) -> bool {
        self.consume_stored_matching(needed, |k| k == FloorItemKind::FurnaceItem)
    }

    /// Consume estatuas portátiles fabricadas almacenadas.
    pub fn consume_stored_statues(&mut self, needed: i32) -> bool {
        self.consume_stored_matching(needed, |k| k == FloorItemKind::StatueItem)
    }

    /// Consume 1 brote de árbol disponible (priorizando almacenamiento antes que brotes en el suelo).
    pub fn consume_tree_sapling(&mut self) -> bool {
        let target_idx = self
            .floor_items
            .iter()
            .enumerate()
            .filter(|(_, it)| it.amount > 0 && it.kind == FloorItemKind::TreeSapling)
            .min_by_key(|(_, it)| if it.in_storage { 0u8 } else { 1u8 })
            .map(|(idx, _)| idx);
        if let Some(idx) = target_idx {
            self.floor_items[idx].amount -= 1;
            self.floor_items.retain(|it| it.amount > 0);
            self.recount_storage_totals();
            true
        } else {
            false
        }
    }

    /// Devuelve la cantidad total de semillas disponibles (almacenadas o en el piso) para un cultivo.
    pub fn seed_count_for(&self, crop: CropKind) -> i32 {
        self.floor_items
            .iter()
            .filter(|it| it.amount > 0 && it.kind.is_seed_for(crop))
            .map(|it| it.amount)
            .sum()
    }

    /// Consume 1 semilla del cultivo indicado (priorizando almacenamiento antes que sacos en el suelo).
    pub fn consume_crop_seed(&mut self, crop: CropKind) -> bool {
        if self.seed_count_for(crop) <= 0 {
            return false;
        }
        let target_idx = self
            .floor_items
            .iter()
            .enumerate()
            .filter(|(_, it)| it.amount > 0 && it.kind.is_seed_for(crop))
            .min_by_key(|(_, it)| if it.in_storage { 0u8 } else { 1u8 })
            .map(|(idx, _)| idx);
        if let Some(idx) = target_idx {
            self.floor_items[idx].amount -= 1;
            self.floor_items.retain(|it| it.amount > 0);
            self.recount_storage_totals();
            true
        } else {
            false
        }
    }

    /// Coloca automáticamente una zona de almacenamiento aleatoria 3x2 en terreno firme disponible.
    pub fn place_random_storage_zone(&mut self) -> bool {
        let mut rng = Rng::new(self.seed ^ self.tick_count ^ 0x9E37);
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as i32;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as i32;
        let radius = (self.grid_w as i32 / 4).max(6);

        for _ in 0..80 {
            let cx =
                (rx_tile + rng.range_i32(-radius, radius + 1)).clamp(2, self.grid_w as i32 - 4);
            let cy =
                (ry_tile + rng.range_i32(-radius, radius + 1)).clamp(2, self.grid_h as i32 - 4);
            let mut valid = true;
            for dy in 0..2 {
                for dx in 0..3 {
                    let gx = (cx + dx) as usize;
                    let gy = (cy + dy) as usize;
                    let idx = gy * self.grid_w + gx;
                    if self.tiles[idx].kind == TileKind::Sea
                        || self.walls[idx].state != WallState::None
                        || self.farm_plots[idx].active
                        || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
                        || (gx as i32 == rx_tile && gy as i32 == ry_tile)
                    {
                        valid = false;
                        break;
                    }
                }
                if !valid {
                    break;
                }
            }
            if valid {
                for dy in 0..2 {
                    for dx in 0..3 {
                        self.set_storage_zone_tile((cx + dx) as usize, (cy + dy) as usize, true);
                    }
                }
                return true;
            }
        }
        false
    }

    /// Busca una posición libre dentro de alguna zona de almacenamiento en O(N) sin ordenar todo el tablero.
    pub fn find_storage_drop_spot(&self, near_x: f32, near_y: f32) -> Option<(f32, f32)> {
        if self.storage_cells_count <= 0 {
            return None;
        }
        let mut best_d2 = f32::MAX;
        let mut best_pos: Option<(f32, f32)> = None;

        for gy in 0..self.grid_h {
            for gx in 0..self.grid_w {
                if !self.storage_zones[gy * self.grid_w + gx] {
                    continue;
                }
                let wx = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let wy = (gy as f32 + 0.5) * TILE_SIZE as f32;
                let mut count_here = 0usize;
                for it in &self.floor_items {
                    if (it.x - wx).abs() < 26.0 && (it.y - wy).abs() < 26.0 {
                        count_here += 1;
                        if count_here >= 3 {
                            break;
                        }
                    }
                }
                if count_here >= 3 {
                    continue;
                }
                let (off_x, off_y) = match count_here {
                    0 => (-12.0, -6.0),
                    1 => (12.0, -6.0),
                    _ => (0.0, 10.0),
                };
                let tx = wx + off_x;
                let ty = wy + off_y;
                let d2 = (tx - near_x).powi(2) + (ty - near_y).powi(2);
                if d2 < best_d2 {
                    best_d2 = d2;
                    best_pos = Some((tx, ty));
                }
            }
        }
        best_pos
    }

    /// Marca o elimina designaciones: tala (mode=1), minado (mode=2), corte de arbustos (mode=3) o desmarca (mode=0).
    pub fn designate_at_world(&mut self, wx: f32, wy: f32, mode: u8) -> bool {
        let mut changed = false;
        let radius_sq = 38.0 * 38.0;
        for prop in &mut self.props {
            let dx = prop.x - wx;
            let dy = (prop.y - 12.0) - wy;
            if dx * dx + dy * dy > radius_sq {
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
        if changed {
            self.recount_storage_totals();
        }
        changed
    }
}
