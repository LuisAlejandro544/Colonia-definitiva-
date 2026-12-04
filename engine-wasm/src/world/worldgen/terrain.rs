// world/worldgen/terrain.rs — Generación del relieve base, cuencas lacustres y claro del refugio:
// evalúa ruido FBM contrastado según el arquetipo de bioma y garantiza un emplazamiento habitable.

use crate::noise::{contrast_fbm_2d, fbm_2d, Rng};

use super::super::types::{BiomeArchetype, TileBiome, TileCell, TileKind, TILE_SIZE};
use super::super::World;

/// Parámetros aleatorios compartidos entre las etapas de generación del mapa.
pub(super) struct WorldGenContext {
    pub gw: usize,
    pub gh: usize,
    pub seed: u64,
    pub biome: BiomeArchetype,
    pub map_size_code: u8,
    pub coast_angle: f32,
    pub ridge_angle: f32,
    pub off_x: f32,
    pub off_y: f32,
    pub temp_shift: f32,
    pub moist_shift: f32,
    pub freq_scale: f32,
    pub moisture_bias: f32,
    pub lake_target: usize,
}

/// Construye el relieve inicial, talla lagos orgánicos y ubica el claro habitable del refugio.
pub(super) fn generate_elevation_and_lakes(
    world: &mut World,
    ctx: &WorldGenContext,
    rng: &mut Rng,
) -> (usize, usize) {
    let gw = ctx.gw;
    let gh = ctx.gh;
    let seed = ctx.seed;
    let cx = gw as f32 * 0.5;
    let cy = gh as f32 * 0.5;

    for gy in 0..gh {
        for gx in 0..gw {
            let wx = gx as f32 * ctx.freq_scale + ctx.off_x;
            let wy = gy as f32 * ctx.freq_scale + ctx.off_y;
            let warp_x = (contrast_fbm_2d(wx * 0.65, wy * 0.65, seed + 101, 3) - 0.5) * 2.8;
            let warp_y =
                (contrast_fbm_2d(wx * 0.65 + 19.3, wy * 0.65 + 7.1, seed + 202, 3) - 0.5) * 2.8;

            let base_n = contrast_fbm_2d(wx + warp_x, wy + warp_y, seed, 4);
            let detail_n = contrast_fbm_2d(
                gx as f32 * 0.22 + ctx.off_x,
                gy as f32 * 0.22 + ctx.off_y,
                seed + 555,
                2,
            );
            let raw_moist = contrast_fbm_2d(
                gx as f32 * 0.11 + warp_x * 0.35 + ctx.off_x * 0.4,
                gy as f32 * 0.11 + warp_y * 0.35 + ctx.off_y * 0.4,
                seed + 888,
                3,
            );
            let moisture =
                (raw_moist + ctx.moisture_bias + ctx.moist_shift * 0.5).clamp(0.0, 1.0);

            let nx = (gx as f32 - cx) / cx.max(1.0);
            let ny = (gy as f32 - cy) / cy.max(1.0);
            let dist = (nx * nx + ny * ny).sqrt();
            let coast_dir = nx * ctx.coast_angle.cos() + ny * ctx.coast_angle.sin();

            let raw_elev = base_n * 0.74 + detail_n * 0.26;
            let elevation = match ctx.biome {
                BiomeArchetype::TemperateContinent => {
                    let edge_dip = ((dist - 0.78).max(0.0) * 1.45).min(0.44);
                    let sea_inlet = ((coast_dir - 0.45).max(0.0) * 0.40).min(0.28);
                    (raw_elev * 0.84 + 0.14 - edge_dip - sea_inlet).clamp(0.0, 1.0)
                }
                BiomeArchetype::MountainRidge => {
                    let proj = nx * ctx.ridge_angle.cos() + ny * ctx.ridge_angle.sin();
                    let ridge = (1.0 - (proj.abs() * 1.35)).clamp(0.0, 1.0);
                    let edge_dip = ((dist - 0.80).max(0.0) * 1.35).min(0.42);
                    (raw_elev * 0.58 + 0.10 + ridge * 0.34 - edge_dip).clamp(0.0, 1.0)
                }
                BiomeArchetype::Archipelago => {
                    let multi = contrast_fbm_2d(
                        gx as f32 * 0.11 + ctx.off_x,
                        gy as f32 * 0.11 + ctx.off_y,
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
                        gx as f32 * 0.14 + ctx.off_x,
                        gy as f32 * 0.14 + ctx.off_y,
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

            let stone_threshold = match ctx.biome {
                BiomeArchetype::MountainRidge => 0.56,
                BiomeArchetype::AridPlateau => 0.61,
                BiomeArchetype::CoastalPeninsula => 0.65,
                _ => 0.69 - (world.stone_density - 0.5) * 0.12,
            };

            let kind = if elevation < world.sea_level {
                TileKind::Sea
            } else if elevation > stone_threshold {
                TileKind::Stone
            } else {
                TileKind::Earth
            };

            world.tiles.push(TileCell {
                kind,
                biome: TileBiome::OakForest,
                variant: 0,
                elevation,
                moisture,
            });
        }
    }

    // Tallar lagos orgánicos interiores garantizados con orillas húmedas y arenas suaves
    let lakes_count = match ctx.map_size_code {
        0 => ctx.lake_target.min(2),
        1 => ctx.lake_target,
        _ => ctx.lake_target + 1,
    };
    let mut lake_centers: Vec<(i32, i32)> = Vec::new();
    for lk in 0..lakes_count {
        let mut best_pt: Option<(i32, i32)> = None;
        for _ in 0..28 {
            let lx = rng.range_i32(6, (gw as i32 - 6).max(7));
            let ly = rng.range_i32(6, (gh as i32 - 6).max(7));
            if world.tiles[ly as usize * gw + lx as usize].kind == TileKind::Earth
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
                    world.tiles[idx].kind = TileKind::River;
                    world.tiles[idx].elevation = (world.sea_level - 0.08).max(0.05);
                    world.tiles[idx].moisture = 1.0;
                } else if norm_d < 1.55 {
                    world.tiles[idx].moisture = (world.tiles[idx].moisture + 0.32).min(1.0);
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
                if nx >= 1
                    && ny >= 1
                    && (nx as usize) + 1 < gw
                    && (ny as usize) + 1 < gh
                    && tiles[ny as usize * gw + nx as usize].kind == TileKind::Earth
                {
                    earth_n += 1;
                }
            }
        }
        earth_n
    };
    for gy in 5..(gh - 5) {
        for gx in 5..(gw - 5) {
            if world.tiles[gy * gw + gx].kind == TileKind::Earth {
                let cov = count_earth_neighbors(&world.tiles, gx, gy);
                if cov >= 26 {
                    land_candidates.push((gx, gy, cov));
                }
            }
        }
    }
    let (rx_tile, ry_tile) = if !land_candidates.is_empty() {
        land_candidates.sort_by_key(|b| std::cmp::Reverse(b.2));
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
            if world.tiles[idx].kind != TileKind::Earth {
                world.tiles[idx].kind = TileKind::Earth;
                world.tiles[idx].elevation = (world.sea_level + 0.14).max(0.42);
            }
        }
    }

    // Tallar 1-2 ríos sinuosos de agua dulce que atraviesen el continente sin tocar el refugio 3x3
    let river_branches = if ctx.map_size_code >= 2 { 2 } else { 1 };
    for rb in 0..river_branches {
        let horizontal = (seed.wrapping_add(rb as u64) % 2) == 0;
        let offset_base = if rb == 0 {
            rng.range_i32(4, 9) * if rng.next_f32() < 0.5 { -1 } else { 1 }
        } else {
            rng.range_i32(7, 13) * if rng.next_f32() < 0.5 { -1 } else { 1 }
        };
        let phase = rng.next_f32() * std::f32::consts::TAU;
        let steps = if horizontal { gw } else { gh };
        for s in 2..(steps.saturating_sub(2)) {
            let t = s as f32;
            let meander = (t * 0.24 + phase).sin() * 2.6 + (t * 0.09 + phase * 1.7).cos() * 1.8;
            let (cx_r, cy_r) = if horizontal {
                (
                    s as i32,
                    (ry_tile as i32 + offset_base + meander.round() as i32)
                        .clamp(2, gh as i32 - 3),
                )
            } else {
                (
                    (rx_tile as i32 + offset_base + meander.round() as i32)
                        .clamp(2, gw as i32 - 3),
                    s as i32,
                )
            };
            let width = if ((s + rb * 3) % 5) == 0 { 1i32 } else { 0i32 };
            for dy in 0..=width {
                for dx in 0..=(if horizontal { 0 } else { width }) {
                    let tx = (cx_r + dx).clamp(1, gw as i32 - 2) as usize;
                    let ty = (cy_r + dy).clamp(1, gh as i32 - 2) as usize;
                    let d_ref_x = tx.abs_diff(rx_tile);
                    let d_ref_y = ty.abs_diff(ry_tile);
                    if d_ref_x <= 2 && d_ref_y <= 2 {
                        continue;
                    }
                    let idx = ty * gw + tx;
                    if world.tiles[idx].kind != TileKind::Sea {
                        world.tiles[idx].kind = TileKind::River;
                        world.tiles[idx].moisture = 1.0;
                    }
                }
            }
        }
    }

    // Garantizar al menos un cauce dulce cercano si la geografía tuvo demasiada agua marina
    let river_count = world
        .tiles
        .iter()
        .filter(|t| t.kind == TileKind::River)
        .count();
    if river_count < 6 {
        let sx = (rx_tile + 4).min(gw.saturating_sub(3));
        for dy in -3i32..=3 {
            let ty = (ry_tile as i32 + dy).clamp(2, gh as i32 - 3) as usize;
            if sx.abs_diff(rx_tile) <= 2 && ty.abs_diff(ry_tile) <= 2 {
                continue;
            }
            let idx = ty * gw + sx;
            world.tiles[idx].kind = TileKind::River;
            world.tiles[idx].moisture = 1.0;
        }
    }

    world.refuge_x = (rx_tile as f32 + 0.5) * TILE_SIZE as f32;
    world.refuge_y = (ry_tile as f32 + 0.5) * TILE_SIZE as f32;

    (rx_tile, ry_tile)
}
