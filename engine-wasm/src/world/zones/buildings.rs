// world/zones/buildings.rs — Planos de construcción, talleres y estructuras:
// muros, puertas conectables NESW, suelos de tablones, mesas de Carpintero/Cantero, hornos y estatuas.

use super::super::types::{
    BenchKind, BenchState, CarpenterBench, CraftRecipe, FloorCell, FloorState, StructureCell,
    StructureState, WallCell, WallState, TILE_SIZE,
};
use super::super::World;

impl World {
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
        if self.tiles[idx].kind.is_water()
            || self.walls[idx].state != WallState::None
            || self.storage_zones[idx]
            || self.farm_plots[idx].active
            || self.has_blocking_structure_or_sapling(idx)
            || self.benches.iter().any(|b| b.gx == gx && b.gy == gy)
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        let max_dur = if state == WallState::DoorBlueprint {
            220
        } else {
            260
        };
        self.walls[idx] = WallCell {
            state,
            progress: 0.0,
            durability: 0,
            max_durability: max_dur,
            delivered_materials: 0,
            delivered_door: false,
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
        if self.tiles[idx].kind.is_water()
            || self.floors[idx].state != FloorState::None
            || self.walls[idx].state == WallState::WoodWall
            || self.farm_plots[idx].active
            || self
                .sapling_plots
                .get(idx)
                .is_some_and(|sp| sp.active)
            || self.is_refuge_tile(gx, gy)
        {
            return false;
        }
        self.floors[idx] = FloorCell {
            state: FloorState::WoodPlankBlueprint,
            progress: 0.0,
            durability: 0,
            max_durability: 180,
            delivered_materials: 0,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Define la orientación inicial (0=Sur, 1=Este, 2=Norte, 3=Oeste) al colocar nuevas mesas.
    pub fn set_bench_placement_rotation(&mut self, rot: u8) {
        self.bench_placement_rotation = rot % 4;
    }

    /// Rota 90° en sentido horario una mesa artesanal (plano o construida) ya ubicada en el mapa.
    pub fn rotate_bench(&mut self, bench_id: u32) -> bool {
        let Some(bench) = self.benches.iter_mut().find(|b| b.id == bench_id) else {
            return false;
        };
        bench.rotation = (bench.rotation + 1) % 4;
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
        if self.tiles[idx].kind.is_water()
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
            rotation: self.bench_placement_rotation % 4,
            state: BenchState::Blueprint,
            build_progress: 0.0,
            build_delivered: 0,
            craft_progress: 0.0,
            craft_input_stock: 0,
            craft_input_kind: None,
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
        if self.tiles[idx].kind.is_water()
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
            delivered_materials: 0,
            reserved_by: None,
        };
        self.recount_storage_totals();
        true
    }

    /// Cambia la receta activa de una Mesa artesanal devolviendo al suelo insumos incompatibles ya depositados.
    pub fn set_bench_recipe(&mut self, bench_id: u32, recipe_code: u8) -> bool {
        let mut eject_drop: Option<(super::super::types::FloorItemKind, f32, f32, i32)> = None;
        {
            let Some(bench) = self.benches.iter_mut().find(|b| b.id == bench_id) else {
                return false;
            };
            let recipe = CraftRecipe::from_u8(recipe_code);
            if recipe.bench_kind() != bench.kind {
                return false;
            }
            if bench.active_recipe != recipe {
                if bench.craft_input_stock > 0
                    && let Some(prev_kind) = bench.craft_input_kind
                    && !recipe.matches_ingredient(prev_kind)
                {
                    eject_drop = Some((
                        prev_kind,
                        bench.x + 12.0,
                        bench.y + 12.0,
                        bench.craft_input_stock,
                    ));
                    bench.craft_input_stock = 0;
                    bench.craft_input_kind = None;
                }
                bench.active_recipe = recipe;
                bench.craft_progress = 0.0;
            }
        }
        if let Some((k, dx, dy, amt)) = eject_drop {
            self.spawn_floor_item(k, dx, dy, amt, false);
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
}
