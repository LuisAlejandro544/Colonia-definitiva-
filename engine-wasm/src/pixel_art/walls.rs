// pixel_art/walls.rs — Generador de paredes conectadas de troncos 64x64 (16 máscaras NESW)
// y sus planos translúcidos de construcción alineados 1:1 en Vista Centinela 2.5D.

use super::{rgba, Sprite};

/// Traza un tronco horizontal cilíndrico con curvatura 3D y tono configurable (corona vs cara frontal).
fn draw_cylindrical_h_log(
    sp: &mut Sprite,
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
    cap_left: bool,
    cap_right: bool,
    lit_top: bool,
    seed_off: i32,
) {
    let bark_deep = rgba(42, 26, 16, 255);
    let bark_dark = if lit_top {
        rgba(82, 54, 33, 255)
    } else {
        rgba(64, 41, 25, 255)
    };
    let bark_mid = if lit_top {
        rgba(118, 81, 50, 255)
    } else {
        rgba(94, 62, 38, 255)
    };
    let bark_warm = if lit_top {
        rgba(140, 99, 62, 255)
    } else {
        rgba(112, 76, 46, 255)
    };
    let bark_hi = if lit_top {
        rgba(162, 118, 76, 255)
    } else {
        rgba(130, 90, 56, 255)
    };
    let moss = rgba(78, 108, 56, 255);
    let cut_ring = rgba(214, 178, 126, 255);
    let cut_outer = rgba(182, 142, 92, 255);
    let cut_core = rgba(138, 96, 56, 255);

    let h = (y1 - y0).max(1);
    for y in y0..y1 {
        let rel = y - y0;
        let norm = (rel as f32 + 0.5) / h as f32;
        for x in x0..x1 {
            let wave = ((x * 5 + y * 11 + seed_off) % 19) == 0;
            let groove = ((x + y * 7 + seed_off) % 13) == 0;
            let moss_dot = lit_top && norm < 0.45 && ((x * 13 + y * 17 + seed_off) % 53) == 0;
            let col = if rel == 0 || rel == h - 1 {
                bark_deep
            } else if norm < 0.16 {
                bark_dark
            } else if norm < 0.38 {
                if groove {
                    bark_warm
                } else if moss_dot {
                    moss
                } else {
                    bark_hi
                }
            } else if norm < 0.54 {
                if wave { bark_mid } else { bark_warm }
            } else if norm >= 0.78 {
                bark_dark
            } else if wave {
                bark_dark
            } else if groove {
                bark_warm
            } else {
                bark_mid
            };
            sp.set(x, y, col);
        }
    }

    if x1 - x0 >= 24 && h >= 10 {
        let kx = (x0 + x1) / 2 + (seed_off % 5) - 2;
        let ky = y0 + h / 2;
        if kx > x0 + 6 && kx < x1 - 6 {
            sp.fill_ellipse(kx as f32, ky as f32, 2.2, 1.6, bark_dark);
            sp.set(kx, ky, bark_deep);
        }
    }

    let ry = ((h as f32) * 0.42).max(2.6);
    if cap_left && x1 - x0 >= 8 {
        let cx = (x0 + 3) as f32;
        let cy = (y0 as f32) + (h as f32) * 0.5;
        sp.fill_ellipse(cx, cy, 2.8, ry + 0.5, bark_deep);
        sp.fill_ellipse(cx, cy, 2.1, ry - 0.3, cut_outer);
        sp.fill_ellipse(cx, cy, 1.3, (ry - 1.2).max(1.0), cut_ring);
        sp.set(x0 + 3, y0 + h / 2, cut_core);
    }
    if cap_right && x1 - x0 >= 8 {
        let cx = (x1 - 4) as f32;
        let cy = (y0 as f32) + (h as f32) * 0.5;
        sp.fill_ellipse(cx, cy, 2.8, ry + 0.5, bark_deep);
        sp.fill_ellipse(cx, cy, 2.1, ry - 0.3, cut_outer);
        sp.fill_ellipse(cx, cy, 1.3, (ry - 1.2).max(1.0), cut_ring);
        sp.set(x1 - 4, y0 + h / 2, cut_core);
    }
}

/// Traza un tronco vertical cilíndrico con curvatura 3D real.
fn draw_cylindrical_v_log(
    sp: &mut Sprite,
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
    cap_top: bool,
    seed_off: i32,
) {
    let bark_deep = rgba(42, 26, 16, 255);
    let bark_dark = rgba(76, 50, 31, 255);
    let bark_mid = rgba(114, 78, 48, 255);
    let bark_warm = rgba(138, 97, 60, 255);
    let bark_hi = rgba(160, 116, 74, 255);
    let moss = rgba(78, 108, 56, 255);
    let cut_ring = rgba(214, 178, 126, 255);
    let cut_outer = rgba(182, 142, 92, 255);
    let cut_core = rgba(138, 96, 56, 255);

    let w = (x1 - x0).max(1);
    for y in y0..y1 {
        for x in x0..x1 {
            let rel = x - x0;
            let norm = (rel as f32 + 0.5) / w as f32;
            let wave = ((x * 9 + y * 5 + seed_off) % 19) == 0;
            let groove = ((x * 7 + y + seed_off) % 13) == 0;
            let moss_dot = norm < 0.45 && ((x * 17 + y * 11 + seed_off) % 59) == 0;
            let col = if rel == 0 || rel == w - 1 {
                bark_deep
            } else if norm < 0.16 {
                bark_dark
            } else if norm < 0.40 {
                if groove {
                    bark_warm
                } else if moss_dot {
                    moss
                } else {
                    bark_hi
                }
            } else if norm < 0.58 {
                if wave { bark_mid } else { bark_warm }
            } else if norm >= 0.80 {
                bark_dark
            } else if wave {
                bark_dark
            } else if groove {
                bark_warm
            } else {
                bark_mid
            };
            sp.set(x, y, col);
        }
    }

    if y1 - y0 >= 24 && w >= 10 {
        let kx = x0 + w / 2;
        let ky = (y0 + y1) / 2 + (seed_off % 5) - 2;
        if ky > y0 + 6 && ky < y1 - 6 {
            sp.fill_ellipse(kx as f32, ky as f32, 1.7, 2.3, bark_dark);
            sp.set(kx, ky, bark_deep);
        }
    }

    if cap_top && y1 - y0 >= 10 {
        let cx = (x0 as f32) + (w as f32) * 0.5;
        let cy = (y0 + 3) as f32;
        let rx = ((w as f32) * 0.40).max(2.8);
        sp.fill_ellipse(cx, cy, rx + 0.4, 2.8, bark_deep);
        sp.fill_ellipse(cx, cy, rx - 0.5, 2.1, cut_outer);
        sp.fill_ellipse(cx, cy, (rx - 1.8).max(1.3), 1.3, cut_ring);
        sp.set(x0 + w / 2, y0 + 3, cut_core);
    }
}

/// Dibuja los dos troncos frontales apilados (elevación 2.5D orientada al sur, más sombreada).
fn draw_front_wall_logs(
    sp: &mut Sprite,
    x0: i32,
    x1: i32,
    cap_left: bool,
    cap_right: bool,
    seed_off: i32,
) {
    draw_cylindrical_h_log(sp, x0, x1, 36, 46, cap_left, cap_right, false, seed_off + 7);
    draw_cylindrical_h_log(sp, x0, x1, 46, 56, cap_left, cap_right, false, seed_off + 19);
    sp.fill_rect(x0, 35, x1 - x0, 2, rgba(42, 26, 16, 255));
}

/// Dibuja la corona superior de troncos horizontales (vista 2.5D iluminada desde arriba).
fn draw_top_crown_h(
    sp: &mut Sprite,
    x0: i32,
    x1: i32,
    cap_left: bool,
    cap_right: bool,
    seed_off: i32,
) {
    draw_cylindrical_h_log(sp, x0, x1, 10, 23, cap_left, cap_right, true, seed_off + 3);
    draw_cylindrical_h_log(sp, x0, x1, 23, 36, cap_left, cap_right, true, seed_off + 11);
}

/// Dibuja tres troncos verticales cilíndricos emparejados (ancho uniforme x=12..52).
fn draw_paired_v_trunks(sp: &mut Sprite, y0: i32, y1: i32, cap_top: bool, seed_off: i32) {
    draw_cylindrical_v_log(sp, 12, 25, y0, y1, cap_top, seed_off + 5);
    draw_cylindrical_v_log(sp, 25, 39, y0, y1, cap_top, seed_off + 13);
    draw_cylindrical_v_log(sp, 39, 52, y0, y1, cap_top, seed_off + 23);
}

/// Dibuja un encastre limpio de troncos en esquinas/cruces dentro de x=12..52, y=10..36.
fn draw_corner_saddle_notch(
    sp: &mut Sprite,
    show_left_ends: bool,
    show_right_ends: bool,
    draw_bottom_crease: bool,
) {
    let bark_deep = rgba(42, 26, 16, 255);
    let bark_mid = rgba(114, 78, 48, 255);
    let cut_ring = rgba(214, 178, 126, 255);
    let cut_outer = rgba(182, 142, 92, 255);
    let cut_core = rgba(138, 96, 56, 255);

    if draw_bottom_crease {
        sp.fill_rect(12, 35, 40, 2, bark_deep);
    }
    if show_left_ends {
        for &cy in &[16i32, 29i32] {
            sp.fill_ellipse(15.0, cy as f32, 2.8, 4.4, bark_deep);
            sp.fill_ellipse(15.0, cy as f32, 2.0, 3.4, cut_outer);
            sp.fill_ellipse(15.0, cy as f32, 1.2, 2.0, cut_ring);
            sp.set(15, cy, cut_core);
        }
    } else if show_right_ends {
        for &cy in &[16i32, 29i32] {
            sp.fill_ellipse(48.0, cy as f32, 2.8, 4.4, bark_deep);
            sp.fill_ellipse(48.0, cy as f32, 2.0, 3.4, cut_outer);
            sp.fill_ellipse(48.0, cy as f32, 1.2, 2.0, cut_ring);
            sp.set(48, cy, cut_core);
        }
    } else {
        sp.fill_rect(30, 12, 4, 22, bark_deep);
        sp.fill_rect(31, 13, 2, 20, bark_mid);
    }
}

/// Aplica contorno respetando los lados conectados de la máscara NESW para evitar costuras.
fn apply_wall_outline_mask(sp: &mut Sprite, mask: u8) {
    let has_n = (mask & 1) != 0;
    let has_e = (mask & 2) != 0;
    let has_s = (mask & 4) != 0;
    let has_w = (mask & 8) != 0;
    let copy = sp.pixels.clone();
    let sw = sp.w;
    let w = sw as i32;
    let h = sp.h as i32;
    let outline = rgba(22, 17, 14, 248);

    let px_opaque = |cx: i32, cy: i32| -> bool {
        copy[((cy as usize) * sw + (cx as usize)) * 4 + 3] > 200
    };

    let is_opaque = |x: i32, y: i32| -> bool {
        if x < 0 {
            return has_w && (0..h).contains(&y) && px_opaque(0, y);
        }
        if x >= w {
            return has_e && (0..h).contains(&y) && px_opaque(w - 1, y);
        }
        if y < 0 {
            return has_n && (0..w).contains(&x) && px_opaque(x, 0);
        }
        if y >= h {
            return has_s && (0..w).contains(&x) && px_opaque(x, h - 1);
        }
        px_opaque(x, y)
    };

    for y in 0..h {
        for x in 0..w {
            if !is_opaque(x, y)
                && (is_opaque(x - 1, y)
                    || is_opaque(x + 1, y)
                    || is_opaque(x, y - 1)
                    || is_opaque(x, y + 1))
            {
                sp.set(x, y, outline);
            }
        }
    }
}

/// Genera sprite 64x64 de pared de TRONCOS 2.5D sin procesar con auto-tiling exacto (`mask`: N=1, E=2, S=4, W=8).
pub fn generate_wood_wall_64(mask: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let has_n = (mask & 1) != 0;
    let has_e = (mask & 2) != 0;
    let has_s = (mask & 4) != 0;
    let has_w = (mask & 8) != 0;

    let shadow = rgba(14, 16, 16, 102);
    let sx0 = if has_w { 0 } else { 11 };
    let sx1 = if has_e { 64 } else { 53 };
    if !has_s {
        sp.fill_rect(sx0, 56, sx1 - sx0, 5, shadow);
    } else {
        if has_w {
            sp.fill_rect(0, 56, 12, 5, shadow);
        }
        if has_e {
            sp.fill_rect(52, 56, 12, 5, shadow);
        }
        sp.fill_rect(9, 36, 3, 28, rgba(14, 16, 16, 68));
        sp.fill_rect(52, 36, 3, 28, rgba(14, 16, 16, 68));
    }

    if has_w {
        draw_top_crown_h(&mut sp, 0, 14, false, false, 1);
        draw_front_wall_logs(&mut sp, 0, 14, false, false, 2);
    }
    if has_e {
        draw_top_crown_h(&mut sp, 50, 64, false, false, 3);
        draw_front_wall_logs(&mut sp, 50, 64, false, false, 4);
    }

    if has_n {
        draw_paired_v_trunks(&mut sp, 0, 36, false, 7);
    }

    if has_s {
        if has_e || has_w {
            let cx0 = if has_w { 0 } else { 12 };
            let cx1 = if has_e { 64 } else { 52 };
            draw_paired_v_trunks(&mut sp, if has_n { 0 } else { 10 }, 64, false, 15);
            if !has_n {
                draw_top_crown_h(&mut sp, cx0, cx1, !has_w, !has_e, 11);
                if has_e && !has_w {
                    draw_cylindrical_v_log(&mut sp, 12, 25, 22, 64, false, 9);
                    draw_corner_saddle_notch(&mut sp, true, false, false);
                } else if has_w && !has_e {
                    draw_cylindrical_v_log(&mut sp, 39, 52, 22, 64, false, 19);
                    draw_corner_saddle_notch(&mut sp, false, true, false);
                } else {
                    draw_corner_saddle_notch(&mut sp, false, false, false);
                }
            } else {
                draw_corner_saddle_notch(&mut sp, !has_w, !has_e, false);
            }
        } else {
            let vy0 = if has_n { 0 } else { 10 };
            draw_paired_v_trunks(&mut sp, vy0, 64, !has_n, 23);
            if has_n {
                sp.fill_rect(12, 30, 40, 4, rgba(58, 40, 24, 255));
                sp.fill_rect(13, 31, 38, 2, rgba(146, 120, 78, 255));
            }
        }
    } else {
        let cx0 = if has_w { 0 } else { 12 };
        let cx1 = if has_e { 64 } else { 52 };
        if !has_n {
            draw_top_crown_h(&mut sp, cx0, cx1, !has_w, !has_e, 29);
            draw_front_wall_logs(&mut sp, cx0, cx1, !has_w, !has_e, 31);
            if has_e && has_w {
                sp.fill_rect(30, 10, 4, 46, rgba(58, 40, 24, 255));
                sp.fill_rect(31, 11, 2, 44, rgba(146, 120, 78, 255));
            }
        } else if !has_e && !has_w {
            draw_paired_v_trunks(&mut sp, 0, 36, false, 7);
            draw_front_wall_logs(&mut sp, 12, 52, true, true, 37);
        } else {
            draw_front_wall_logs(&mut sp, cx0, cx1, !has_w, !has_e, 41);
            draw_paired_v_trunks(&mut sp, 0, 36, false, 7);
            draw_corner_saddle_notch(&mut sp, !has_w, !has_e, true);
        }
    }

    apply_wall_outline_mask(&mut sp, mask);
    sp
}

/// Genera sprite 64x64 de plano (blueprint) translúcido conectado alineado 1:1 con el muro 2.5D.
pub fn generate_wall_blueprint_64(mask: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let has_n = (mask & 1) != 0;
    let has_e = (mask & 2) != 0;
    let has_s = (mask & 4) != 0;
    let has_w = (mask & 8) != 0;

    let fill = rgba(212, 166, 86, 62);
    let line = rgba(242, 202, 118, 225);

    sp.fill_rect(12, 10, 40, 46, fill);
    if has_n {
        sp.fill_rect(12, 0, 40, 10, fill);
        sp.fill_rect(12, 0, 2, 10, line);
        sp.fill_rect(50, 0, 2, 10, line);
    } else {
        for x in (12..52).step_by(6) {
            sp.fill_rect(x, 10, 4, 2, line);
        }
    }
    if has_s {
        sp.fill_rect(12, 56, 40, 8, fill);
        sp.fill_rect(12, 56, 2, 8, line);
        sp.fill_rect(50, 56, 2, 8, line);
    } else {
        for x in (12..52).step_by(6) {
            sp.fill_rect(x, 54, 4, 2, line);
        }
    }
    if has_w {
        sp.fill_rect(0, 10, 12, 46, fill);
        sp.fill_rect(0, 10, 12, 2, line);
        sp.fill_rect(0, 54, 12, 2, line);
    } else {
        for y in (10..56).step_by(6) {
            sp.fill_rect(12, y, 2, 4, line);
        }
    }
    if has_e {
        sp.fill_rect(52, 10, 12, 46, fill);
        sp.fill_rect(52, 10, 12, 2, line);
        sp.fill_rect(52, 54, 12, 2, line);
    } else {
        for y in (10..56).step_by(6) {
            sp.fill_rect(50, y, 2, 4, line);
        }
    }
    sp
}

/// Genera loseta 64x64 de suelo de tablones de madera encajados (con vetas y clavos).
pub fn generate_wood_floor_64() -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let base_tones = [
        rgba(148, 102, 58, 255),
        rgba(164, 116, 68, 255),
        rgba(138, 94, 52, 255),
        rgba(174, 126, 76, 255),
    ];
    let seam = rgba(74, 48, 28, 255);
    let hi = rgba(198, 150, 96, 255);
    let nail = rgba(52, 46, 44, 255);

    for row in 0..4 {
        let y0 = row * 16;
        let offset = if row % 2 == 0 { 0 } else { 24 };
        for y in y0..(y0 + 16) {
            for x in 0..64 {
                let is_h_seam = y == y0 || y == y0 + 15;
                let is_v_seam = ((x + offset) % 32) == 0;
                let board_idx = ((x + offset) / 32 + row * 3) % base_tones.len();
                let grain = ((x * 5 + y * 13) % 17) == 0;
                let col = if is_h_seam || is_v_seam {
                    seam
                } else if y == y0 + 1 {
                    hi
                } else if grain {
                    rgba(124, 82, 44, 255)
                } else {
                    base_tones[board_idx]
                };
                sp.set(x as i32, y as i32, col);
            }
        }
        // Clavos sutiles cerca de juntas
        for bx in [4, 28, 36, 60] {
            let nx = (bx + offset) % 64;
            if nx > 1 && nx < 62 {
                sp.set(nx as i32, (y0 + 3) as i32, nail);
                sp.set(nx as i32, (y0 + 12) as i32, nail);
            }
        }
    }
    sp
}

/// Genera plano translúcido 64x64 para suelo de tablones pendiente de construir.
pub fn generate_wood_floor_blueprint_64() -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let fill = rgba(196, 148, 86, 60);
    let line = rgba(232, 188, 114, 210);
    sp.fill_rect(2, 2, 60, 60, fill);
    for row in (16..64).step_by(16) {
        for x in (4..60).step_by(8) {
            sp.fill_rect(x, row, 4, 1, line);
        }
    }
    sp.fill_rect(2, 2, 60, 2, line);
    sp.fill_rect(2, 60, 60, 2, line);
    sp.fill_rect(2, 2, 2, 60, line);
    sp.fill_rect(60, 2, 2, 60, line);
    sp
}

/// Genera sprite 64x64 de puerta de madera conectada a muros (horizontal o vertical, cerrada o abierta).
pub fn generate_wood_door_64(vertical: bool, open: bool) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let post = rgba(96, 64, 38, 255);
    let post_hi = rgba(132, 92, 56, 255);
    let plank = rgba(168, 120, 68, 255);
    let plank_hi = rgba(198, 148, 92, 255);
    let plank_dark = rgba(118, 78, 44, 255);
    let iron = rgba(86, 94, 102, 255);
    let brass = rgba(232, 190, 92, 255);

    if !vertical {
        // Postes laterales enlazando muros E-O
        sp.fill_rect(0, 18, 12, 38, post);
        sp.fill_rect(2, 19, 8, 14, post_hi);
        sp.fill_rect(52, 18, 12, 38, post);
        sp.fill_rect(54, 19, 8, 14, post_hi);
        // Dintel superior ligero
        sp.fill_rect(10, 14, 44, 6, post);
        sp.fill_rect(12, 15, 40, 2, post_hi);

        if open {
            // Hoja batida hacia dentro en el lado izquierdo
            sp.fill_rect(12, 18, 10, 34, plank_dark);
            sp.fill_rect(13, 20, 7, 30, plank_hi);
            sp.fill_rect(12, 24, 9, 2, iron);
            sp.fill_rect(12, 42, 9, 2, iron);
        } else {
            // Hoja cerrada de tablones
            sp.fill_rect(12, 20, 40, 34, plank_dark);
            sp.fill_rect(14, 22, 36, 30, plank);
            for bx in (18..50).step_by(6) {
                sp.fill_rect(bx, 22, 1, 30, plank_dark);
                sp.fill_rect(bx + 1, 22, 2, 30, plank_hi);
            }
            sp.fill_rect(13, 27, 38, 3, post);
            sp.fill_rect(13, 42, 38, 3, post);
            sp.fill_rect(13, 28, 9, 2, iron);
            sp.fill_rect(13, 43, 9, 2, iron);
            sp.fill_rect(45, 34, 3, 4, brass);
        }
    } else {
        // Postes N-S y umbral vertical
        sp.fill_rect(14, 0, 36, 12, post);
        sp.fill_rect(16, 2, 32, 6, post_hi);
        sp.fill_rect(14, 52, 36, 12, post);
        sp.fill_rect(16, 54, 32, 6, post_hi);

        if open {
            sp.fill_rect(14, 12, 32, 10, plank_dark);
            sp.fill_rect(16, 13, 28, 7, plank_hi);
        } else {
            sp.fill_rect(22, 12, 20, 40, plank_dark);
            sp.fill_rect(24, 13, 16, 38, plank);
            sp.fill_rect(25, 14, 5, 36, plank_hi);
            sp.fill_rect(31, 13, 1, 38, plank_dark);
            sp.fill_rect(23, 18, 18, 2, iron);
            sp.fill_rect(23, 42, 18, 2, iron);
            sp.fill_rect(36, 30, 3, 4, brass);
        }
    }

    sp.apply_outline(rgba(22, 17, 14, 240));
    sp
}

/// Genera plano translúcido 64x64 para puerta de madera pendiente de construir.
pub fn generate_door_blueprint_64() -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let fill = rgba(124, 198, 214, 72);
    let line = rgba(164, 232, 244, 235);
    sp.fill_rect(12, 18, 40, 36, fill);
    sp.fill_rect(12, 18, 40, 2, line);
    sp.fill_rect(12, 52, 40, 2, line);
    sp.fill_rect(12, 18, 2, 36, line);
    sp.fill_rect(50, 18, 2, 36, line);
    sp.fill_rect(31, 20, 2, 32, line);
    sp
}

/// Genera sprite 64x64 de la Mesa del Carpintero (0 = plano, 1 = construida con sierra, prensa y tablón).
pub fn generate_carpenter_bench_64(built: bool) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    if !built {
        let fill = rgba(226, 176, 86, 65);
        let line = rgba(244, 206, 118, 230);
        sp.fill_rect(8, 20, 48, 30, fill);
        sp.fill_rect(8, 20, 48, 2, line);
        sp.fill_rect(8, 48, 48, 2, line);
        sp.fill_rect(8, 20, 2, 30, line);
        sp.fill_rect(54, 20, 2, 30, line);
        sp.fill_rect(18, 28, 28, 10, fill);
        return sp;
    }

    sp.fill_ellipse(32.0, 52.0, 23.0, 6.5, rgba(14, 16, 16, 110));

    let leg_dark = rgba(76, 48, 28, 255);
    let leg_mid = rgba(112, 74, 42, 255);
    let top_edge = rgba(96, 62, 34, 255);
    let top_mid = rgba(176, 128, 76, 255);
    let top_hi = rgba(208, 158, 98, 255);
    let steel = rgba(184, 196, 206, 255);
    let steel_dark = rgba(92, 102, 112, 255);
    let plank = rgba(222, 180, 116, 255);

    // Patas y traviesa inferior
    sp.fill_rect(11, 35, 6, 17, leg_dark);
    sp.fill_rect(12, 35, 3, 16, leg_mid);
    sp.fill_rect(47, 35, 6, 17, leg_dark);
    sp.fill_rect(48, 35, 3, 16, leg_mid);
    sp.fill_rect(16, 43, 32, 4, leg_dark);
    sp.fill_rect(16, 43, 32, 2, leg_mid);

    // Tablero grueso de trabajo
    sp.fill_rect(7, 21, 50, 15, top_edge);
    sp.fill_rect(9, 22, 46, 9, top_mid);
    sp.fill_rect(9, 22, 46, 3, top_hi);
    sp.fill_rect(8, 31, 48, 4, leg_mid);

    // Prensa lateral izquierda
    sp.fill_rect(5, 25, 4, 8, steel_dark);
    sp.fill_rect(3, 28, 4, 2, steel);

    // Tablón en proceso + sierra sobre la mesa
    sp.fill_rect(14, 24, 22, 5, plank);
    sp.fill_rect(14, 24, 3, 5, rgba(238, 204, 146, 255));
    // Sierra de mano a la derecha
    sp.fill_rect(40, 23, 11, 4, steel);
    sp.fill_rect(49, 22, 4, 6, rgba(162, 86, 44, 255));
    // Virutas de madera
    sp.set(22, 52, plank);
    sp.set(28, 53, plank);
    sp.set(39, 51, plank);

    sp.apply_outline(rgba(18, 20, 22, 240));
    sp
}
