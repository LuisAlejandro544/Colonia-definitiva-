// world/worldgen.rs — Generación procedural de mapas por semilla y guía/arquetipo de bioma,
// cuencas lacustres y costas marinas, distribución de árboles, menas (incluyendo carbón),
// arbustos, herramientas, brotes de árbol y colonos con atributos únicos.

use crate::noise::{contrast_fbm_2d, fbm_2d, hash2d, Rng};
use crate::pixel_art::{ColonistAnim, ColonistAppearance, PixelAtlas, ToolKind};

use super::focus::FocusTreeState;
use super::types::{
    map_dimensions_for_code, BiomeArchetype, Colonist, ColonistIntent, ColonistStats, FarmCell,
    FloorCell, FloorItemKind, ProfessionEntry, ProfessionKind, PropKind, SaplingCell,
    StructureCell, TileBiome, TileCell, TileKind, WallCell, WorldProp, MAX_COLONIST_PROFESSIONS,
    TILE_SIZE,
};
use super::World;

impl World {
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

        let cx = gw as f32 * 0.5;
        let cy = gh as f32 * 0.5;
        let coast_angle = rng.next_f32() * std::f32::consts::TAU;
        let ridge_angle = rng.next_f32() * std::f32::consts::TAU;
        let off_x = rng.next_f32() * 180.0;
        let off_y = rng.next_f32() * 180.0;
        let temp_shift = (rng.next_f32() - 0.5) * 0.24;
        let moist_shift = (rng.next_f32() - 0.5) * 0.22;

        for gy in 0..gh {
            for gx in 0..gw {
                let wx = gx as f32 * freq_scale + off_x;
                let wy = gy as f32 * freq_scale + off_y;
                let warp_x = (contrast_fbm_2d(wx * 0.65, wy * 0.65, seed + 101, 3) - 0.5) * 2.8;
                let warp_y =
                    (contrast_fbm_2d(wx * 0.65 + 19.3, wy * 0.65 + 7.1, seed + 202, 3) - 0.5) * 2.8;

                let base_n = contrast_fbm_2d(wx + warp_x, wy + warp_y, seed, 4);
                let detail_n = contrast_fbm_2d(
                    gx as f32 * 0.22 + off_x,
                    gy as f32 * 0.22 + off_y,
                    seed + 555,
                    2,
                );
                let raw_moist = contrast_fbm_2d(
                    gx as f32 * 0.11 + warp_x * 0.35 + off_x * 0.4,
                    gy as f32 * 0.11 + warp_y * 0.35 + off_y * 0.4,
                    seed + 888,
                    3,
                );
                let moisture = (raw_moist + moisture_bias + moist_shift * 0.5).clamp(0.0, 1.0);

                let nx = (gx as f32 - cx) / cx.max(1.0);
                let ny = (gy as f32 - cy) / cy.max(1.0);
                let dist = (nx * nx + ny * ny).sqrt();
                let coast_dir = nx * coast_angle.cos() + ny * coast_angle.sin();

                let raw_elev = base_n * 0.74 + detail_n * 0.26;
                let elevation = match self.biome {
                    BiomeArchetype::TemperateContinent => {
                        let edge_dip = ((dist - 0.78).max(0.0) * 1.45).min(0.44);
                        let sea_inlet = ((coast_dir - 0.45).max(0.0) * 0.40).min(0.28);
                        (raw_elev * 0.84 + 0.14 - edge_dip - sea_inlet).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::MountainRidge => {
                        let proj = nx * ridge_angle.cos() + ny * ridge_angle.sin();
                        let ridge = (1.0 - (proj.abs() * 1.35)).clamp(0.0, 1.0);
                        let edge_dip = ((dist - 0.80).max(0.0) * 1.35).min(0.42);
                        (raw_elev * 0.58 + 0.10 + ridge * 0.34 - edge_dip).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::Archipelago => {
                        let multi = contrast_fbm_2d(
                            gx as f32 * 0.11 + off_x,
                            gy as f32 * 0.11 + off_y,
                            seed + 333,
                            3,
                        );
                        let border_fade = (1.0 - (dist * 0.55).powi(2)).clamp(0.10, 1.0);
                        ((raw_elev * 0.52 + multi * 0.48) * border_fade).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::CoastalPeninsula => {
                        let slope = (0.5 + coast_dir * 0.54).clamp(0.0, 1.0);
                        (raw_elev * 0.55 + slope * 0.46 - 0.05).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::LushWetland => {
                        let basin = contrast_fbm_2d(
                            gx as f32 * 0.14 + off_x,
                            gy as f32 * 0.14 + off_y,
                            seed + 444,
                            3,
                        );
                        let edge_dip = ((dist - 0.84).max(0.0) * 1.25).min(0.38);
                        (raw_elev * 0.56 + basin * 0.36 + 0.08 - edge_dip).clamp(0.0, 1.0)
                    }
                    BiomeArchetype::AridPlateau => {
                        let terrace = (raw_elev * 5.0).round() / 5.0;
                        let coast_cut = ((coast_dir - 0.52).max(0.0) * 0.42).min(0.32);
                        ((raw_elev * 0.54 + terrace * 0.46) * 0.78 + 0.12 - coast_cut)
                            .clamp(0.0, 1.0)
                    }
                };

                let stone_threshold = match self.biome {
                    BiomeArchetype::MountainRidge => 0.56,
                    BiomeArchetype::AridPlateau => 0.61,
                    BiomeArchetype::CoastalPeninsula => 0.65,
                    _ => 0.69 - (self.stone_density - 0.5) * 0.12,
                };

                let kind = if elevation < self.sea_level {
                    TileKind::Sea
                } else if elevation > stone_threshold {
                    TileKind::Stone
                } else {
                    TileKind::Earth
                };

                self.tiles.push(TileCell {
                    kind,
                    biome: TileBiome::OakForest,
                    variant: 0,
                    elevation,
                    moisture,
                });
            }
        }

        // Tallar lagos orgánicos interiores garantizados con orillas húmedas y arenas suaves
        let lakes_count = match map_size_code {
            0 => lake_target.min(2),
            1 => lake_target,
            _ => lake_target + 1,
        };
        let mut lake_centers: Vec<(i32, i32)> = Vec::new();
        for lk in 0..lakes_count {
            let mut best_pt: Option<(i32, i32)> = None;
            for _ in 0..28 {
                let lx = rng.range_i32(6, (gw as i32 - 6).max(7));
                let ly = rng.range_i32(6, (gh as i32 - 6).max(7));
                if self.tiles[ly as usize * gw + lx as usize].kind == TileKind::Earth
                    && lake_centers
                        .iter()
                        .all(|&(cx0, cy0)| (cx0 - lx).abs() + (cy0 - ly).abs() > 10)
                {
                    best_pt = Some((lx, ly));
                    break;
                }
            }
            let Some((lx, ly)) = best_pt else {
                continue;
            };
            lake_centers.push((lx, ly));
            let rx_rad = 2.4 + rng.next_f32() * 2.4;
            let ry_rad = 2.0 + rng.next_f32() * 2.2;
            let max_r = (rx_rad.max(ry_rad) + 2.5).ceil() as i32;
            for dy in -max_r..=max_r {
                for dx in -max_r..=max_r {
                    let tx = lx + dx;
                    let ty = ly + dy;
                    if tx <= 2 || ty <= 2 || tx >= gw as i32 - 3 || ty >= gh as i32 - 3 {
                        continue;
                    }
                    let warp = fbm_2d(
                        tx as f32 * 0.35 + lk as f32 * 9.1,
                        ty as f32 * 0.35,
                        seed + 7703,
                        2,
                    ) * 0.65;
                    let norm_d =
                        ((dx as f32 / rx_rad).powi(2) + (dy as f32 / ry_rad).powi(2)).sqrt() + warp;
                    let idx = ty as usize * gw + tx as usize;
                    if norm_d < 1.15 {
                        self.tiles[idx].kind = TileKind::Sea;
                        self.tiles[idx].elevation = (self.sea_level - 0.08).max(0.05);
                        self.tiles[idx].moisture = 1.0;
                    } else if norm_d < 1.55 {
                        self.tiles[idx].moisture = (self.tiles[idx].moisture + 0.32).min(1.0);
                    }
                }
            }
        }

        // Elegir claro habitable variado por semilla/arquetipo (evita repetir siempre el mismo centro)
        let mut land_candidates: Vec<(usize, usize, i32)> = Vec::new();
        let count_earth_neighbors = |tiles: &[TileCell], cx_t: usize, cy_t: usize| -> i32 {
            let mut earth_n = 0i32;
            for oy in -3i32..=3 {
                for ox in -3i32..=3 {
                    let nx = cx_t as i32 + ox;
                    let ny = cy_t as i32 + oy;
                    if nx >= 1 && ny >= 1 && (nx as usize) + 1 < gw && (ny as usize) + 1 < gh {
                        if tiles[ny as usize * gw + nx as usize].kind == TileKind::Earth {
                            earth_n += 1;
                        }
                    }
                }
            }
            earth_n
        };
        for gy in 5..(gh - 5) {
            for gx in 5..(gw - 5) {
                if self.tiles[gy * gw + gx].kind == TileKind::Earth {
                    let cov = count_earth_neighbors(&self.tiles, gx, gy);
                    if cov >= 26 {
                        land_candidates.push((gx, gy, cov));
                    }
                }
            }
        }
        let (rx_tile, ry_tile) = if !land_candidates.is_empty() {
            // Elegir entre los candidatos mejor despejados de distintas zonas del mapa según semilla
            land_candidates.sort_by(|a, b| b.2.cmp(&a.2));
            let pool_len = (land_candidates.len() / 2).clamp(1, 36);
            let pick = (rng.next_u64() as usize) % pool_len;
            (land_candidates[pick].0, land_candidates[pick].1)
        } else {
            (gw / 2, gh / 2)
        };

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

        // Asignar macro-biomas regionales continuos con contraste térmico/húmedo propio de cada semilla
        let (arch_temp_bias, arch_humid_bias) = match self.biome {
            BiomeArchetype::TemperateContinent => (0.04, 0.02),
            BiomeArchetype::MountainRidge => (-0.12, -0.05),
            BiomeArchetype::Archipelago => (0.12, 0.10),
            BiomeArchetype::CoastalPeninsula => (0.08, 0.04),
            BiomeArchetype::LushWetland => (0.02, 0.22),
            BiomeArchetype::AridPlateau => (0.18, -0.22),
        };

        for gy in 0..gh {
            for gx in 0..gw {
                let near_sea = self.is_near_sea(gx, gy);
                let near_land = self.is_near_land(gx, gy);
                let idx = gy * gw + gx;
                let cell = self.tiles[idx];

                let bw_x = (contrast_fbm_2d(gx as f32 * 0.05, gy as f32 * 0.05, seed + 1117, 2)
                    - 0.5)
                    * 1.6;
                let bw_y = (contrast_fbm_2d(
                    gx as f32 * 0.05 + 13.7,
                    gy as f32 * 0.05,
                    seed + 1129,
                    2,
                ) - 0.5)
                    * 1.6;
                let temp_n = (contrast_fbm_2d(
                    gx as f32 * 0.068 + off_x * 0.35 + 11.3 + bw_x,
                    gy as f32 * 0.068 + off_y * 0.35 + bw_y,
                    seed + 1201,
                    3,
                ) + temp_shift
                    + arch_temp_bias)
                    .clamp(0.0, 1.0);
                let humid_n = (contrast_fbm_2d(
                    gx as f32 * 0.068 + off_x * 0.35 + bw_x * 0.8,
                    gy as f32 * 0.068 + off_y * 0.35 + 27.9 + bw_y * 0.8,
                    seed + 1409,
                    3,
                ) + moist_shift
                    + arch_humid_bias)
                    .clamp(0.0, 1.0);

                let cell_biome = match cell.kind {
                    TileKind::Sea => TileBiome::DeepSea,
                    TileKind::Stone => TileBiome::RockyHighland,
                    TileKind::Earth => {
                        if near_sea
                            || (cell.elevation < self.sea_level + 0.08 && temp_n > 0.38)
                        {
                            TileBiome::PalmCoast
                        } else if humid_n > 0.62 || cell.moisture > 0.68 {
                            TileBiome::WillowSwamp
                        } else if temp_n < 0.38 {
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
                            if near_sea || cell.elevation < self.sea_level + 0.075 {
                                4 // Arena costera cálida / orilla de lago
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

        // Refugio central, bosques densos por arboledas, arbustos y menas (incluyendo vetas de Carbón)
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
            BiomeArchetype::AridPlateau => 0.58,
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
                    if r < 0.34 {
                        // ~40% vetas de Carbón (subtype 0), ~30% Férrica (1), ~30% Cuarzo (2)
                        let roll_ore = rng.next_u64() % 10;
                        let ore_variant = if roll_ore < 4 {
                            0
                        } else if roll_ore < 7 {
                            1
                        } else {
                            2
                        };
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
                    } else if r < 0.41 {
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
                    let grove_mask = contrast_fbm_2d(
                        gx as f32 * 0.11 + off_x * 0.45,
                        gy as f32 * 0.11 + off_y * 0.45,
                        seed + 2207,
                        3,
                    );
                    let raw_tree_chance = if cell.variant == 4 {
                        0.15 * self.forest_density
                    } else if grove_mask > 0.46 {
                        (0.42 + (grove_mask - 0.46) * 0.85)
                            * (0.72 + self.forest_density * 0.45)
                            * biome_forest_factor
                    } else {
                        (0.08 + self.forest_density * 0.09) * biome_forest_factor
                    };
                    let tree_chance = raw_tree_chance.clamp(0.05, 0.72);
                    let ore_on_earth_chance = if self.biome == BiomeArchetype::AridPlateau {
                        0.06
                    } else {
                        0.032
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
                        let roll_ore = rng.next_u64() % 10;
                        let ore_variant = if roll_ore < 4 {
                            0
                        } else if roll_ore < 7 {
                            1
                        } else {
                            2
                        };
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
                        let item_kind = match rng.next_u64() % 4 {
                            0 => FloorItemKind::wood_from_tree_species(biome_species),
                            1 => FloorItemKind::Stone,
                            2 => FloorItemKind::Coal,
                            _ => FloorItemKind::Berries,
                        };
                        self.spawn_floor_item(item_kind, px, py, 3, false);
                    }
                }
            }
        }

        // Garantizar menas de piedra y de carbón accesibles cerca del refugio
        let coal_ore_count = self
            .props
            .iter()
            .filter(|p| p.kind == PropKind::OreVein && p.subtype == 0)
            .count();
        let total_ore_count = self
            .props
            .iter()
            .filter(|p| p.kind == PropKind::OreVein)
            .count();
        if total_ore_count < 8 || coal_ore_count < 4 {
            for k in 0..8 {
                let ang = (k as f32 / 8.0) * std::f32::consts::TAU + rng.next_f32() * 0.4;
                let dist = 185.0 + rng.next_f32() * 170.0;
                let ox = self.refuge_x + ang.cos() * dist;
                let oy = self.refuge_y + ang.sin() * dist;
                if self.tile_at_world(ox, oy) != TileKind::Sea {
                    let subtype = if k % 2 == 0 { 0 } else { ((k / 2) % 2 + 1) as u8 };
                    self.props.push(WorldProp {
                        id: next_prop_id,
                        kind: PropKind::OreVein,
                        subtype,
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

        // Herramientas iniciales esparcidas (incluyendo Cincel de masón)
        let tool_pool = [
            FloorItemKind::Axe,
            FloorItemKind::Pickaxe,
            FloorItemKind::Shovel,
            FloorItemKind::Hoe,
            FloorItemKind::Sword,
            FloorItemKind::Chisel,
        ];
        let base_tool_ang = rng.next_f32() * std::f32::consts::TAU;
        for (idx, &tk) in tool_pool.iter().enumerate() {
            let ang = base_tool_ang
                + (idx as f32 / tool_pool.len() as f32) * std::f32::consts::TAU
                + rng.next_f32() * 0.45;
            let dist = 85.0 + rng.next_f32() * 70.0;
            let (tx, ty) =
                self.clamp_to_nearest_land(self.refuge_x + ang.cos() * dist, self.refuge_y + ang.sin() * dist);
            self.spawn_floor_item(tk, tx, ty, 1, false);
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

        // Objetos iniciales sueltos, carbón, brotes de árbol y sacos de semillas cerca del refugio
        let starter_ang = rng.next_f32() * std::f32::consts::TAU;
        for i in 0..5 {
            let ang = starter_ang + (i as f32 / 5.0) * std::f32::consts::TAU;
            let r_dist = 105.0 + rng.next_f32() * 35.0;
            let (ix, iy) = self.clamp_to_nearest_land(
                self.refuge_x + ang.cos() * r_dist,
                self.refuge_y + ang.sin() * r_dist * 0.82,
            );
            let k = match i {
                0 => FloorItemKind::Wood,
                1 => FloorItemKind::Stone,
                2 => FloorItemKind::Coal,
                3 => FloorItemKind::Berries,
                _ => FloorItemKind::TreeSapling,
            };
            self.spawn_floor_item(k, ix, iy, 4, false);
        }
        let seed_ang = rng.next_f32() * std::f32::consts::TAU;
        let (psx, psy) = self.clamp_to_nearest_land(
            self.refuge_x + seed_ang.cos() * 76.0,
            self.refuge_y + seed_ang.sin() * 56.0,
        );
        self.spawn_floor_item(FloorItemKind::PotatoSeed, psx, psy, 6, false);
        let (csx, csy) = self.clamp_to_nearest_land(
            self.refuge_x - seed_ang.cos() * 76.0,
            self.refuge_y - seed_ang.sin() * 56.0,
        );
        self.spawn_floor_item(FloorItemKind::CarrotSeed, csx, csy, 6, false);

        // Generar colonos con profesiones (incluyendo Masón) y atributos diferenciados (3..=10)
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
        let col_start_ang = rng.next_f32() * std::f32::consts::TAU;
        for i in 0..colonist_count {
            let ang = col_start_ang + (i as f32 / colonist_count as f32) * std::f32::consts::TAU;
            let dist = 58.0 + rng.next_f32() * 24.0;
            let (sx, sy) = self.clamp_to_nearest_land(
                self.refuge_x + ang.cos() * dist,
                self.refuge_y + ang.sin() * dist * 0.85,
            );
            let cseed = seed.wrapping_add((i as u64 + 1) * 7919);
            let mut crng = Rng::new(cseed ^ 0x517_C010);

            // Asegurar al menos un Masón y un Leñador/Minero/Granjero entre los colonos iniciales
            let primary = if i == 4 && colonist_count >= 5 {
                ProfessionKind::Mason
            } else {
                all_profs[i % all_profs.len()]
            };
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

            let mut roll = |base_bonus: i32| -> u8 {
                let r1 = crng.range_i32(3, 8);
                let r2 = crng.range_i32(3, 9);
                (((r1 + r2) / 2) + base_bonus).clamp(3, 10) as u8
            };
            let stats = ColonistStats {
                strength: roll(if matches!(
                    primary,
                    ProfessionKind::Lumberjack
                        | ProfessionKind::Miner
                        | ProfessionKind::Builder
                        | ProfessionKind::Mason
                ) {
                    2
                } else {
                    0
                }),
                speed: roll(if primary == ProfessionKind::Hauler { 2 } else { 0 }),
                dexterity: roll(if matches!(
                    primary,
                    ProfessionKind::Cook
                        | ProfessionKind::Farmer
                        | ProfessionKind::Builder
                        | ProfessionKind::Mason
                ) {
                    2
                } else {
                    0
                }),
                endurance: roll(if matches!(
                    primary,
                    ProfessionKind::Miner | ProfessionKind::Hauler | ProfessionKind::Mason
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
                target_structure_tile: None,
                target_sapling_tile: None,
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
        self.selected_wall_tile = None;
        self.selected_floor_tile = None;
        self.selected_structure_tile = None;
        self.drag_preview = super::types::DragPreviewState::default();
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
