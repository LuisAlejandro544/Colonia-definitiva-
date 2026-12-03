// world/zones.rs — Gestión de zonas de almacenamiento, parcelas agrícolas (BFS unificado),
// planos de muros, puertas, suelos de tablones, mesas del carpintero, consumo de stock y designaciones.

use std::collections::VecDeque;

use crate::noise::Rng;

use super::types::{
    BenchState, CarpenterBench, CraftRecipe, CropKind, CropStage, FarmCell, FloorCell, FloorItem,
    FloorItemKind, FloorState, ProfessionKind, PropKind, TileBiome, TileKind, WallCell, WallState,
    TILE_SIZE,
};
use super::World;

impl World {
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
        self.floor_items.push(FloorItem {
            id,
            kind,
            x,
            y,
            amount,
            in_storage,
            reserved_by: None,
        });
        id
    }

    fn is_refuge_tile(&self, gx: usize, gy: usize) -> bool {
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as usize;
        gx == rx_tile && gy == ry_tile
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

    /// Coloca un plano de pared de madera en la loseta indicada.
    pub fn set_wall_blueprint_tile(&mut self, gx: usize, gy: usize) -> bool {
        self.set_wall_or_door_blueprint(gx, gy, WallState::WoodBlueprint)
    }

    /// Coloca un plano de puerta de madera transitable (se conecta a muros adyacentes).
    pub fn set_door_blueprint_tile(&mut self, gx: usize, gy: usize) -> bool {
        self.set_wall_or_door_blueprint(gx, gy, WallState::DoorBlueprint)
    }

    fn set_wall_or_door_blueprint(&mut self, gx: usize, gy: usize, state: WallState) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind == TileKind::Sea
            || self.walls[idx].state != WallState::None
            || self.storage_zones[idx]
            || self.farm_plots[idx].active
            || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        self.walls[idx] = WallCell {
            state,
            progress: 0.0,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Coloca un plano de suelo de tablones de madera (2 Tablones; acelera paso +25% y evita barro).
    pub fn set_floor_blueprint_tile(&mut self, gx: usize, gy: usize) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind == TileKind::Sea
            || self.floors[idx].state != FloorState::None
            || self.walls[idx].state == WallState::WoodWall
            || self.farm_plots[idx].active
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        self.floors[idx] = FloorCell {
            state: FloorState::WoodPlankBlueprint,
            progress: 0.0,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Coloca un plano de Mesa del Carpintero (cuesta 6 de madera construirla).
    pub fn set_carpenter_bench_tile(&mut self, gx: usize, gy: usize) -> Option<u32> {
        if gx >= self.grid_w || gy >= self.grid_h {
            return None;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind == TileKind::Sea
            || self.walls[idx].state != WallState::None
            || self.storage_zones[idx]
            || self.farm_plots[idx].active
            || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
            || self.is_refuge_tile(gx, gy)
        {
            return None;
        }
        let id = self.next_bench_id;
        self.next_bench_id = self.next_bench_id.wrapping_add(1);
        self.benches.push(CarpenterBench {
            id,
            gx,
            gy,
            x: (gx as f32 + 0.5) * TILE_SIZE as f32,
            y: (gy as f32 + 0.5) * TILE_SIZE as f32,
            state: BenchState::Blueprint,
            build_progress: 0.0,
            craft_progress: 0.0,
            active_recipe: CraftRecipe::Planks,
            auto_craft: true,
            queued_orders: 2,
            reserved_by: None,
        });
        self.recount_storage_totals();
        Some(id)
    }

    /// Cambia la receta activa de una Mesa del Carpintero y reinicia el avance parcial.
    pub fn set_bench_recipe(&mut self, bench_id: u32, recipe_code: u8) -> bool {
        let Some(bench) = self.benches.iter_mut().find(|b| b.id == bench_id) else {
            return false;
        };
        let recipe = CraftRecipe::from_u8(recipe_code);
        if bench.active_recipe != recipe {
            bench.active_recipe = recipe;
            bench.craft_progress = 0.0;
        }
        self.recount_storage_totals();
        true
    }

    /// Añade encargos manuales a la cola de producción de una Mesa del Carpintero.
    pub fn queue_bench_order(&mut self, bench_id: u32, delta: i32) -> bool {
        let Some(bench) = self.benches.iter_mut().find(|b| b.id == bench_id) else {
            return false;
        };
        bench.queued_orders = (bench.queued_orders + delta).clamp(0, 99);
        self.recount_storage_totals();
        true
    }

    /// Alterna producción automática continua en una Mesa del Carpintero.
    pub fn toggle_bench_auto(&mut self, bench_id: u32) -> bool {
        let Some(bench) = self.benches.iter_mut().find(|b| b.id == bench_id) else {
            return false;
        };
        bench.auto_craft = !bench.auto_craft;
        self.recount_storage_totals();
        true
    }

    /// Marca una celda como zona de cultivo de Papas o Zanahorias (solo sobre Tierra firme libre).
    pub fn set_farm_zone_tile(&mut self, gx: usize, gy: usize, crop: CropKind) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind != TileKind::Earth
            || self.walls[idx].state != WallState::None
            || self.storage_zones[idx]
            || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        if self.farm_plots[idx].active {
            if self.farm_plots[idx].crop == crop {
                return false;
            }
            self.farm_plots[idx].crop = crop;
            if self.farm_plots[idx].stage != CropStage::Untilled {
                self.farm_plots[idx].stage = CropStage::Untilled;
                self.farm_plots[idx].growth = 0.0;
            }
            self.farm_plots[idx].reserved_by = None;
            self.recount_storage_totals();
            return true;
        }
        self.farm_plots[idx] = FarmCell {
            active: true,
            crop,
            stage: CropStage::Untilled,
            growth: 0.0,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// BFS compartido para obtener todas las celdas contiguas de una parcela agrícola.
    fn collect_connected_farm_tiles(&self, start_idx: usize) -> Vec<usize> {
        if start_idx >= self.farm_plots.len() || !self.farm_plots[start_idx].active {
            return Vec::new();
        }
        let gw = self.grid_w;
        let gh = self.grid_h;
        let mut visited = vec![false; gw * gh];
        let mut q = VecDeque::new();
        let mut out = Vec::new();
        visited[start_idx] = true;
        q.push_back(start_idx);

        while let Some(cur) = q.pop_front() {
            out.push(cur);
            let cx = cur % gw;
            let cy = cur / gw;
            for (dx, dy) in [(1isize, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = cx as isize + dx;
                let ny = cy as isize + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < gw && (ny as usize) < gh {
                    let nidx = ny as usize * gw + nx as usize;
                    if !visited[nidx] && self.farm_plots[nidx].active {
                        visited[nidx] = true;
                        q.push_back(nidx);
                    }
                }
            }
        }
        out
    }

    /// Cambia el cultivo (Papas/Zanahorias) en una celda o en toda la zona contigua de cultivo.
    pub fn set_farm_zone_crop(
        &mut self,
        tile_idx: usize,
        crop: CropKind,
        apply_connected: bool,
    ) -> bool {
        if tile_idx >= self.farm_plots.len() || !self.farm_plots[tile_idx].active {
            return false;
        }
        let targets = if apply_connected {
            self.collect_connected_farm_tiles(tile_idx)
        } else {
            vec![tile_idx]
        };
        let mut changed = false;
        for idx in targets {
            if self.farm_plots[idx].crop != crop || !apply_connected {
                if self.farm_plots[idx].crop != crop {
                    self.farm_plots[idx].crop = crop;
                    if self.farm_plots[idx].stage != CropStage::Untilled {
                        self.farm_plots[idx].stage = CropStage::Untilled;
                        self.farm_plots[idx].growth = 0.0;
                    }
                    self.farm_plots[idx].reserved_by = None;
                    changed = true;
                }
            }
        }
        if changed {
            self.recount_storage_totals();
        }
        changed || !apply_connected
    }

    pub fn count_connected_farm_cells(&self, start_idx: usize) -> usize {
        self.collect_connected_farm_tiles(start_idx).len()
    }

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
            let st = self.walls[idx].state;
            self.walls[idx] = WallCell::default();
            if st == WallState::WoodWall {
                self.spawn_floor_item(FloorItemKind::Wood, wx, wy, 2, false);
            } else if st == WallState::WoodDoor {
                self.spawn_floor_item(FloorItemKind::WoodenDoor, wx, wy, 1, false);
            }
            changed = true;
        }
        if self.floors[idx].state != FloorState::None {
            let was_built = self.floors[idx].state == FloorState::WoodPlank;
            self.floors[idx] = FloorCell::default();
            if was_built {
                self.spawn_floor_item(FloorItemKind::Plank, wx, wy, 1, false);
            }
            changed = true;
        }
        if let Some(pos) = self.benches.iter().position(|b| b.gx == gx && b.gy == gy) {
            let removed = self.benches.remove(pos);
            if self.selected_bench_id == Some(removed.id) {
                self.selected_bench_id = None;
            }
            if removed.state == BenchState::Built {
                self.spawn_floor_item(FloorItemKind::Wood, wx, wy, 4, false);
            }
            changed = true;
        }
        if changed {
            self.recount_storage_totals();
        }
        changed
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

    /// Devuelve el nombre del bioma regional bajo la cámara actual.
    pub fn camera_biome_label(&self) -> &'static str {
        let gx = ((self.cam_x / TILE_SIZE as f32).floor() as isize)
            .clamp(0, self.grid_w as isize - 1) as usize;
        let gy = ((self.cam_y / TILE_SIZE as f32).floor() as isize)
            .clamp(0, self.grid_h as isize - 1) as usize;
        let cell = self.tiles[gy * self.grid_w + gx];
        if cell.biome == TileBiome::DeepSea {
            self.biome.label_es()
        } else {
            cell.biome.label_es()
        }
    }

    /// Calcula la máscara de conexión cardinal (N=1, E=2, S=4, O=8) para unir paredes y puertas adyacentes.
    pub fn wall_connection_mask(&self, gx: usize, gy: usize, include_blueprints: bool) -> u8 {
        let is_conn = |x: usize, y: usize| -> bool {
            self.walls[y * self.grid_w + x].connects_wall(include_blueprints)
        };
        let mut mask = 0u8;
        if gy > 0 && is_conn(gx, gy - 1) {
            mask |= 1;
        }
        if gx + 1 < self.grid_w && is_conn(gx + 1, gy) {
            mask |= 2;
        }
        if gy + 1 < self.grid_h && is_conn(gx, gy + 1) {
            mask |= 4;
        }
        if gx > 0 && is_conn(gx - 1, gy) {
            mask |= 8;
        }
        mask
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

    pub fn toggle_colonist_profession(&mut self, colonist_id: u32, prof_code: u8) -> bool {
        let Some(kind) = ProfessionKind::from_u8(prof_code) else {
            return false;
        };
        if let Some(col) = self.colonists.iter_mut().find(|c| c.id == colonist_id) {
            col.toggle_profession(kind)
        } else {
            false
        }
    }
}
