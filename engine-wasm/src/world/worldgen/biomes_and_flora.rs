// world/worldgen/biomes_and_flora.rs — Clasificación de biomas regionales y sembrado natural:
// asigna variantes de suelo/arena/piedra y distribuye árboles, arbustos y menas (carbón/roca).

use crate::noise::{contrast_fbm_2d, hash2d, Rng};

use super::super::types::{
    BiomeArchetype, FloorItemKind, PropKind, TileBiome, TileKind, WorldProp, TILE_SIZE,
};
use super::super::World;
use super::terrain::WorldGenContext;

/// Asigna macro-biomas regionales y variantes visuales de cada loseta según clima y costa.
pub(super) fn assign_biomes_and_variants(world: &mut World, ctx: &WorldGenContext) {
    let gw = ctx.gw;
    let gh = ctx.gh;
    let seed = ctx.seed;

    let (arch_temp_bias, arch_humid_bias) = match ctx.biome {
        BiomeArchetype::TemperateContinent => (0.04, 0.02),
        BiomeArchetype::MountainRidge => (-0.12, -0.05),
        BiomeArchetype::Archipelago => (0.12, 0.10),
        BiomeArchetype::CoastalPeninsula => (0.08, 0.04),
        BiomeArchetype::LushWetland => (0.02, 0.22),
        BiomeArchetype::AridPlateau => (0.18, -0.22),
    };

    for gy in 0..gh {
        for gx in 0..gw {
            let near_sea = world.is_near_sea(gx, gy);
            let near_land = world.is_near_land(gx, gy);
            let idx = gy * gw + gx;
            let cell = world.tiles[idx];

            let bw_x =
                (contrast_fbm_2d(gx as f32 * 0.05, gy as f32 * 0.05, seed + 1117, 2) - 0.5) * 1.6;
            let bw_y = (contrast_fbm_2d(
                gx as f32 * 0.05 + 13.7,
                gy as f32 * 0.05,
                seed + 1129,
                2,
            ) - 0.5)
                * 1.6;
            let temp_n = (contrast_fbm_2d(
                gx as f32 * 0.068 + ctx.off_x * 0.35 + 11.3 + bw_x,
                gy as f32 * 0.068 + ctx.off_y * 0.35 + bw_y,
                seed + 1201,
                3,
            ) + ctx.temp_shift
                + arch_temp_bias)
                .clamp(0.0, 1.0);
            let humid_n = (contrast_fbm_2d(
                gx as f32 * 0.068 + ctx.off_x * 0.35 + bw_x * 0.8,
                gy as f32 * 0.068 + ctx.off_y * 0.35 + 27.9 + bw_y * 0.8,
                seed + 1409,
                3,
            ) + ctx.moist_shift
                + arch_humid_bias)
                .clamp(0.0, 1.0);

            let cell_biome = match cell.kind {
                TileKind::Sea => TileBiome::DeepSea,
                TileKind::River => TileBiome::FreshwaterRiver,
                TileKind::Stone => TileBiome::RockyHighland,
                TileKind::Earth => {
                    if near_sea || (cell.elevation < world.sea_level + 0.08 && temp_n > 0.38) {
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
            world.tiles[idx].biome = cell_biome;

            world.tiles[idx].variant = match cell.kind {
                TileKind::Sea => {
                    if near_land {
                        1
                    } else {
                        0
                    }
                }
                TileKind::River => (hash2d(gx as i32, gy as i32, seed + 53) % 4) as u8,
                TileKind::Earth => match cell_biome {
                    TileBiome::PalmCoast => {
                        if near_sea || cell.elevation < world.sea_level + 0.075 {
                            4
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
}

/// Siembra el refugio, arboledas densas, arbustos silvestres, menas (incluyendo carbón) y restos naturales.
pub(super) fn populate_world_props(
    world: &mut World,
    ctx: &WorldGenContext,
    rx_tile: usize,
    ry_tile: usize,
    rng: &mut Rng,
) {
    let gw = ctx.gw;
    let gh = ctx.gh;
    let seed = ctx.seed;
    let mut next_prop_id: u32 = 1;

    world.props.push(WorldProp {
        id: next_prop_id,
        kind: PropKind::Refuge,
        subtype: 0,
        x: world.refuge_x,
        y: world.refuge_y,
        amount: 999,
        sway_phase: 0.0,
        designated: false,
    });
    next_prop_id += 1;

    let biome_forest_factor = match ctx.biome {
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
            let cell = world.tiles[gy * gw + gx];
            if cell.kind.is_water() {
                continue;
            }

            let near_sea = world.is_near_sea(gx, gy);
            let near_water = world.is_near_water(gx, gy);
            let px = (gx as f32 + 0.18 + rng.next_f32() * 0.64) * TILE_SIZE as f32;
            let py = (gy as f32 + 0.24 + rng.next_f32() * 0.56) * TILE_SIZE as f32;
            let r = rng.next_f32();

            let too_close = world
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
                    let roll_ore = rng.next_u64() % 10;
                    let ore_variant = if roll_ore < 4 {
                        0
                    } else if roll_ore < 7 {
                        1
                    } else {
                        2
                    };
                    world.props.push(WorldProp {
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
                    world.props.push(WorldProp {
                        id: next_prop_id,
                        kind: PropKind::Shrub,
                        subtype: 1,
                        x: px,
                        y: py,
                        amount: 4,
                        sway_phase: rng.next_f32() * std::f32::consts::TAU,
                        designated: false,
                    });
                    next_prop_id += 1;
                }
            } else {
                let grove_mask = contrast_fbm_2d(
                    gx as f32 * 0.11 + ctx.off_x * 0.45,
                    gy as f32 * 0.11 + ctx.off_y * 0.45,
                    seed + 2207,
                    3,
                );
                let raw_tree_chance = if cell.variant == 4 {
                    0.15 * world.forest_density
                } else if grove_mask > 0.46 {
                    (0.42 + (grove_mask - 0.46) * 0.85)
                        * (0.72 + world.forest_density * 0.45)
                        * biome_forest_factor
                } else {
                    (0.08 + world.forest_density * 0.09) * biome_forest_factor
                };
                let tree_chance = raw_tree_chance.clamp(0.05, 0.72);
                let ore_on_earth_chance = if ctx.biome == BiomeArchetype::AridPlateau {
                    0.06
                } else {
                    0.032
                };
                let biome_species = match cell.biome {
                    TileBiome::OakForest => 0,
                    TileBiome::PineTaiga | TileBiome::RockyHighland => 1,
                    TileBiome::WillowSwamp | TileBiome::FreshwaterRiver => 2,
                    TileBiome::PalmCoast | TileBiome::DeepSea => 3,
                };
                if r < tree_chance {
                    world.props.push(WorldProp {
                        id: next_prop_id,
                        kind: PropKind::Tree,
                        subtype: biome_species,
                        x: px,
                        y: py,
                        amount: 4,
                        sway_phase: rng.next_f32() * std::f32::consts::TAU,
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
                    world.props.push(WorldProp {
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
                    let shrub_species =
                        if near_sea || near_water || cell.biome == TileBiome::PalmCoast {
                            2
                        } else if cell.biome == TileBiome::WillowSwamp || rng.next_f32() < 0.40 {
                            1
                        } else {
                            0
                        };
                    world.props.push(WorldProp {
                        id: next_prop_id,
                        kind: PropKind::Shrub,
                        subtype: shrub_species,
                        x: px,
                        y: py,
                        amount: if shrub_species == 0 { 10 } else { 4 },
                        sway_phase: rng.next_f32() * std::f32::consts::TAU,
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
                    world.spawn_floor_item(item_kind, px, py, 3, false);
                }
            }
        }
    }

    // Garantizar menas de piedra y de carbón accesibles cerca del refugio
    let coal_ore_count = world
        .props
        .iter()
        .filter(|p| p.kind == PropKind::OreVein && p.subtype == 0)
        .count();
    let total_ore_count = world
        .props
        .iter()
        .filter(|p| p.kind == PropKind::OreVein)
        .count();
    if total_ore_count < 8 || coal_ore_count < 4 {
        for k in 0..8 {
            let ang = (k as f32 / 8.0) * std::f32::consts::TAU + rng.next_f32() * 0.4;
            let dist = 185.0 + rng.next_f32() * 170.0;
            let ox = world.refuge_x + ang.cos() * dist;
            let oy = world.refuge_y + ang.sin() * dist;
            if world.tile_at_world(ox, oy).is_land() {
                let subtype = if k % 2 == 0 { 0 } else { ((k / 2) % 2 + 1) as u8 };
                world.props.push(WorldProp {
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
}
