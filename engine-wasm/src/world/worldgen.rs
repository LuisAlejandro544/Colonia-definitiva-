// world/gen.rs — Generación procedural de mapas por semilla y arquetipo de bioma,
// distribución de árboles, menas de roca, arbustos, herramientas y colonos con atributos únicos.

use crate::noise::{fbm_2d, hash2d, Rng};
use crate::pixel_art::{ColonistAnim, ColonistAppearance, PixelAtlas, ToolKind};

use super::focus::FocusTreeState;
use super::types::{
    map_dimensions_for_code, BiomeArchetype, Colonist, ColonistIntent, ColonistStats, FarmCell,
    FloorCell, FloorItemKind, ProfessionEntry, ProfessionKind, PropKind, TileBiome, TileCell,
    TileKind, WallCell, WorldProp, MAX_COLONIST_PROFESSIONS, TILE_SIZE,
};
use super::World;

impl World {
    pub fn regenerate(&mut self, seed: u64) {
        let code = self.map_size_code;
        let name = self.colony_name.clone();
        self.regenerate_with_config(seed, code, name);
    }

    /// Reconstruye el mundo completo a partir de semilla, tamaño (0..=3) y nombre de colonia.
    pub fn regenerate_with_config(&mut self, seed: u64, map_size_code: u8, colony_name: String) {
        let (gw, gh, _) = map_dimensions_for_code(map_size_code);
        self.seed = seed;
        self.biome = BiomeArchetype::from_seed(seed);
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

        let (base_sea, base_forest, base_stone, freq_scale, moisture_bias) = match self.biome {
            BiomeArchetype::TemperateContinent => {
                (0.14 + rng.next_f32() * 0.08, 0.72, 0.42, 0.085, 0.06)
            }
            BiomeArchetype::MountainRidge => {
                (0.16 + rng.next_f32() * 0.08, 0.42, 0.85, 0.10, -0.05)
            }
            BiomeArchetype::Archipelago => (0.40 + rng.next_f32() * 0.07, 0.56, 0.44, 0.125, 0.08),
            BiomeArchetype::CoastalPeninsula => {
                (0.31 + rng.next_f32() * 0.08, 0.62, 0.52, 0.095, 0.04)
            }
            BiomeArchetype::LushWetland => (0.25 + rng.next_f32() * 0.08, 0.82, 0.34, 0.105, 0.22),
            BiomeArchetype::AridPlateau => (0.13 + rng.next_f32() * 0.07, 0.24, 0.72, 0.09, -0.22),
        };
        self.sea_level = base_sea;
        self.forest_density = base_forest;
        self.stone_density = base_stone;

        let cx = gw as f32 * 0.5;
        let cy = gh as f32 * 0.5;
        let coast_angle = rng.next_f32() * std::f32::consts::TAU;
        let ridge_angle = rng.next_f32() * std::f32::consts::TAU;
        let off_x = rng.next_f32() * 90.0;
        let off_y = rng.next_f32() * 90.0;

        let mut land_sum_x = 0.0f32;
        let mut land_sum_y = 0.0f32;
        let mut land_count = 0usize;

        for gy in 0..gh {
            for gx in 0..gw {
                let wx = gx as f32 * freq_scale + off_x;
                let wy = gy as f32 * freq_scale + off_y;
                let warp_x = (fbm_2d(wx * 0.7, wy * 0.7, seed + 101, 3) - 0.5) * 2.4;
                let warp_y = (fbm_2d(wx * 0.7 + 19.3, wy * 0.7 + 7.1, seed + 202, 3) - 0.5) * 2.4;

                let base_n = fbm_2d(wx + warp_x, wy + warp_y, seed, 4);
                let detail_n =
                    fbm_2d(gx as f32 * 0.21 + off_x, gy as f32 * 0.21 + off_y, seed + 555, 2);
                let raw_moist = fbm_2d(
                    gx as f32 * 0.11 + warp_x * 0.4,
                    gy as f32 * 0.11 + warp_y * 0.4,
                    seed + 888,
                    3,
                );
                let moisture = (raw_moist + moisture_bias).clamp(0.0, 1.0);

                let nx = (gx as f32 - cx) / cx.max(1.0);
                let ny = (gy as f32 - cy) / cy.max(1.0);
                let dist = (nx * nx + ny * ny).sqrt();

                let raw_elev = base_n * 0.76 + detail_n * 0.24;
                let elevation = match self.biome {
                    BiomeArchetype::TemperateContinent => {
                        let edge_dip = ((dist - 0.88).max(0.0) * 1.4).min(0.32);
                        (raw_elev * 0.85 + 0.28 - edge_dip).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::MountainRidge => {
                        let proj = nx * ridge_angle.cos() + ny * ridge_angle.sin();
                        let ridge = (1.0 - (proj.abs() * 1.35)).clamp(0.0, 1.0);
                        let edge_dip = ((dist - 0.90).max(0.0) * 1.1).min(0.28);
                        (raw_elev * 0.65 + 0.24 + ridge * 0.28 - edge_dip).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::Archipelago => {
                        let multi = (fbm_2d(
                            gx as f32 * 0.08 + off_x,
                            gy as f32 * 0.08 + off_y,
                            seed + 333,
                            3,
                        ) * 0.9)
                            .clamp(0.0, 1.0);
                        let border_fade = (1.0 - (dist * 0.52).powi(2)).clamp(0.15, 1.0);
                        ((raw_elev * 0.55 + multi * 0.45) * border_fade + 0.08).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::CoastalPeninsula => {
                        let dir_val = nx * coast_angle.cos() + ny * coast_angle.sin();
                        let slope = (0.5 + dir_val * 0.48).clamp(0.0, 1.0);
                        (raw_elev * 0.62 + slope * 0.44 - 0.06).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::LushWetland => {
                        let basin = fbm_2d(
                            gx as f32 * 0.14 + off_x,
                            gy as f32 * 0.14 + off_y,
                            seed + 444,
                            3,
                        );
                        let edge_dip = ((dist - 0.92).max(0.0) * 1.1).min(0.25);
                        (raw_elev * 0.6 + basin * 0.35 + 0.15 - edge_dip).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::AridPlateau => {
                        let terrace = (raw_elev * 5.0).round() / 5.0;
                        ((raw_elev * 0.55 + terrace * 0.45) * 0.8 + 0.24).clamp(0.0, 1.0)
                    }
                };

                let stone_threshold = match self.biome {
                    BiomeArchetype::MountainRidge => 0.56,
                    BiomeArchetype::AridPlateau => 0.62,
                    BiomeArchetype::CoastalPeninsula => 0.64,
                    _ => 0.68 - (self.stone_density - 0.5) * 0.12,
                };

                let kind = if elevation < self.sea_level {
                    TileKind::Sea
                } else if elevation > stone_threshold {
                    TileKind::Stone
                } else {
                    TileKind::Earth
                };

                if kind == TileKind::Earth && gx > 3 && gy > 3 && gx + 4 < gw && gy + 4 < gh {
                    land_sum_x += gx as f32;
                    land_sum_y += gy as f32;
                    land_count += 1;
                }

                self.tiles.push(TileCell {
                    kind,
                    biome: TileBiome::OakForest,
                    variant: 0,
                    elevation,
                    moisture,
                });
            }
        }

        // Elegir claro habitable orgánico para el Refugio en terreno fértil
        let (rx_base, ry_base) = if land_count > 0 {
            let avg_x = (land_sum_x / land_count as f32).round() as i32;
            let avg_y = (land_sum_y / land_count as f32).round() as i32;
            let jitter_x = rng.range_i32(-((gw as i32 / 6).max(2)), (gw as i32 / 6).max(2) + 1);
            let jitter_y = rng.range_i32(-((gh as i32 / 6).max(2)), (gh as i32 / 6).max(2) + 1);
            (
                (avg_x + jitter_x).clamp(4, gw as i32 - 5) as usize,
                (avg_y + jitter_y).clamp(4, gh as i32 - 5) as usize,
            )
        } else {
            (gw / 2, gh / 2)
        };

        let mut rx_tile = rx_base;
        let mut ry_tile = ry_base;
        let count_earth_neighbors = |cx_t: usize, cy_t: usize| -> i32 {
            let mut earth_n = 0i32;
            for oy in -3i32..=3 {
                for ox in -3i32..=3 {
                    let nx = cx_t as i32 + ox;
                    let ny = cy_t as i32 + oy;
                    if nx >= 1 && ny >= 1 && (nx as usize) + 1 < gw && (ny as usize) + 1 < gh {
                        if self.tiles[ny as usize * gw + nx as usize].kind == TileKind::Earth {
                            earth_n += 1;
                        }
                    }
                }
            }
            earth_n
        };

        if self.tiles[ry_tile * gw + rx_tile].kind != TileKind::Earth
            || count_earth_neighbors(rx_tile, ry_tile) < 28
        {
            let mut best_score = i32::MIN;
            for gy in 5..(gh - 5) {
                for gx in 5..(gw - 5) {
                    if self.tiles[gy * gw + gx].kind == TileKind::Earth {
                        let earth_cov = count_earth_neighbors(gx, gy);
                        let dist2 = (gx as i32 - rx_base as i32).pow(2)
                            + (gy as i32 - ry_base as i32).pow(2);
                        let score = earth_cov * 16 - dist2;
                        if score > best_score {
                            best_score = score;
                            rx_tile = gx;
                            ry_tile = gy;
                        }
                    }
                }
            }
        }

        // Asegurar únicamente el núcleo habitable de 3x3 del refugio sin aplastar el terreno natural
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let tx = (rx_tile as i32 + dx).clamp(1, gw as i32 - 2) as usize;
                let ty = (ry_tile as i32 + dy).clamp(1, gh as i32 - 2) as usize;
                let idx = ty * gw + tx;
                if self.tiles[idx].kind != TileKind::Earth {
                    self.tiles[idx].kind = TileKind::Earth;
                    self.tiles[idx].elevation = (self.sea_level + 0.14).max(0.42);
                }
            }
        }
        self.refuge_x = (rx_tile as f32 + 0.5) * TILE_SIZE as f32;
        self.refuge_y = (ry_tile as f32 + 0.5) * TILE_SIZE as f32;

        // Asignar macro-biomas regionales continuos con domain warping y playas de arena costera
        for gy in 0..gh {
            for gx in 0..gw {
                let near_sea = self.is_near_sea(gx, gy);
                let near_land = self.is_near_land(gx, gy);
                let idx = gy * gw + gx;
                let cell = self.tiles[idx];

                let bw_x = (fbm_2d(gx as f32 * 0.045, gy as f32 * 0.045, seed + 1117, 2) - 0.5) * 1.4;
                let bw_y = (fbm_2d(gx as f32 * 0.045 + 13.7, gy as f32 * 0.045, seed + 1129, 2) - 0.5) * 1.4;
                let temp_n = fbm_2d(
                    gx as f32 * 0.036 + off_x * 0.25 + 11.3 + bw_x,
                    gy as f32 * 0.036 + off_y * 0.25 + bw_y,
                    seed + 1201,
                    3,
                );
                let humid_n = fbm_2d(
                    gx as f32 * 0.036 + off_x * 0.25 + bw_x * 0.8,
                    gy as f32 * 0.036 + off_y * 0.25 + 27.9 + bw_y * 0.8,
                    seed + 1409,
                    3,
                );

                let cell_biome = match cell.kind {
                    TileKind::Sea => TileBiome::DeepSea,
                    TileKind::Stone => TileBiome::RockyHighland,
                    TileKind::Earth => {
                        if near_sea || (cell.elevation < self.sea_level + 0.10 && temp_n > 0.42) {
                            TileBiome::PalmCoast
                        } else if humid_n > 0.56 || cell.moisture > 0.62 {
                            TileBiome::WillowSwamp
                        } else if temp_n < 0.46 || cell.elevation > 0.54 {
                            TileBiome::PineTaiga
                        } else {
                            TileBiome::OakForest
                        }
                    }
                };
                self.tiles[idx].biome = cell_biome;

                self.tiles[idx].variant = match cell.kind {
                    TileKind::Sea => {
                        if near_land {
                            1
                        } else {
                            0
                        }
                    }
                    TileKind::Earth => match cell_biome {
                        TileBiome::PalmCoast => {
                            if near_sea || cell.elevation < self.sea_level + 0.085 {
                                4 // Arena costera cálida
                            } else {
                                3
                            }
                        }
                        TileBiome::WillowSwamp => {
                            if near_sea {
                                4
                            } else if cell.moisture > 0.60 {
                                2
                            } else {
                                1
                            }
                        }
                        TileBiome::PineTaiga => {
                            if near_sea {
                                4
                            } else if cell.moisture < 0.44 {
                                3
                            } else {
                                1
                            }
                        }
                        _ => {
                            if near_sea {
                                4
                            } else if cell.moisture > 0.48 {
                                0
                            } else {
                                1
                            }
                        }
                    },
                    TileKind::Stone => (hash2d(gx as i32, gy as i32, seed + 19) % 4) as u8,
                };
            }
        }

        // Refugio central, bosques densos por arboledas, arbustos y menas de roca
        let mut next_prop_id: u32 = 1;
        self.props.push(WorldProp {
            id: next_prop_id,
            kind: PropKind::Refuge,
            subtype: 0,
            x: self.refuge_x,
            y: self.refuge_y,
            amount: 999,
            sway_phase: 0.0,
            designated: false,
        });
        next_prop_id += 1;

        let biome_forest_factor = match self.biome {
            BiomeArchetype::AridPlateau => 0.55,
            BiomeArchetype::MountainRidge => 0.78,
            BiomeArchetype::LushWetland => 1.15,
            _ => 1.0,
        };

        for gy in 2..(gh - 2) {
            for gx in 2..(gw - 2) {
                let d_refuge = (((gx as f32 - rx_tile as f32).powi(2))
                    + ((gy as f32 - ry_tile as f32).powi(2)))
                .sqrt();
                if d_refuge < 2.2 {
                    continue;
                }
                let cell = self.tiles[gy * gw + gx];
                if cell.kind == TileKind::Sea {
                    continue;
                }

                let near_sea = self.is_near_sea(gx, gy);
                let px = (gx as f32 + 0.18 + rng.next_f32() * 0.64) * TILE_SIZE as f32;
                let py = (gy as f32 + 0.24 + rng.next_f32() * 0.56) * TILE_SIZE as f32;
                let r = rng.next_f32();

                let too_close = self
                    .props
                    .iter()
                    .rev()
                    .take(24)
                    .any(|p| (p.x - px).powi(2) + (p.y - py).powi(2) < 24.0 * 24.0);
                if too_close {
                    continue;
                }

                if cell.kind == TileKind::Stone {
                    if r < 0.32 {
                        let ore_variant = (rng.next_u64() % 3) as u8;
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::OreVein,
                            subtype: ore_variant,
                            x: px,
                            y: py,
                            amount: 5,
                            sway_phase: 0.0,
                            designated: false,
                        });
                        next_prop_id += 1;
                    } else if r < 0.39 {
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::Shrub,
                            subtype: 1,
                            x: px,
                            y: py,
                            amount: 4,
                            sway_phase: rng.next_f32() * 6.28,
                            designated: false,
                        });
                        next_prop_id += 1;
                    }
                } else {
                    // Arboledas densas realistas agrupadas mediante ruido FBM + claros naturales
                    let grove_mask = fbm_2d(
                        gx as f32 * 0.11 + off_x * 0.45,
                        gy as f32 * 0.11 + off_y * 0.45,
                        seed + 2207,
                        3,
                    );
                    let raw_tree_chance = if cell.variant == 4 {
                        // Playas con palmeras dispersas
                        0.16 * self.forest_density
                    } else if grove_mask > 0.46 {
                        (0.46 + (grove_mask - 0.46) * 0.95)
                            * (0.72 + self.forest_density * 0.45)
                            * biome_forest_factor
                    } else {
                        (0.08 + self.forest_density * 0.09) * biome_forest_factor
                    };
                    let tree_chance = raw_tree_chance.clamp(0.05, 0.72);
                    let ore_on_earth_chance = if self.biome == BiomeArchetype::AridPlateau {
                        0.055
                    } else {
                        0.028
                    };
                    let biome_species = match cell.biome {
                        TileBiome::OakForest => 0,
                        TileBiome::PineTaiga | TileBiome::RockyHighland => 1,
                        TileBiome::WillowSwamp => 2,
                        TileBiome::PalmCoast | TileBiome::DeepSea => 3,
                    };
                    if r < tree_chance {
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::Tree,
                            subtype: biome_species,
                            x: px,
                            y: py,
                            amount: 4,
                            sway_phase: rng.next_f32() * 6.28,
                            designated: false,
                        });
                        next_prop_id += 1;
                    } else if r < tree_chance + ore_on_earth_chance {
                        let ore_variant = (rng.next_u64() % 3) as u8;
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::OreVein,
                            subtype: ore_variant,
                            x: px,
                            y: py,
                            amount: 5,
                            sway_phase: 0.0,
                            designated: false,
                        });
                        next_prop_id += 1;
                    } else if r < tree_chance + ore_on_earth_chance + 0.14 {
                        let shrub_species = if near_sea || cell.biome == TileBiome::PalmCoast {
                            2
                        } else if cell.biome == TileBiome::WillowSwamp || rng.next_f32() < 0.40 {
                            1
                        } else {
                            0
                        };
                        self.props.push(WorldProp {
                            id: next_prop_id,
                            kind: PropKind::Shrub,
                            subtype: shrub_species,
                            x: px,
                            y: py,
                            amount: if shrub_species == 0 { 10 } else { 4 },
                            sway_phase: rng.next_f32() * 6.28,
                            designated: false,
                        });
                        next_prop_id += 1;
                    } else if r < tree_chance + ore_on_earth_chance + 0.175 {
                        let item_kind = match rng.next_u64() % 3 {
                            0 => FloorItemKind::wood_from_tree_species(biome_species),
                            1 => FloorItemKind::Stone,
                            _ => FloorItemKind::Berries,
                        };
                        self.spawn_floor_item(item_kind, px, py, 3, false);
                    }
                }
            }
        }

        // Garantizar menas accesibles cerca del refugio
        let ore_count = self
            .props
            .iter()
            .filter(|p| p.kind == PropKind::OreVein)
            .count();
        if ore_count < 6 {
            for k in 0..8 {
                let ang = (k as f32 / 8.0) * std::f32::consts::TAU + rng.next_f32() * 0.4;
                let dist = 190.0 + rng.next_f32() * 170.0;
                let ox = self.refuge_x + ang.cos() * dist;
                let oy = self.refuge_y + ang.sin() * dist;
                if self.tile_at_world(ox, oy) != TileKind::Sea {
                    self.props.push(WorldProp {
                        id: next_prop_id,
                        kind: PropKind::OreVein,
                        subtype: (k % 3) as u8,
                        x: ox,
                        y: oy,
                        amount: 5,
                        sway_phase: 0.0,
                        designated: false,
                    });
                    next_prop_id += 1;
                }
            }
        }

        // Herramientas iniciales esparcidas
        let tool_pool = [
            FloorItemKind::Axe,
            FloorItemKind::Pickaxe,
            FloorItemKind::Shovel,
            FloorItemKind::Hoe,
            FloorItemKind::Sword,
        ];
        for (idx, &tk) in tool_pool.iter().enumerate() {
            let ang =
                (idx as f32 / tool_pool.len() as f32) * std::f32::consts::TAU + rng.next_f32() * 0.5;
            let dist = 90.0 + rng.next_f32() * 65.0;
            let tx = self.refuge_x + ang.cos() * dist;
            let ty = self.refuge_y + ang.sin() * dist;
            if self.tile_at_world(tx, ty) != TileKind::Sea {
                self.spawn_floor_item(tk, tx, ty, 1, false);
            }
        }
        let extra_tools = match map_size_code {
            0 => 3,
            1 => 4,
            2 => 6,
            _ => 8,
        };
        let mut placed = 0;
        let mut attempts = 0;
        while placed < extra_tools && attempts < 140 {
            attempts += 1;
            let dx = rng.range_i32(-7, 8);
            let dy = rng.range_i32(-7, 8);
            if dx.abs() + dy.abs() < 3 {
                continue;
            }
            let gx = (rx_tile as i32 + dx).clamp(2, gw as i32 - 3) as usize;
            let gy = (ry_tile as i32 + dy).clamp(2, gh as i32 - 3) as usize;
            if self.tiles[gy * gw + gx].kind != TileKind::Sea {
                let tk = tool_pool[(rng.next_u64() as usize) % tool_pool.len()];
                let px = (gx as f32 + 0.5) * TILE_SIZE as f32;
                let py = (gy as f32 + 0.5) * TILE_SIZE as f32;
                self.spawn_floor_item(tk, px, py, 1, false);
                placed += 1;
            }
        }

        // Objetos iniciales sueltos y sacos de semillas cerca del refugio
        for i in 0..4 {
            let ang = (i as f32 / 4.0) * std::f32::consts::TAU + 0.7;
            let ix = self.refuge_x + ang.cos() * 125.0;
            let iy = self.refuge_y + ang.sin() * 95.0;
            if self.tile_at_world(ix, iy) != TileKind::Sea {
                let k = match i % 3 {
                    0 => FloorItemKind::Wood,
                    1 => FloorItemKind::Stone,
                    _ => FloorItemKind::Berries,
                };
                self.spawn_floor_item(k, ix, iy, 4, false);
            }
        }
        let (psx, psy) = self.clamp_to_nearest_land(self.refuge_x - 68.0, self.refuge_y + 38.0);
        self.spawn_floor_item(FloorItemKind::PotatoSeed, psx, psy, 6, false);
        let (csx, csy) = self.clamp_to_nearest_land(self.refuge_x + 68.0, self.refuge_y + 38.0);
        self.spawn_floor_item(FloorItemKind::CarrotSeed, csx, csy, 6, false);

        // Generar colonos con profesiones y atributos individuales diferenciados (3..=10)
        let colonist_count = match map_size_code {
            0 => 5,
            1 => 6,
            2 => 8,
            _ => 10,
        };
        let names = [
            "Limo", "Musgo", "Brote", "Guija", "Marea", "Espora", "Brezo", "Risco", "Sauce", "Alba",
        ];
        let all_profs = ProfessionKind::all();
        for i in 0..colonist_count {
            let ang = (i as f32 / colonist_count as f32) * std::f32::consts::TAU + 0.35;
            let sx = self.refuge_x + ang.cos() * 72.0;
            let sy = self.refuge_y + ang.sin() * 54.0;
            let cseed = seed.wrapping_add((i as u64 + 1) * 7919);
            let mut crng = Rng::new(cseed ^ 0x517_C010);

            let primary = all_profs[i % all_profs.len()];
            let desired_count = 2 + (crng.next_u64() as usize % 3);
            let mut profs = vec![ProfessionEntry {
                kind: primary,
                level: 1,
                xp: 0,
            }];
            while profs.len() < desired_count.min(MAX_COLONIST_PROFESSIONS) {
                let cand = all_profs[(crng.next_u64() as usize) % all_profs.len()];
                if !profs.iter().any(|p| p.kind == cand) {
                    profs.push(ProfessionEntry {
                        kind: cand,
                        level: 1,
                        xp: 0,
                    });
                }
            }

            // Estadísticas orgánicas sesgadas ligeramente por especialidad inicial (rango 3..=10)
            let mut roll = |base_bonus: i32| -> u8 {
                let r1 = crng.range_i32(3, 8);
                let r2 = crng.range_i32(3, 9);
                (((r1 + r2) / 2) + base_bonus).clamp(3, 10) as u8
            };
            let stats = ColonistStats {
                strength: roll(if matches!(
                    primary,
                    ProfessionKind::Lumberjack | ProfessionKind::Miner | ProfessionKind::Builder
                ) {
                    2
                } else {
                    0
                }),
                speed: roll(if primary == ProfessionKind::Hauler { 2 } else { 0 }),
                dexterity: roll(if matches!(
                    primary,
                    ProfessionKind::Cook | ProfessionKind::Farmer | ProfessionKind::Builder
                ) {
                    2
                } else {
                    0
                }),
                endurance: roll(if matches!(
                    primary,
                    ProfessionKind::Miner | ProfessionKind::Hauler
                ) {
                    1
                } else {
                    0
                }),
                charisma: roll(if matches!(
                    primary,
                    ProfessionKind::Doctor | ProfessionKind::Cook
                ) {
                    2
                } else {
                    0
                }),
            };

            let col = Colonist {
                id: (i + 1) as u32,
                name: names[i % names.len()].to_string(),
                role: primary.label_es().to_string(),
                professions: profs,
                stats,
                morale_bonus: 0.0,
                appearance: ColonistAppearance::from_seed(cseed),
                x: sx,
                y: sy,
                home_x: sx,
                home_y: sy,
                vx: 0.0,
                vy: 0.0,
                facing: (i % 4) as u8,
                anim: ColonistAnim::Idle,
                anim_time: i as f32 * 0.7,
                intent: ColonistIntent::Idle,
                target_prop_id: None,
                target_item_id: None,
                target_wall_tile: None,
                target_floor_tile: None,
                target_bench_id: None,
                target_farm_tile: None,
                target_colonist_id: None,
                order_confirmed: true,
                order_wait_timer: 0.0,
                target_x: sx,
                target_y: sy,
                work_progress: 0.0,
                stuck_timer: 0.0,
                last_dist_to_target: 0.0,
                idle_timer: 0.0,
                cached_wp_x: sx,
                cached_wp_y: sy,
                wp_refresh_timer: 0.0,
                equipped_tool: ToolKind::None,
                carrying_item: None,
                carry_amount: 0,
                energy: 1.0,
                frames: vec![None; 96],
            };
            self.colonists.push(col);
        }

        self.cam_x = self.refuge_x;
        self.cam_y = self.refuge_y;
        self.selected_colonist_id = None;
        self.selected_prop_id = None;
        self.selected_item_id = None;
        self.selected_farm_tile = None;
        self.selected_bench_id = None;
        self.focus_tree = FocusTreeState::new_default();
        self.elect_leader();
        self.recount_storage_totals();
    }

    fn is_near_sea(&self, gx: usize, gy: usize) -> bool {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let nx = gx as i32 + dx;
                let ny = gy as i32 + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < self.grid_w && (ny as usize) < self.grid_h {
                    if self.tiles[ny as usize * self.grid_w + nx as usize].kind == TileKind::Sea {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn is_near_land(&self, gx: usize, gy: usize) -> bool {
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                let nx = gx as i32 + dx;
                let ny = gy as i32 + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < self.grid_w && (ny as usize) < self.grid_h {
                    if self.tiles[ny as usize * self.grid_w + nx as usize].kind != TileKind::Sea {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn tile_at_world(&self, wx: f32, wy: f32) -> TileKind {
        let gx = (wx / TILE_SIZE as f32).floor() as i32;
        let gy = (wy / TILE_SIZE as f32).floor() as i32;
        if gx < 0 || gy < 0 || gx >= self.grid_w as i32 || gy >= self.grid_h as i32 {
            return TileKind::Sea;
        }
        self.tiles[gy as usize * self.grid_w + gx as usize].kind
    }
}
