// world/zones.rs — Gestión de zonas de almacenamiento, parcelas agrícolas (BFS unificado),
// planos de muros, puertas, suelos de tablones, mesas del carpintero, consumo de stock y designaciones.

use std::collections::VecDeque;

use crate::noise::Rng;

use super::types::{
    BenchKind, BenchState, CarpenterBench, CraftRecipe, CropKind, CropStage, FarmCell, FloorCell,
    FloorItem, FloorItemKind, FloorState, ProfessionKind, PropKind, SaplingCell, StructureCell,
    StructureState, TileBiome, TileKind, WallCell, WallState, TILE_SIZE,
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

    /// Devuelve verdadero si existe actualmente un árbol maduro vivo sobre la loseta `(gx, gy)`.
    pub fn has_tree_on_tile(&self, gx: usize, gy: usize) -> bool {
        self.props.iter().any(|p| {
            p.kind == PropKind::Tree
                && p.amount > 0
                && (p.x / TILE_SIZE as f32).floor() as usize == gx
                && (p.y / TILE_SIZE as f32).floor() as usize == gy
        })
    }

    fn is_refuge_tile(&self, gx: usize, gy: usize) -> bool {
        let rx_tile = (self.refuge_x / TILE_SIZE as f32).floor() as usize;
        let ry_tile = (self.refuge_y / TILE_SIZE as f32).floor() as usize;
        gx == rx_tile && gy == ry_tile
    }

    fn has_blocking_structure_or_sapling(&self, idx: usize) -> bool {
        self.structures
            .get(idx)
            .map_or(false, |s| s.state != StructureState::None)
            || self
                .sapling_plots
                .get(idx)
                .map_or(false, |sp| sp.active)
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
            || self.has_blocking_structure_or_sapling(idx)
            || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        let max_dur = if state == WallState::DoorBlueprint { 220 } else { 260 };
        self.walls[idx] = WallCell {
            state,
            progress: 0.0,
            durability: 0,
            max_durability: max_dur,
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
            || self
                .sapling_plots
                .get(idx)
                .map_or(false, |sp| sp.active)
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        self.floors[idx] = FloorCell {
            state: FloorState::WoodPlankBlueprint,
            progress: 0.0,
            durability: 0,
            max_durability: 180,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Coloca un plano de Mesa del Carpintero (6 Madera).
    pub fn set_carpenter_bench_tile(&mut self, gx: usize, gy: usize) -> Option<u32> {
        self.set_bench_tile(gx, gy, BenchKind::Carpenter)
    }

    /// Coloca un plano de Mesa de Cantero (5 Piedra) para fabricar ladrillos, hornos y estatuas.
    pub fn set_mason_bench_tile(&mut self, gx: usize, gy: usize) -> Option<u32> {
        self.set_bench_tile(gx, gy, BenchKind::Mason)
    }

    fn set_bench_tile(&mut self, gx: usize, gy: usize, kind: BenchKind) -> Option<u32> {
        if gx >= self.grid_w || gy >= self.grid_h {
            return None;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind == TileKind::Sea
            || self.walls[idx].state != WallState::None
            || self.storage_zones[idx]
            || self.farm_plots[idx].active
            || self.has_blocking_structure_or_sapling(idx)
            || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
            || self.is_refuge_tile(gx, gy)
        {
            return None;
        }
        let id = self.next_bench_id;
        self.next_bench_id = self.next_bench_id.wrapping_add(1);
        let default_recipe = match kind {
            BenchKind::Carpenter => CraftRecipe::Planks,
            BenchKind::Mason => CraftRecipe::StoneBricks,
        };
        let max_dur = match kind {
            BenchKind::Carpenter => 240,
            BenchKind::Mason => 320,
        };
        // Sin fabricación automática ni encargos iniciales sin orden expresa del jugador
        self.benches.push(CarpenterBench {
            id,
            kind,
            gx,
            gy,
            x: (gx as f32 + 0.5) * TILE_SIZE as f32,
            y: (gy as f32 + 0.5) * TILE_SIZE as f32,
            state: BenchState::Blueprint,
            build_progress: 0.0,
            craft_progress: 0.0,
            active_recipe: default_recipe,
            auto_craft: false,
            queued_orders: 0,
            durability: 0,
            max_durability: max_dur,
            reserved_by: None,
        });
        self.recount_storage_totals();
        Some(id)
    }

    /// Coloca un plano de Horno de piedra (`is_statue=false`) o Estatua tallada (`is_statue=true`).
    pub fn set_structure_blueprint_tile(&mut self, gx: usize, gy: usize, is_statue: bool) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind == TileKind::Sea
            || self.walls[idx].state != WallState::None
            || self.storage_zones[idx]
            || self.farm_plots[idx].active
            || self.has_blocking_structure_or_sapling(idx)
            || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        let state = if is_statue {
            StructureState::StatueBlueprint
        } else {
            StructureState::FurnaceBlueprint
        };
        let max_dur = if is_statue { 500 } else { 400 };
        self.structures[idx] = StructureCell {
            state,
            progress: 0.0,
            durability: 0,
            max_durability: max_dur,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Designa una loseta de tierra libre para plantar un brote de árbol que crecerá en 3 etapas.
    pub fn set_sapling_zone_tile(&mut self, gx: usize, gy: usize, species: u8) -> bool {
        if gx >= self.grid_w || gy >= self.grid_h {
            return false;
        }
        let idx = gy * self.grid_w + gx;
        if self.tiles[idx].kind != TileKind::Earth
            || self.walls[idx].state != WallState::None
            || self.floors[idx].state != FloorState::None
            || self.storage_zones[idx]
            || self.farm_plots[idx].active
            || self.has_blocking_structure_or_sapling(idx)
            || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        let inferred_species = if species < 4 {
            species
        } else {
            match self.tiles[idx].biome {
                TileBiome::OakForest => 0,
                TileBiome::PineTaiga | TileBiome::RockyHighland => 1,
                TileBiome::WillowSwamp => 2,
                TileBiome::PalmCoast | TileBiome::DeepSea => 3,
            }
        };
        self.sapling_plots[idx] = SaplingCell {
            active: true,
            species: inferred_species,
            planted: false,
            stage: 0,
            growth: 0.0,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Cambia la receta activa de una Mesa artesanal validando que corresponda a su tipo.
    pub fn set_bench_recipe(&mut self, bench_id: u32, recipe_code: u8) -> bool {
        let Some(bench) = self.benches.iter_mut().find(|b| b.id == bench_id) else {
            return false;
        };
        let recipe = CraftRecipe::from_u8(recipe_code);
        if recipe.bench_kind() != bench.kind {
            return false;
        }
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
            || self.has_blocking_structure_or_sapling(idx)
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
            if self.selected_wall_tile == Some(idx) {
                self.selected_wall_tile = None;
            }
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
            if self.selected_floor_tile == Some(idx) {
                self.selected_floor_tile = None;
            }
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
                let refund_kind = match removed.kind {
                    BenchKind::Carpenter => FloorItemKind::Wood,
                    BenchKind::Mason => FloorItemKind::Stone,
                };
                self.spawn_floor_item(refund_kind, wx, wy, 4, false);
            }
            changed = true;
        }
        if let Some(sc) = self.structures.get_mut(idx) {
            if sc.state != StructureState::None {
                let st = sc.state;
                *sc = StructureCell::default();
                if self.selected_structure_tile == Some(idx) {
                    self.selected_structure_tile = None;
                }
                if st == StructureState::Furnace {
                    self.spawn_floor_item(FloorItemKind::FurnaceItem, wx, wy, 1, false);
                } else if st == StructureState::Statue {
                    self.spawn_floor_item(FloorItemKind::StatueItem, wx, wy, 1, false);
                }
                changed = true;
            }
        }
        if let Some(sp) = self.sapling_plots.get_mut(idx) {
            if sp.active {
                let was_planted = sp.planted;
                *sp = SaplingCell::default();
                if was_planted {
                    self.spawn_floor_item(FloorItemKind::TreeSapling, wx, wy, 1, false);
                }
                changed = true;
            }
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
