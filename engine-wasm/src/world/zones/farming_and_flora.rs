// world/zones/farming_and_flora.rs — Parcelas de cultivo (Papas/Zanahorias) y siembra forestal persistente:
// asignación de zonas, búsqueda BFS de parcelas contiguas y cambio de cultivo en bloque.

use std::collections::VecDeque;

use super::super::types::{
    CropKind, CropStage, FarmCell, FloorState, SaplingCell, TileBiome, TileKind, WallState,
};
use super::super::World;

impl World {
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

    /// Devuelve cuántas losetas agrícolas contiguas forman una misma parcela.
    pub fn count_connected_farm_cells(&self, start_idx: usize) -> usize {
        self.collect_connected_farm_tiles(start_idx).len()
    }
}
