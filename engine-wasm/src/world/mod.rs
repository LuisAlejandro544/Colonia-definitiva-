// world/mod.rs — Módulo raíz del mundo modularizado de Silt & Raíz.
// Reúne generación por biomas (`worldgen`), zonas y carpintería (`zones`), navegación (`pathfinding`),
// conteo/inventario (`inventory`), simulación física (`sim`), renderizado 2.5D (`render`) y tipos (`types`).

pub mod focus;
mod inventory;
pub mod pathfinding;
pub mod render;
pub mod save_load;
pub mod sim;
pub mod types;
pub mod worldgen;
pub mod zones;

#[cfg(test)]
mod tests;

use std::collections::VecDeque;

use crate::pixel_art::PixelAtlas;

pub use focus::*;
pub use types::*;

/// Estado integral de la colonia en Rust WebAssembly.
pub struct World {
    pub seed: u64,
    pub biome_guide: u8,
    pub colony_name: String,
    pub biome: BiomeArchetype,
    pub map_size_code: u8,
    pub grid_w: usize,
    pub grid_h: usize,

    pub tiles: Vec<TileCell>,
    pub storage_zones: Vec<bool>,
    pub walls: Vec<WallCell>,
    pub floors: Vec<FloorCell>,
    pub farm_plots: Vec<FarmCell>,
    pub structures: Vec<StructureCell>,
    pub sapling_plots: Vec<SaplingCell>,
    pub benches: Vec<CarpenterBench>,
    pub next_bench_id: u32,
    pub props: Vec<WorldProp>,
    pub floor_items: Vec<FloorItem>,
    pub next_item_id: u32,
    pub colonists: Vec<Colonist>,
    pub atlas: PixelAtlas,
    pub particles: Vec<Particle>,
    pub particle_cursor: usize,

    pub refuge_x: f32,
    pub refuge_y: f32,

    // Totales almacenados en zonas + contadores de construcción y producción
    pub wood: i32,
    pub wood_oak: i32,
    pub wood_pine: i32,
    pub wood_willow: i32,
    pub wood_palm: i32,
    pub sticks: i32,
    pub stone: i32,
    pub coal: i32,
    pub food: i32,
    pub potatoes: i32,
    pub carrots: i32,
    pub potato_seeds: i32,
    pub carrot_seeds: i32,
    pub tree_saplings: i32,
    pub planks: i32,
    pub stone_bricks: i32,
    pub cups: i32,
    pub buckets: i32,
    pub crafted_doors: i32,
    pub barrels: i32,
    pub crafted_furnaces: i32,
    pub crafted_statues: i32,
    pub loose_items_count: i32,
    pub stored_items_count: i32,
    pub storage_cells_count: i32,
    pub designated_trees_count: i32,
    pub designated_ores_count: i32,
    pub designated_shrubs_count: i32,
    pub wall_blueprints_count: i32,
    pub built_walls_count: i32,
    pub door_blueprints_count: i32,
    pub built_doors_count: i32,
    pub floor_blueprints_count: i32,
    pub built_floors_count: i32,
    pub bench_blueprints_count: i32,
    pub built_benches_count: i32,
    pub mason_bench_blueprints_count: i32,
    pub built_mason_benches_count: i32,
    pub furnace_blueprints_count: i32,
    pub built_furnaces_count: i32,
    pub statue_blueprints_count: i32,
    pub built_statues_count: i32,
    pub craft_tasks_count: i32,
    pub farm_cells_count: i32,
    pub farm_tasks_count: i32,
    pub sapling_tasks_count: i32,
    pub planted_saplings_count: i32,

    pub cycle: i32,
    pub time_of_day: f32, // 0.0 .. 1.0
    pub sim_time: f32,
    pub tick_count: u64,

    pub sea_level: f32,
    pub forest_density: f32,
    pub stone_density: f32,

    pub cam_x: f32,
    pub cam_y: f32,
    pub zoom: f32,
    pub selected_colonist_id: Option<u32>,
    pub selected_prop_id: Option<u32>,
    pub selected_item_id: Option<u32>,
    pub selected_farm_tile: Option<usize>,
    pub selected_bench_id: Option<u32>,
    pub selected_wall_tile: Option<usize>,
    pub selected_floor_tile: Option<usize>,
    pub selected_structure_tile: Option<usize>,
    pub drag_preview: DragPreviewState,
    pub bench_placement_rotation: u8,

    pub leader_criterion: LeaderCriterion,
    pub leader_id: Option<u32>,
    pub focus_tree: FocusTreeState,

    pub framebuffer: Vec<u8>,
    pub fb_w: usize,
    pub fb_h: usize,

    // Búferes reutilizables sin asignaciones por frame en móvil y PC
    pub(in crate::world) bfs_parent: Vec<i32>,
    pub(in crate::world) bfs_queue: VecDeque<i32>,
    pub(in crate::world) waypoints_scratch: Vec<(f32, f32)>,
    pub(in crate::world) draw_list_scratch: Vec<(f32, u8, usize)>,
}

impl World {
    pub fn new(seed: u64, fb_w: usize, fb_h: usize) -> Self {
        Self::new_with_config(seed, 1, "Nueva Colonia".to_string(), fb_w, fb_h)
    }

    pub fn new_with_config(
        seed: u64,
        map_size_code: u8,
        colony_name: String,
        fb_w: usize,
        fb_h: usize,
    ) -> Self {
        Self::new_with_guided_config(seed, map_size_code, 0, colony_name, fb_w, fb_h)
    }

    pub fn new_with_guided_config(
        seed: u64,
        map_size_code: u8,
        biome_guide: u8,
        colony_name: String,
        fb_w: usize,
        fb_h: usize,
    ) -> Self {
        let (gw, gh, _) = map_dimensions_for_code(map_size_code);
        let guide = biome_guide.min(6);
        let biome = BiomeArchetype::from_seed_and_guide(seed, guide);
        let mut w = Self {
            seed,
            biome_guide: guide,
            colony_name: if colony_name.trim().is_empty() {
                "Nueva Colonia".to_string()
            } else {
                colony_name.trim().to_string()
            },
            biome,
            map_size_code,
            grid_w: gw,
            grid_h: gh,
            tiles: Vec::with_capacity(gw * gh),
            storage_zones: vec![false; gw * gh],
            walls: vec![WallCell::default(); gw * gh],
            floors: vec![FloorCell::default(); gw * gh],
            farm_plots: vec![FarmCell::default(); gw * gh],
            structures: vec![StructureCell::default(); gw * gh],
            sapling_plots: vec![SaplingCell::default(); gw * gh],
            benches: Vec::new(),
            next_bench_id: 1,
            props: Vec::new(),
            floor_items: Vec::new(),
            next_item_id: 1,
            colonists: Vec::new(),
            atlas: PixelAtlas::generate(seed),
            particles: vec![Particle::default(); 180],
            particle_cursor: 0,
            refuge_x: (gw as f32 * 0.5) * TILE_SIZE as f32,
            refuge_y: (gh as f32 * 0.5) * TILE_SIZE as f32,
            wood: 0,
            wood_oak: 0,
            wood_pine: 0,
            wood_willow: 0,
            wood_palm: 0,
            sticks: 0,
            stone: 0,
            coal: 0,
            food: 0,
            potatoes: 0,
            carrots: 0,
            potato_seeds: 0,
            carrot_seeds: 0,
            tree_saplings: 0,
            planks: 0,
            stone_bricks: 0,
            cups: 0,
            buckets: 0,
            crafted_doors: 0,
            barrels: 0,
            crafted_furnaces: 0,
            crafted_statues: 0,
            loose_items_count: 0,
            stored_items_count: 0,
            storage_cells_count: 0,
            designated_trees_count: 0,
            designated_ores_count: 0,
            designated_shrubs_count: 0,
            wall_blueprints_count: 0,
            built_walls_count: 0,
            door_blueprints_count: 0,
            built_doors_count: 0,
            floor_blueprints_count: 0,
            built_floors_count: 0,
            bench_blueprints_count: 0,
            built_benches_count: 0,
            mason_bench_blueprints_count: 0,
            built_mason_benches_count: 0,
            furnace_blueprints_count: 0,
            built_furnaces_count: 0,
            statue_blueprints_count: 0,
            built_statues_count: 0,
            craft_tasks_count: 0,
            farm_cells_count: 0,
            farm_tasks_count: 0,
            sapling_tasks_count: 0,
            planted_saplings_count: 0,
            cycle: 1,
            time_of_day: 0.22,
            sim_time: 0.0,
            tick_count: 0,
            sea_level: 0.28,
            forest_density: 0.58,
            stone_density: 0.50,
            cam_x: (gw as f32 * 0.5) * TILE_SIZE as f32,
            cam_y: (gh as f32 * 0.5) * TILE_SIZE as f32,
            zoom: 1.0,
            selected_colonist_id: None,
            selected_prop_id: None,
            selected_item_id: None,
            selected_farm_tile: None,
            selected_bench_id: None,
            selected_wall_tile: None,
            selected_floor_tile: None,
            selected_structure_tile: None,
            drag_preview: DragPreviewState::default(),
            bench_placement_rotation: 0,
            leader_criterion: LeaderCriterion::Strongest,
            leader_id: None,
            focus_tree: FocusTreeState::new_default(),
            framebuffer: vec![0; fb_w.max(1) * fb_h.max(1) * 4],
            fb_w: fb_w.max(1),
            fb_h: fb_h.max(1),
            bfs_parent: vec![-1; gw * gh],
            bfs_queue: VecDeque::with_capacity(512),
            waypoints_scratch: Vec::with_capacity(16),
            draw_list_scratch: Vec::with_capacity(256),
        };
        w.regenerate_with_guided_config(seed, map_size_code, guide, w.colony_name.clone());
        w
    }

    pub fn resize_framebuffer(&mut self, w: usize, h: usize) {
        let nw = w.max(64);
        let nh = h.max(64);
        if nw != self.fb_w || nh != self.fb_h {
            self.fb_w = nw;
            self.fb_h = nh;
            self.framebuffer.resize(nw * nh * 4, 0);
        }
    }
}
