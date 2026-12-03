// world/inventory.rs — Conteo centralizado de recursos almacenados, designaciones y
// liberación unificada de reservas activas de cada colono.

use super::types::{
    BenchKind, BenchState, CraftRecipe, CropStage, FloorItemKind, FloorState, PropKind,
    StructureState, WallState, TILE_SIZE,
};
use super::World;

impl World {
    /// Libera de forma centralizada todas las reservas activas de un colono antes de cambiar su orden.
    pub fn release_colonist_reservations(&mut self, col_idx: usize) {
        let Some(col) = self.colonists.get_mut(col_idx) else {
            return;
        };
        let cid = col.id;
        if let Some(iid) = col.target_item_id.take() {
            if let Some(it) = self.floor_items.iter_mut().find(|i| i.id == iid) {
                if it.reserved_by == Some(cid) {
                    it.reserved_by = None;
                }
            }
        }
        if let Some(widx) = col.target_wall_tile.take() {
            if let Some(wc) = self.walls.get_mut(widx) {
                if wc.reserved_by == Some(cid) {
                    wc.reserved_by = None;
                }
            }
        }
        if let Some(flidx) = col.target_floor_tile.take() {
            if let Some(fc) = self.floors.get_mut(flidx) {
                if fc.reserved_by == Some(cid) {
                    fc.reserved_by = None;
                }
            }
        }
        if let Some(bid) = col.target_bench_id.take() {
            if let Some(b) = self.benches.iter_mut().find(|b| b.id == bid) {
                if b.reserved_by == Some(cid) {
                    b.reserved_by = None;
                }
            }
        }
        if let Some(fidx) = col.target_farm_tile.take() {
            if let Some(fc) = self.farm_plots.get_mut(fidx) {
                if fc.reserved_by == Some(cid) {
                    fc.reserved_by = None;
                }
            }
        }
        if let Some(sidx) = col.target_structure_tile.take() {
            if let Some(sc) = self.structures.get_mut(sidx) {
                if sc.reserved_by == Some(cid) {
                    sc.reserved_by = None;
                }
            }
        }
        if let Some(spidx) = col.target_sapling_tile.take() {
            if let Some(sp) = self.sapling_plots.get_mut(spidx) {
                if sp.reserved_by == Some(cid) {
                    sp.reserved_by = None;
                }
            }
        }
        col.target_colonist_id = None;
    }

    /// Recalcula todos los totales de almacenamiento, construcción, cantería y reforestación.
    pub fn recount_storage_totals(&mut self) {
        let mut wood_oak = 0;
        let mut wood_pine = 0;
        let mut wood_willow = 0;
        let mut wood_palm = 0;
        let mut sticks = 0;
        let mut stone = 0;
        let mut coal = 0;
        let mut food = 0;
        let mut potatoes = 0;
        let mut carrots = 0;
        let mut potato_seeds = 0;
        let mut carrot_seeds = 0;
        let mut tree_saplings = 0;
        let mut planks = 0;
        let mut stone_bricks = 0;
        let mut cups = 0;
        let mut buckets = 0;
        let mut crafted_doors = 0;
        let mut barrels = 0;
        let mut crafted_furnaces = 0;
        let mut crafted_statues = 0;
        let mut loose = 0;
        let mut stored = 0;

        for item in &mut self.floor_items {
            let gx = (item.x / TILE_SIZE as f32).floor() as isize;
            let gy = (item.y / TILE_SIZE as f32).floor() as isize;
            let inside = gx >= 0
                && gy >= 0
                && (gx as usize) < self.grid_w
                && (gy as usize) < self.grid_h
                && self.storage_zones[(gy as usize) * self.grid_w + (gx as usize)];
            item.in_storage = inside;
            // Semillas y brotes contabilizados en todo el mapa (suelo o almacén) para permitir siembra
            match item.kind {
                FloorItemKind::PotatoSeed => potato_seeds += item.amount,
                FloorItemKind::CarrotSeed => carrot_seeds += item.amount,
                FloorItemKind::TreeSapling => tree_saplings += item.amount,
                _ => {}
            }
            if inside {
                stored += 1;
                match item.kind {
                    FloorItemKind::Wood => wood_oak += item.amount,
                    FloorItemKind::WoodPine => wood_pine += item.amount,
                    FloorItemKind::WoodWillow => wood_willow += item.amount,
                    FloorItemKind::WoodPalm => wood_palm += item.amount,
                    FloorItemKind::Sticks => sticks += item.amount,
                    FloorItemKind::Stone => stone += item.amount,
                    FloorItemKind::Coal => coal += item.amount,
                    FloorItemKind::Berries => food += item.amount,
                    FloorItemKind::Potato => {
                        potatoes += item.amount;
                        food += item.amount;
                    }
                    FloorItemKind::Carrot => {
                        carrots += item.amount;
                        food += item.amount;
                    }
                    FloorItemKind::Plank => planks += item.amount,
                    FloorItemKind::StoneBrick => stone_bricks += item.amount,
                    FloorItemKind::WoodenCup => cups += item.amount,
                    FloorItemKind::WoodenBucket => buckets += item.amount,
                    FloorItemKind::WoodenDoor => crafted_doors += item.amount,
                    FloorItemKind::WoodenBarrel => barrels += item.amount,
                    FloorItemKind::FurnaceItem => crafted_furnaces += item.amount,
                    FloorItemKind::StatueItem => crafted_statues += item.amount,
                    _ => {}
                }
            } else {
                loose += 1;
            }
        }

        self.wood_oak = wood_oak;
        self.wood_pine = wood_pine;
        self.wood_willow = wood_willow;
        self.wood_palm = wood_palm;
        self.wood = wood_oak + wood_pine + wood_willow + wood_palm;
        self.sticks = sticks;
        self.stone = stone;
        self.coal = coal;
        self.food = food;
        self.potatoes = potatoes;
        self.carrots = carrots;
        self.potato_seeds = potato_seeds;
        self.carrot_seeds = carrot_seeds;
        self.tree_saplings = tree_saplings;
        self.planks = planks;
        self.stone_bricks = stone_bricks;
        self.cups = cups;
        self.buckets = buckets;
        self.crafted_doors = crafted_doors;
        self.barrels = barrels;
        self.crafted_furnaces = crafted_furnaces;
        self.crafted_statues = crafted_statues;
        self.loose_items_count = loose;
        self.stored_items_count = stored;
        self.storage_cells_count = self.storage_zones.iter().filter(|&&v| v).count() as i32;
        self.wall_blueprints_count = self
            .walls
            .iter()
            .filter(|w| w.state == WallState::WoodBlueprint)
            .count() as i32;
        self.built_walls_count = self
            .walls
            .iter()
            .filter(|w| w.state == WallState::WoodWall)
            .count() as i32;
        self.door_blueprints_count = self
            .walls
            .iter()
            .filter(|w| w.state == WallState::DoorBlueprint)
            .count() as i32;
        self.built_doors_count = self
            .walls
            .iter()
            .filter(|w| w.state == WallState::WoodDoor)
            .count() as i32;
        self.floor_blueprints_count = self
            .floors
            .iter()
            .filter(|f| f.state == FloorState::WoodPlankBlueprint)
            .count() as i32;
        self.built_floors_count = self
            .floors
            .iter()
            .filter(|f| f.state == FloorState::WoodPlank)
            .count() as i32;
        self.bench_blueprints_count = self
            .benches
            .iter()
            .filter(|b| b.state == BenchState::Blueprint)
            .count() as i32;
        self.built_benches_count = self
            .benches
            .iter()
            .filter(|b| b.state == BenchState::Built)
            .count() as i32;
        self.mason_bench_blueprints_count = self
            .benches
            .iter()
            .filter(|b| b.kind == BenchKind::Mason && b.state == BenchState::Blueprint)
            .count() as i32;
        self.built_mason_benches_count = self
            .benches
            .iter()
            .filter(|b| b.kind == BenchKind::Mason && b.state == BenchState::Built)
            .count() as i32;
        self.furnace_blueprints_count = self
            .structures
            .iter()
            .filter(|s| s.state == StructureState::FurnaceBlueprint)
            .count() as i32;
        self.built_furnaces_count = self
            .structures
            .iter()
            .filter(|s| s.state == StructureState::Furnace)
            .count() as i32;
        self.statue_blueprints_count = self
            .structures
            .iter()
            .filter(|s| s.state == StructureState::StatueBlueprint)
            .count() as i32;
        self.built_statues_count = self
            .structures
            .iter()
            .filter(|s| s.state == StructureState::Statue)
            .count() as i32;
        self.craft_tasks_count = self
            .benches
            .iter()
            .filter(|b| {
                let need = b.active_recipe.ingredient_cost();
                let has_ing = match b.active_recipe {
                    CraftRecipe::Planks => self.wood >= need,
                    CraftRecipe::StoneBricks => self.stone >= need,
                    CraftRecipe::Furnace | CraftRecipe::Statue => self.stone_bricks >= need,
                    _ => self.planks >= need,
                };
                b.state == BenchState::Built && (b.auto_craft || b.queued_orders > 0) && has_ing
            })
            .count() as i32;
        self.farm_cells_count = self.farm_plots.iter().filter(|f| f.active).count() as i32;
        self.farm_tasks_count = self
            .farm_plots
            .iter()
            .filter(|f| {
                f.active
                    && (f.stage == CropStage::Mature
                        || (f.stage == CropStage::Untilled && self.seed_count_for(f.crop) > 0))
            })
            .count() as i32;
        self.planted_saplings_count = self
            .sapling_plots
            .iter()
            .filter(|s| s.active && s.planted)
            .count() as i32;
        self.sapling_tasks_count = if self.tree_saplings > 0 {
            self.sapling_plots
                .iter()
                .enumerate()
                .filter(|(idx, s)| {
                    s.active
                        && !s.planted
                        && !self.has_tree_on_tile(idx % self.grid_w, idx / self.grid_w)
                })
                .count() as i32
        } else {
            0
        };
        self.designated_trees_count = self
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Tree && p.designated && p.amount > 0)
            .count() as i32;
        self.designated_ores_count = self
            .props
            .iter()
            .filter(|p| {
                (p.kind == PropKind::OreVein
                    || (p.kind == PropKind::Resource && p.subtype == 1))
                    && p.designated
                    && p.amount > 0
            })
            .count() as i32;
        self.designated_shrubs_count = self
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Shrub && p.designated && p.amount > 0)
            .count() as i32;
    }
}
