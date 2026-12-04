// world/render/overlays.rs — Superposiciones visuales y post-procesado:
// previsualización táctica de arrastre estilo RimWorld, partículas ambientales y filtro día/atardecer.

use crate::pixel_art::rgba;

use super::super::types::{FloorState, StructureState, TileKind, WallState, TILE_SIZE};
use super::super::World;
use super::primitives::{draw_zone_border, fill_world_rect};
use super::RenderView;

/// Dibuja la previsualización viva del arrastre táctico (línea, rectángulo o pieza única).
pub(super) fn render_drag_preview(world: &mut World, view: &RenderView) {
    if !world.drag_preview.active || world.drag_preview.tool_code == 0 {
        return;
    }

    let dp = world.drag_preview;
    let preview_tiles: Vec<(usize, usize)> = if dp.tool_code == 6 || dp.tool_code == 7 {
        world.orthogonal_line_tiles(dp.start_gx, dp.start_gy, dp.end_gx, dp.end_gy)
    } else if matches!(dp.tool_code, 9..=12) {
        vec![(
            dp.end_gx.min(world.grid_w.saturating_sub(1)),
            dp.end_gy.min(world.grid_h.saturating_sub(1)),
        )]
    } else {
        let min_x = dp.start_gx.min(dp.end_gx).min(world.grid_w.saturating_sub(1));
        let max_x = dp.start_gx.max(dp.end_gx).min(world.grid_w.saturating_sub(1));
        let min_y = dp.start_gy.min(dp.end_gy).min(world.grid_h.saturating_sub(1));
        let max_y = dp.start_gy.max(dp.end_gy).min(world.grid_h.saturating_sub(1));
        let mut v = Vec::new();
        for gy in min_y..=max_y {
            for gx in min_x..=max_x {
                v.push((gx, gy));
            }
        }
        v
    };

    let rx_tile = (world.refuge_x / TILE_SIZE as f32).floor() as usize;
    let ry_tile = (world.refuge_y / TILE_SIZE as f32).floor() as usize;
    let w = view.w;
    let h = view.h;
    let view_l = view.view_l;
    let view_t = view.view_t;
    let zoom = view.zoom;

    for (gx, gy) in preview_tiles {
        let idx = gy * world.grid_w + gx;
        let wx = gx as f32 * TILE_SIZE as f32;
        let wy = gy as f32 * TILE_SIZE as f32;
        let not_water = !world.tiles[idx].kind.is_water();
        let is_earth = world.tiles[idx].kind == TileKind::Earth;
        let valid = match dp.tool_code {
            2..=5 => true,
            8 => {
                not_water
                    && world.floors[idx].state == FloorState::None
                    && world.walls[idx].state != WallState::WoodWall
                    && !world.farm_plots[idx].active
                    && !world.sapling_plots[idx].active
                    && !(gx == rx_tile && gy == ry_tile)
            }
            13 | 14 => {
                is_earth
                    && world.walls[idx].state == WallState::None
                    && world.floors[idx].state == FloorState::None
                    && !world.storage_zones[idx]
                    && world.structures[idx].state == StructureState::None
                    && !world.sapling_plots[idx].active
                    && !world.benches.iter().any(|b| b.gx == gx && b.gy == gy)
                    && !(gx == rx_tile && gy == ry_tile)
            }
            _ => {
                not_water
                    && world.walls[idx].state == WallState::None
                    && !world.storage_zones[idx]
                    && !world.farm_plots[idx].active
                    && world.structures[idx].state == StructureState::None
                    && !world.sapling_plots[idx].active
                    && !world.benches.iter().any(|b| b.gx == gx && b.gy == gy)
                    && !(gx == rx_tile && gy == ry_tile)
            }
        };
        let (fill_c, edge_c) = if dp.tool_code == 2 {
            (rgba(232, 134, 96, 86), rgba(246, 172, 134, 220))
        } else if valid {
            (rgba(134, 214, 128, 86), rgba(196, 242, 168, 225))
        } else {
            (rgba(214, 82, 74, 82), rgba(242, 126, 118, 210))
        };
        fill_world_rect(
            &mut world.framebuffer,
            w,
            h,
            wx + 2.0,
            wy + 2.0,
            60.0,
            60.0,
            fill_c,
            view_l,
            view_t,
            zoom,
        );
        draw_zone_border(
            &mut world.framebuffer,
            w,
            h,
            wx,
            wy,
            2.0,
            edge_c,
            false,
            false,
            false,
            false,
            view_l,
            view_t,
            zoom,
        );

        // Indicador direccional del frente para mesas de Carpintero (9) o Cantero (10)
        if dp.tool_code == 9 || dp.tool_code == 10 {
            let orient_col = rgba(244, 210, 104, 245);
            match world.bench_placement_rotation % 4 {
                0 => fill_world_rect(&mut world.framebuffer, w, h, wx + 14.0, wy + 55.0, 36.0, 5.0, orient_col, view_l, view_t, zoom),
                1 => fill_world_rect(&mut world.framebuffer, w, h, wx + 55.0, wy + 14.0, 5.0, 36.0, orient_col, view_l, view_t, zoom),
                2 => fill_world_rect(&mut world.framebuffer, w, h, wx + 14.0, wy + 4.0, 36.0, 5.0, orient_col, view_l, view_t, zoom),
                _ => fill_world_rect(&mut world.framebuffer, w, h, wx + 4.0, wy + 14.0, 5.0, 36.0, orient_col, view_l, view_t, zoom),
            }
        }
    }
}

/// Renderiza partículas activas y aplica la luz atmosférica del ciclo solar en punto fijo.
pub(super) fn render_particles_and_atmosphere(world: &mut World, view: &RenderView) {
    let w = view.w;
    let h = view.h;
    let view_l = view.view_l;
    let view_t = view.view_t;
    let zoom = view.zoom;

    for p in &world.particles {
        if !p.active {
            continue;
        }
        fill_world_rect(
            &mut world.framebuffer,
            w,
            h,
            p.x,
            p.y,
            p.size as f32,
            p.size as f32,
            p.color,
            view_l,
            view_t,
            zoom,
        );
    }

    // Luz atmosférica sutil de atardecer / alba en aritmética entera fija
    let dusk = ((world.time_of_day - 0.5).abs() * 2.0).clamp(0.0, 1.0);
    if dusk > 0.55 {
        let tint = ((dusk - 0.55) * 0.45).clamp(0.0, 0.22);
        let inv = 1.0 - tint;
        let mr = ((inv + tint * 0.65) * 256.0) as u32;
        let mg = ((inv + tint * 0.72) * 256.0) as u32;
        let mb = ((inv + tint * 1.10) * 256.0) as u32;
        for px in world.framebuffer.as_chunks_mut::<4>().0 {
            px[0] = ((px[0] as u32 * mr) >> 8) as u8;
            px[1] = ((px[1] as u32 * mg) >> 8) as u8;
            let b = (px[2] as u32 * mb) >> 8;
            px[2] = if b > 255 { 255 } else { b as u8 };
        }
    }
}
