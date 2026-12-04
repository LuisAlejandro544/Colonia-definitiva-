// world/pathfinding.rs — Navegación sobre el terreno, raycast corporal, BFS reutilizable,
// colisión con muros sólidos (permitiendo paso por puertas de madera) y expulsión unificada.

use super::types::{Colonist, TileCell, TileKind, WallCell, WallState, TILE_SIZE};
use super::World;

/// Comprueba si la huella corporal del colono solapa algún muro sólido (las puertas sí permiten paso).
pub fn is_body_wall_blocked_slice(
    px: f32,
    py: f32,
    gw: usize,
    gh: usize,
    walls: &[WallCell],
) -> bool {
    for &(ox, oy) in &[(-9.0f32, -6.5f32), (9.0, -6.5), (-9.0, 5.5), (9.0, 5.5)] {
        let gx = ((px + ox) / TILE_SIZE as f32).floor() as isize;
        let gy = ((py + oy) / TILE_SIZE as f32).floor() as isize;
        if gx < 0 || gy < 0 || (gx as usize) >= gw || (gy as usize) >= gh {
            return true;
        }
        if walls[gy as usize * gw + gx as usize].state == WallState::WoodWall {
            return true;
        }
    }
    false
}

/// Si un punto queda dentro de un muro sólido recién construido, busca el punto libre más cercano.
#[allow(clippy::too_many_arguments)]
pub fn eject_point_outside_walls(
    px: f32,
    py: f32,
    hx: f32,
    hy: f32,
    gw: usize,
    gh: usize,
    max_w_px: f32,
    max_h_px: f32,
    walls: &[WallCell],
    tiles: &[TileCell],
) -> Option<(f32, f32)> {
    if !is_body_wall_blocked_slice(px, py, gw, gh, walls) {
        return None;
    }
    let mut best_land: Option<(f32, f32, f32)> = None;
    let mut best_any: Option<(f32, f32, f32)> = None;
    for r in [8.0f32, 16.0, 24.0, 34.0, 46.0, 60.0, 76.0, 96.0] {
        for step in 0..16 {
            let ang = (step as f32 / 16.0) * std::f32::consts::TAU;
            let cx = (px + ang.cos() * r).clamp(64.0, max_w_px);
            let cy = (py + ang.sin() * r).clamp(64.0, max_h_px);
            if is_body_wall_blocked_slice(cx, cy, gw, gh, walls) {
                continue;
            }
            let d_score = (cx - px).hypot(cy - py) + 0.12 * (cx - hx).hypot(cy - hy);
            let gx = (cx / TILE_SIZE as f32).floor() as usize;
            let gy = (cy / TILE_SIZE as f32).floor() as usize;
            let is_land = tiles[gy * gw + gx].kind.is_land();
            if is_land {
                if best_land.is_none_or(|b| d_score < b.0) {
                    best_land = Some((d_score, cx, cy));
                }
            } else if best_any.is_none_or(|b| d_score < b.0) {
                best_any = Some((d_score, cx, cy));
            }
        }
        if let Some((_, bx, by)) = best_land {
            return Some((bx, by));
        }
    }
    best_any.map(|(_, bx, by)| (bx, by))
}

/// Desplazamiento con deslizamiento lateral en esquinas para evitar atascos de 1px contra paredes.
#[allow(clippy::too_many_arguments)]
pub fn move_with_wall_slide_slice(
    col: &mut Colonist,
    speed: f32,
    wx_t: f32,
    wy_t: f32,
    dt: f32,
    gw: usize,
    gh: usize,
    max_w_px: f32,
    max_h_px: f32,
    walls: &[WallCell],
) {
    let nx = (col.x + col.vx * dt).clamp(64.0, max_w_px);
    let ny = (col.y + col.vy * dt).clamp(64.0, max_h_px);
    let mut blocked_x = false;
    let mut blocked_y = false;

    if !is_body_wall_blocked_slice(nx, col.y, gw, gh, walls) {
        col.x = nx;
    } else {
        blocked_x = true;
    }
    if !is_body_wall_blocked_slice(col.x, ny, gw, gh, walls) {
        col.y = ny;
    } else {
        blocked_y = true;
    }

    if blocked_x && col.vy.abs() < speed * 0.45 {
        let tile_cy = ((col.y / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
        let dir_y = if (wy_t - col.y).abs() > 2.0 {
            (wy_t - col.y).signum()
        } else if (tile_cy - col.y).abs() > 1.0 {
            (tile_cy - col.y).signum()
        } else {
            1.0
        };
        let sy = (col.y + dir_y * speed * 0.68 * dt).clamp(64.0, max_h_px);
        if !is_body_wall_blocked_slice(col.x, sy, gw, gh, walls) {
            col.y = sy;
        }
    }
    if blocked_y && col.vx.abs() < speed * 0.45 {
        let tile_cx = ((col.x / TILE_SIZE as f32).floor() + 0.5) * TILE_SIZE as f32;
        let dir_x = if (wx_t - col.x).abs() > 2.0 {
            (wx_t - col.x).signum()
        } else if (tile_cx - col.x).abs() > 1.0 {
            (tile_cx - col.x).signum()
        } else {
            1.0
        };
        let sx = (col.x + dir_x * speed * 0.68 * dt).clamp(64.0, max_w_px);
        if !is_body_wall_blocked_slice(sx, col.y, gw, gh, walls) {
            col.x = sx;
        }
    }
    if blocked_x || blocked_y {
        col.wp_refresh_timer = 0.0;
    }
}

impl World {
    pub fn is_wall_blocked_world(&self, wx: f32, wy: f32) -> bool {
        let gx = (wx / TILE_SIZE as f32).floor() as isize;
        let gy = (wy / TILE_SIZE as f32).floor() as isize;
        if gx < 0 || gy < 0 || (gx as usize) >= self.grid_w || (gy as usize) >= self.grid_h {
            return true;
        }
        self.walls[gy as usize * self.grid_w + gx as usize].state == WallState::WoodWall
    }

    /// Bloquea agua (mar y ríos) y muros sólidos (`WoodWall`), permitiendo cruzar por `WoodDoor`.
    pub fn is_tile_blocked(&self, gx: usize, gy: usize) -> bool {
        let idx = gy * self.grid_w + gx;
        self.tiles[idx].kind.is_water() || self.walls[idx].state == WallState::WoodWall
    }

    /// Ajusta cualquier coordenada a la loseta de tierra firme más cercana sin muros sólidos.
    pub fn clamp_to_nearest_land(&self, wx: f32, wy: f32) -> (f32, f32) {
        let max_w_px = (self.grid_w as f32 - 1.5) * TILE_SIZE as f32;
        let max_h_px = (self.grid_h as f32 - 1.5) * TILE_SIZE as f32;
        let cx = wx.clamp(64.0, max_w_px);
        let cy = wy.clamp(64.0, max_h_px);
        let gx = (cx / TILE_SIZE as f32).floor() as i32;
        let gy = (cy / TILE_SIZE as f32).floor() as i32;
        if gx >= 0
            && gy >= 0
            && (gx as usize) < self.grid_w
            && (gy as usize) < self.grid_h
            && !self.is_tile_blocked(gx as usize, gy as usize)
        {
            return (cx, cy);
        }
        for r in 1..=6 {
            for dy in -r..=r {
                for dx in -r..=r {
                    let nx = gx + dx;
                    let ny = gy + dy;
                    if nx >= 1
                        && ny >= 1
                        && (nx as usize) + 1 < self.grid_w
                        && (ny as usize) + 1 < self.grid_h
                        && !self.is_tile_blocked(nx as usize, ny as usize)
                    {
                        return (
                            (nx as f32 + 0.5) * TILE_SIZE as f32,
                            (ny as f32 + 0.5) * TILE_SIZE as f32,
                        );
                    }
                }
            }
        }
        (self.refuge_x, self.refuge_y)
    }

    /// Calcula el siguiente punto intermedio evitando entrar al mar o chocar con muros sólidos (sin asignaciones por frame).
    pub fn next_land_step(&mut self, sx: f32, sy: f32, tx: f32, ty: f32) -> (f32, f32) {
        let gw = self.grid_w as i32;
        let gh = self.grid_h as i32;
        let sgx = ((sx / TILE_SIZE as f32).floor() as i32).clamp(0, gw - 1);
        let sgy = ((sy / TILE_SIZE as f32).floor() as i32).clamp(0, gh - 1);
        let tgx = ((tx / TILE_SIZE as f32).floor() as i32).clamp(0, gw - 1);
        let tgy = ((ty / TILE_SIZE as f32).floor() as i32).clamp(0, gh - 1);

        if sgx == tgx && sgy == tgy {
            return (tx, ty);
        }

        let steps = ((tx - sx).abs().max((ty - sy).abs()) / 16.0)
            .ceil()
            .clamp(1.0, 48.0) as i32;
        let mut hits_blocked = false;
        let goal_is_solid = self.is_tile_blocked(tgx as usize, tgy as usize);
        'ray: for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let px = sx + (tx - sx) * t;
            let py = sy + (ty - sy) * t;
            for &(ox, oy) in &[
                (-9.0f32, -6.5f32),
                (9.0, -6.5),
                (-9.0, 5.5),
                (9.0, 5.5),
                (0.0, 0.0),
            ] {
                let gx = ((px + ox) / TILE_SIZE as f32).floor() as i32;
                let gy = ((py + oy) / TILE_SIZE as f32).floor() as i32;
                if gx < 0 || gy < 0 || gx >= gw || gy >= gh {
                    hits_blocked = true;
                    break 'ray;
                }
                if (gx != tgx || gy != tgy || goal_is_solid)
                    && self.is_tile_blocked(gx as usize, gy as usize)
                {
                    hits_blocked = true;
                    break 'ray;
                }
            }
        }
        if !hits_blocked {
            return (tx, ty);
        }

        let total = self.grid_w * self.grid_h;
        if self.bfs_parent.len() != total {
            self.bfs_parent.resize(total, -1);
        } else {
            self.bfs_parent.fill(-1);
        }
        self.bfs_queue.clear();

        let start_idx = (sgy as usize * self.grid_w + sgx as usize) as i32;
        let goal_idx = (tgy as usize * self.grid_w + tgx as usize) as i32;
        self.bfs_parent[start_idx as usize] = start_idx;
        self.bfs_queue.push_back(start_idx);

        let mut found = false;
        let mut expanded = 0;
        let mut best_tile = start_idx;
        let mut best_d2 = (tgx - sgx) * (tgx - sgx) + (tgy - sgy) * (tgy - sgy);

        while let Some(cur) = self.bfs_queue.pop_front() {
            if cur == goal_idx {
                found = true;
                break;
            }
            expanded += 1;
            if expanded > 3600 {
                break;
            }
            let cx = cur % gw;
            let cy = cur / gw;
            let cur_d2 = (tgx - cx) * (tgx - cx) + (tgy - cy) * (tgy - cy);
            if cur_d2 < best_d2 {
                best_d2 = cur_d2;
                best_tile = cur;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = cx + dx;
                let ny = cy + dy;
                if nx < 0 || ny < 0 || nx >= gw || ny >= gh {
                    continue;
                }
                let nidx = ny * gw + nx;
                if self.bfs_parent[nidx as usize] != -1 {
                    continue;
                }
                if self.is_tile_blocked(nx as usize, ny as usize)
                    && (nidx != goal_idx || goal_is_solid)
                {
                    continue;
                }
                self.bfs_parent[nidx as usize] = cur;
                self.bfs_queue.push_back(nidx);
            }
        }

        let target_step = if found {
            goal_idx
        } else if best_tile != start_idx {
            best_tile
        } else {
            return (sx, sy);
        };

        let mut step = target_step;
        while self.bfs_parent[step as usize] != start_idx && self.bfs_parent[step as usize] != step {
            step = self.bfs_parent[step as usize];
        }
        let wx = ((step % gw) as f32 + 0.5) * TILE_SIZE as f32;
        let wy = ((step / gw) as f32 + 0.5) * TILE_SIZE as f32;
        (wx, wy)
    }

    /// Devuelve la orilla transitable más cercana a un río de agua dulce para hidratación autónoma.
    pub fn find_nearest_river_drink_spot(&self, wx: f32, wy: f32) -> Option<(u32, f32, f32)> {
        find_nearest_river_drink_spot_slice(
            wx,
            wy,
            self.grid_w,
            self.grid_h,
            &self.tiles,
            &self.walls,
        )
    }
}

/// Busca sobre rebanadas de terreno y muros la loseta transitable más cercana junto a un río (o agua).
pub fn find_nearest_river_drink_spot_slice(
    wx: f32,
    wy: f32,
    gw: usize,
    gh: usize,
    tiles: &[TileCell],
    walls: &[WallCell],
) -> Option<(u32, f32, f32)> {
    let mut best_river: Option<(f32, u32, f32, f32)> = None;
    let mut best_any_water: Option<(f32, u32, f32, f32)> = None;

    for gy in 1..(gh.saturating_sub(1)) {
        for gx in 1..(gw.saturating_sub(1)) {
            let idx = gy * gw + gx;
            if tiles[idx].kind.is_water() || walls[idx].state == WallState::WoodWall {
                continue;
            }
            let mut touches_river = false;
            let mut touches_water = false;
            for (dx, dy) in [(1isize, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = (gx as isize + dx) as usize;
                let ny = (gy as isize + dy) as usize;
                let nk = tiles[ny * gw + nx].kind;
                if nk == TileKind::River {
                    touches_river = true;
                    break;
                }
                if nk.is_water() {
                    touches_water = true;
                }
            }
            if !touches_river && !touches_water {
                continue;
            }
            let px = (gx as f32 + 0.5) * TILE_SIZE as f32;
            let py = (gy as f32 + 0.5) * TILE_SIZE as f32;
            let d2 = (px - wx).powi(2) + (py - wy).powi(2);
            let tid = (idx + 1) as u32;
            if touches_river {
                if best_river.is_none_or(|b| d2 < b.0) {
                    best_river = Some((d2, tid, px, py));
                }
            } else if best_any_water.is_none_or(|b| d2 < b.0) {
                best_any_water = Some((d2, tid, px, py));
            }
        }
    }

    best_river
        .or(best_any_water)
        .map(|(_, tid, px, py)| (tid, px, py))
}
