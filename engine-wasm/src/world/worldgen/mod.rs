// world/worldgen/mod.rs — Orquestador de generación procedural de mundos por semilla y guía:
// coordina elevación, lagos, biomas, vegetación, menas, objetos iniciales, colonos y liderazgo.

mod biomes_and_flora;
mod spawns;
mod terrain;

use crate::noise::Rng;
use crate::pixel_art::PixelAtlas;

use super::focus::FocusTreeState;
use super::types::{
    map_dimensions_for_code, BiomeArchetype, DragPreviewState, FarmCell, FloorCell, SaplingCell,
    StructureCell, TileKind, WallCell, TILE_SIZE,
};
use super::World;

use biomes_and_flora::{assign_biomes_and_variants, populate_world_props};
use spawns::{spawn_initial_colonists, spawn_starter_items};
use terrain::{generate_elevation_and_lakes, WorldGenContext};

impl World {
    /// Regenera el mundo manteniendo tamaño, guía de bioma y nombre actuales con una nueva semilla.
    pub fn regenerate(&mut self, seed: u64) {
        let code = self.map_size_code;
        let guide = self.biome_guide;
        let name = self.colony_name.clone();
        self.regenerate_with_guided_config(seed, code, guide, name);
    }

    /// Reconstruye el mundo completo manteniendo compatibilidad con firma clásica (guía aleatoria `0`).
    pub fn regenerate_with_config(&mut self, seed: u64, map_size_code: u8, colony_name: String) {
        self.regenerate_with_guided_config(seed, map_size_code, 0, colony_name);
    }

    /// Reconstruye el mundo completo usando semilla, tamaño (0..=3), guía opcional (0..=6) y nombre.
    pub fn regenerate_with_guided_config(
        &mut self,
        seed: u64,
        map_size_code: u8,
        biome_guide: u8,
        colony_name: String,
    ) {
        let (gw, gh, _) = map_dimensions_for_code(map_size_code);
        self.seed = seed;
        self.biome_guide = biome_guide.min(6);
        self.biome = BiomeArchetype::from_seed_and_guide(seed, self.biome_guide);
        self.map_size_code = map_size_code;
        self.grid_w = gw;
        self.grid_h = gh;
        if !colony_name.trim().is_empty() {
            self.colony_name = colony_name.trim().to_string();
        }

        self.atlas = PixelAtlas::generate(seed);
        self.tiles.clear();
        self.tiles.reserve(gw * gh);
        self.storage_zones = vec![false; gw * gh];
        self.walls = vec![WallCell::default(); gw * gh];
        self.floors = vec![FloorCell::default(); gw * gh];
        self.farm_plots = vec![FarmCell::default(); gw * gh];
        self.structures = vec![StructureCell::default(); gw * gh];
        self.sapling_plots = vec![SaplingCell::default(); gw * gh];
        self.benches.clear();
        self.next_bench_id = 1;
        self.bfs_parent.resize(gw * gh, -1);
        self.props.clear();
        self.floor_items.clear();
        self.next_item_id = 1;
        self.colonists.clear();
        self.cycle = 1;
        self.time_of_day = 0.22;
        self.sim_time = 0.0;
        self.tick_count = 0;

        let mut rng = Rng::new(seed ^ 0xCAFE_BABE);

        let (base_sea, base_forest, base_stone, freq_scale, moisture_bias, lake_target) =
            match self.biome {
                BiomeArchetype::TemperateContinent => {
                    (0.24 + rng.next_f32() * 0.07, 0.72, 0.42, 0.088, 0.04, 2)
                }
                BiomeArchetype::MountainRidge => {
                    (0.22 + rng.next_f32() * 0.06, 0.45, 0.85, 0.098, -0.04, 2)
                }
                BiomeArchetype::Archipelago => {
                    (0.42 + rng.next_f32() * 0.06, 0.56, 0.44, 0.125, 0.08, 1)
                }
                BiomeArchetype::CoastalPeninsula => {
                    (0.35 + rng.next_f32() * 0.07, 0.62, 0.52, 0.095, 0.04, 2)
                }
                BiomeArchetype::LushWetland => {
                    (0.30 + rng.next_f32() * 0.07, 0.84, 0.34, 0.102, 0.20, 4)
                }
                BiomeArchetype::AridPlateau => {
                    (0.19 + rng.next_f32() * 0.06, 0.28, 0.72, 0.092, -0.18, 1)
                }
            };
        self.sea_level = base_sea;
        self.forest_density = base_forest;
        self.stone_density = base_stone;

        let ctx = WorldGenContext {
            gw,
            gh,
            seed,
            biome: self.biome,
            map_size_code,
            coast_angle: rng.next_f32() * std::f32::consts::TAU,
            ridge_angle: rng.next_f32() * std::f32::consts::TAU,
            off_x: rng.next_f32() * 180.0,
            off_y: rng.next_f32() * 180.0,
            temp_shift: (rng.next_f32() - 0.5) * 0.24,
            moist_shift: (rng.next_f32() - 0.5) * 0.22,
            freq_scale,
            moisture_bias,
            lake_target,
        };

        let (rx_tile, ry_tile) = generate_elevation_and_lakes(self, &ctx, &mut rng);
        assign_biomes_and_variants(self, &ctx);
        populate_world_props(self, &ctx, rx_tile, ry_tile, &mut rng);
        spawn_starter_items(self, map_size_code, rx_tile, ry_tile, &mut rng);
        spawn_initial_colonists(self, seed, map_size_code, &mut rng);

        self.cam_x = self.refuge_x;
        self.cam_y = self.refuge_y;
        self.selected_colonist_id = None;
        self.selected_prop_id = None;
        self.selected_item_id = None;
        self.selected_farm_tile = None;
        self.selected_bench_id = None;
        self.selected_wall_tile = None;
        self.selected_floor_tile = None;
        self.selected_structure_tile = None;
        self.drag_preview = DragPreviewState::default();
        self.bench_placement_rotation = 0;
        self.focus_tree = FocusTreeState::new_default();
        self.elect_leader();
        self.recount_storage_totals();
    }

    /// Devuelve verdadero si alguna loseta vecina 3x3 alrededor de `(gx, gy)` es mar salado.
    pub(super) fn is_near_sea(&self, gx: usize, gy: usize) -> bool {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let nx = gx as i32 + dx;
                let ny = gy as i32 + dy;
                if nx >= 0
                    && ny >= 0
                    && (nx as usize) < self.grid_w
                    && (ny as usize) < self.grid_h
                    && self.tiles[ny as usize * self.grid_w + nx as usize].kind == TileKind::Sea
                {
                    return true;
                }
            }
        }
        false
    }

    /// Devuelve verdadero si alguna loseta vecina 3x3 alrededor de `(gx, gy)` es agua (mar o río).
    pub(super) fn is_near_water(&self, gx: usize, gy: usize) -> bool {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let nx = gx as i32 + dx;
                let ny = gy as i32 + dy;
                if nx >= 0
                    && ny >= 0
                    && (nx as usize) < self.grid_w
                    && (ny as usize) < self.grid_h
                    && self.tiles[ny as usize * self.grid_w + nx as usize]
                        .kind
                        .is_water()
                {
                    return true;
                }
            }
        }
        false
    }

    /// Devuelve verdadero si alguna loseta vecina 3x3 alrededor de `(gx, gy)` es tierra firme o piedra.
    pub(super) fn is_near_land(&self, gx: usize, gy: usize) -> bool {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let nx = gx as i32 + dx;
                let ny = gy as i32 + dy;
                if nx >= 0
                    && ny >= 0
                    && (nx as usize) < self.grid_w
                    && (ny as usize) < self.grid_h
                    && self.tiles[ny as usize * self.grid_w + nx as usize]
                        .kind
                        .is_land()
                {
                    return true;
                }
            }
        }
        false
    }

    /// Devuelve el tipo de terreno (`Sea`, `River`, `Earth`, `Stone`) en coordenadas de mundo.
    pub fn tile_at_world(&self, wx: f32, wy: f32) -> TileKind {
        let gx = (wx / TILE_SIZE as f32).floor() as i32;
        let gy = (wy / TILE_SIZE as f32).floor() as i32;
        if gx < 0 || gy < 0 || gx >= self.grid_w as i32 || gy >= self.grid_h as i32 {
            return TileKind::Sea;
        }
        self.tiles[gy as usize * self.grid_w + gx as usize].kind
    }
}
