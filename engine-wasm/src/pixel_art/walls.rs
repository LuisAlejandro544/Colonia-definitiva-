// pixel_art/walls.rs — Generador de paredes conectadas de troncos 64x64 (16 máscaras NESW)
// y sus planos translúcidos de construcción alineados 1:1 en Vista Centinela 2.5D.

use super::{rgba, Sprite};

/// Traza un tronco horizontal cilíndrico con curvatura 3D y tono configurable (corona vs cara frontal).
#[allow(clippy::too_many_arguments)]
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
            } else if norm >= 0.78 || wave {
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
            } else if norm >= 0.80 || wave {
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

/// Dibuja la fachada sur arquitectónica de la pared (tablas sombreadas, postes esquineros y zócalo basal).
fn draw_front_wall_logs(
    sp: &mut Sprite,
    x0: i32,
    x1: i32,
    cap_left: bool,
    cap_right: bool,
    seed_off: i32,
) {
    // Dos hiladas frontales de alzado sombreado (y=29..54) + zócalo pétreo basal (y=54..60)
    draw_cylindrical_h_log(sp, x0, x1, 29, 41, cap_left, cap_right, false, seed_off + 7);
    draw_cylindrical_h_log(sp, x0, x1, 41, 54, cap_left, cap_right, false, seed_off + 19);
    // Voladizo oscuro bajo la corona superior
    sp.fill_rect(x0, 28, x1 - x0, 2, rgba(34, 21, 13, 255));

    // Postes verticales de refuerzo en extremos libres para dar aspecto de muro real
    let post_dark = rgba(52, 34, 21, 255);
    let post_mid = rgba(88, 58, 36, 255);
    if cap_left && x1 - x0 >= 14 {
        sp.fill_rect(x0 + 1, 29, 5, 25, post_dark);
        sp.fill_rect(x0 + 2, 30, 3, 23, post_mid);
    }
    if cap_right && x1 - x0 >= 14 {
        sp.fill_rect(x1 - 6, 29, 5, 25, post_dark);
        sp.fill_rect(x1 - 5, 30, 3, 23, post_mid);
    }

    // Zócalo basal de piedra y madera asentado en tierra sin flotar
    let sill_deep = rgba(44, 46, 50, 255);
    let sill_mid = rgba(76, 78, 82, 255);
    let sill_hi = rgba(108, 108, 110, 255);
    sp.fill_rect(x0, 54, x1 - x0, 6, sill_deep);
    sp.fill_rect(x0, 55, x1 - x0, 3, sill_mid);
    sp.fill_rect(x0, 55, x1 - x0, 1, sill_hi);
    for sx in (x0 + 6..x1.saturating_sub(4)).step_by(12) {
        sp.fill_rect(sx, 55, 1, 4, sill_deep);
    }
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
    draw_cylindrical_h_log(sp, x0, x1, 6, 17, cap_left, cap_right, true, seed_off + 3);
    draw_cylindrical_h_log(sp, x0, x1, 17, 29, cap_left, cap_right, true, seed_off + 11);
}

/// Dibuja tres troncos verticales cilíndricos emparejados (ancho uniforme x=10..54).
fn draw_paired_v_trunks(sp: &mut Sprite, y0: i32, y1: i32, cap_top: bool, seed_off: i32) {
    draw_cylindrical_v_log(sp, 10, 24, y0, y1, cap_top, seed_off + 5);
    draw_cylindrical_v_log(sp, 24, 40, y0, y1, cap_top, seed_off + 13);
    draw_cylindrical_v_log(sp, 40, 54, y0, y1, cap_top, seed_off + 23);
}

/// Dibuja un encastre limpio de troncos en esquinas/cruces dentro de x=10..54, y=6..29.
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
        sp.fill_rect(10, 28, 44, 2, bark_deep);
    }
    if show_left_ends {
        for &cy in &[12i32, 23i32] {
            sp.fill_ellipse(13.0, cy as f32, 2.8, 4.0, bark_deep);
            sp.fill_ellipse(13.0, cy as f32, 2.0, 3.1, cut_outer);
            sp.fill_ellipse(13.0, cy as f32, 1.2, 1.8, cut_ring);
            sp.set(13, cy, cut_core);
        }
    } else if show_right_ends {
        for &cy in &[12i32, 23i32] {
            sp.fill_ellipse(50.0, cy as f32, 2.8, 4.0, bark_deep);
            sp.fill_ellipse(50.0, cy as f32, 2.0, 3.1, cut_outer);
            sp.fill_ellipse(50.0, cy as f32, 1.2, 1.8, cut_ring);
            sp.set(50, cy, cut_core);
        }
    } else {
        sp.fill_rect(30, 8, 4, 19, bark_deep);
        sp.fill_rect(31, 9, 2, 17, bark_mid);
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

/// Genera sprite 64x64 de pared de TRONCOS 2.5D arquitectónica con zócalo basal y auto-tiling NESW (`N=1, E=2, S=4, W=8`).
pub fn generate_wood_wall_64(mask: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let has_n = (mask & 1) != 0;
    let has_e = (mask & 2) != 0;
    let has_s = (mask & 4) != 0;
    let has_w = (mask & 8) != 0;

    let shadow = rgba(14, 16, 16, 118);
    let side_shadow = rgba(14, 16, 16, 72);
    let sx0 = if has_w { 0 } else { 9 };
    let sx1 = if has_e { 64 } else { 55 };
    if !has_s {
        sp.fill_rect(sx0, 60, sx1 - sx0, 4, shadow);
    } else {
        if has_w {
            sp.fill_rect(0, 60, 10, 4, shadow);
        }
        if has_e {
            sp.fill_rect(54, 60, 10, 4, shadow);
        }
        sp.fill_rect(7, 29, 3, 35, side_shadow);
        sp.fill_rect(54, 29, 3, 35, side_shadow);
    }

    if has_w {
        draw_top_crown_h(&mut sp, 0, 12, false, false, 1);
        draw_front_wall_logs(&mut sp, 0, 12, false, false, 2);
    }
    if has_e {
        draw_top_crown_h(&mut sp, 52, 64, false, false, 3);
        draw_front_wall_logs(&mut sp, 52, 64, false, false, 4);
    }

    if has_n {
        draw_paired_v_trunks(&mut sp, 0, 29, false, 7);
    }

    if has_s {
        if has_e || has_w {
            let cx0 = if has_w { 0 } else { 10 };
            let cx1 = if has_e { 64 } else { 54 };
            draw_paired_v_trunks(&mut sp, if has_n { 0 } else { 6 }, 64, false, 15);
            if !has_n {
                draw_top_crown_h(&mut sp, cx0, cx1, !has_w, !has_e, 11);
                if has_e && !has_w {
                    draw_cylindrical_v_log(&mut sp, 10, 24, 18, 64, false, 9);
                    draw_corner_saddle_notch(&mut sp, true, false, false);
                } else if has_w && !has_e {
                    draw_cylindrical_v_log(&mut sp, 40, 54, 18, 64, false, 19);
                    draw_corner_saddle_notch(&mut sp, false, true, false);
                } else {
                    draw_corner_saddle_notch(&mut sp, false, false, false);
                }
            } else {
                draw_corner_saddle_notch(&mut sp, !has_w, !has_e, false);
            }
        } else {
            let vy0 = if has_n { 0 } else { 6 };
            draw_paired_v_trunks(&mut sp, vy0, 64, !has_n, 23);
            if has_n {
                sp.fill_rect(10, 27, 44, 4, rgba(58, 40, 24, 255));
                sp.fill_rect(11, 28, 42, 2, rgba(146, 120, 78, 255));
            }
        }
    } else {
        let cx0 = if has_w { 0 } else { 10 };
        let cx1 = if has_e { 64 } else { 54 };
        if !has_n {
            draw_top_crown_h(&mut sp, cx0, cx1, !has_w, !has_e, 29);
            draw_front_wall_logs(&mut sp, cx0, cx1, !has_w, !has_e, 31);
            if has_e && has_w {
                sp.fill_rect(30, 6, 4, 48, rgba(58, 40, 24, 255));
                sp.fill_rect(31, 7, 2, 46, rgba(146, 120, 78, 255));
            }
        } else if !has_e && !has_w {
            draw_paired_v_trunks(&mut sp, 0, 29, false, 7);
            draw_front_wall_logs(&mut sp, 10, 54, true, true, 37);
        } else {
            draw_front_wall_logs(&mut sp, cx0, cx1, !has_w, !has_e, 41);
            draw_paired_v_trunks(&mut sp, 0, 29, false, 7);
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

    sp.fill_rect(10, 6, 44, 54, fill);
    if has_n {
        sp.fill_rect(10, 0, 44, 6, fill);
        sp.fill_rect(10, 0, 2, 6, line);
        sp.fill_rect(52, 0, 2, 6, line);
    } else {
        for x in (10..54).step_by(6) {
            sp.fill_rect(x, 6, 4, 2, line);
        }
    }
    if has_s {
        sp.fill_rect(10, 60, 44, 4, fill);
        sp.fill_rect(10, 60, 2, 4, line);
        sp.fill_rect(52, 60, 2, 4, line);
    } else {
        for x in (10..54).step_by(6) {
            sp.fill_rect(x, 58, 4, 2, line);
        }
    }
    if has_w {
        sp.fill_rect(0, 6, 10, 54, fill);
        sp.fill_rect(0, 6, 10, 2, line);
        sp.fill_rect(0, 58, 10, 2, line);
    } else {
        for y in (6..60).step_by(6) {
            sp.fill_rect(10, y, 2, 4, line);
        }
    }
    if has_e {
        sp.fill_rect(54, 6, 10, 54, fill);
        sp.fill_rect(54, 6, 10, 2, line);
        sp.fill_rect(54, 58, 10, 2, line);
    } else {
        for y in (6..60).step_by(6) {
            sp.fill_rect(52, y, 2, 4, line);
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
    let sill = rgba(76, 78, 82, 255);
    let iron = rgba(86, 94, 102, 255);
    let brass = rgba(232, 190, 92, 255);

    if !vertical {
        // Sombra y umbral pétreo enrasado con muros E-O
        sp.fill_rect(0, 56, 64, 5, rgba(14, 16, 16, 98));
        sp.fill_rect(10, 54, 44, 5, sill);
        // Postes laterales enlazando muros E-O
        sp.fill_rect(0, 12, 12, 44, post);
        sp.fill_rect(2, 13, 8, 14, post_hi);
        sp.fill_rect(52, 12, 12, 44, post);
        sp.fill_rect(54, 13, 8, 14, post_hi);
        // Dintel superior arquitectónico
        sp.fill_rect(10, 9, 44, 8, post);
        sp.fill_rect(12, 10, 40, 3, post_hi);

        if open {
            // Hoja batida hacia dentro en el lado izquierdo
            sp.fill_rect(12, 17, 10, 38, plank_dark);
            sp.fill_rect(13, 18, 7, 35, plank_hi);
            sp.fill_rect(12, 24, 9, 2, iron);
            sp.fill_rect(12, 44, 9, 2, iron);
        } else {
            // Hoja cerrada de tablones
            sp.fill_rect(12, 17, 40, 38, plank_dark);
            sp.fill_rect(14, 19, 36, 34, plank);
            for bx in (18..50).step_by(6) {
                sp.fill_rect(bx, 19, 1, 34, plank_dark);
                sp.fill_rect(bx + 1, 19, 2, 34, plank_hi);
            }
            sp.fill_rect(13, 26, 38, 3, post);
            sp.fill_rect(13, 43, 38, 3, post);
            sp.fill_rect(13, 27, 9, 2, iron);
            sp.fill_rect(13, 44, 9, 2, iron);
            sp.fill_rect(45, 34, 3, 4, brass);
        }
    } else {
        // Postes N-S y umbral vertical alineados con ancho x=10..54
        sp.fill_rect(10, 0, 44, 10, post);
        sp.fill_rect(12, 2, 40, 5, post_hi);
        sp.fill_rect(10, 54, 44, 10, post);
        sp.fill_rect(12, 56, 40, 5, post_hi);

        if open {
            sp.fill_rect(12, 10, 36, 10, plank_dark);
            sp.fill_rect(14, 11, 32, 7, plank_hi);
        } else {
            sp.fill_rect(21, 10, 22, 44, plank_dark);
            sp.fill_rect(23, 11, 18, 42, plank);
            sp.fill_rect(24, 12, 6, 40, plank_hi);
            sp.fill_rect(31, 11, 1, 42, plank_dark);
            sp.fill_rect(22, 18, 20, 2, iron);
            sp.fill_rect(22, 44, 20, 2, iron);
            sp.fill_rect(37, 30, 3, 4, brass);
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
    sp.fill_rect(10, 12, 44, 46, fill);
    sp.fill_rect(10, 12, 44, 2, line);
    sp.fill_rect(10, 56, 44, 2, line);
    sp.fill_rect(10, 12, 2, 46, line);
    sp.fill_rect(52, 12, 2, 46, line);
    sp.fill_rect(31, 14, 2, 42, line);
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

/// Genera la Mesa del Carpintero rotada en 4 direcciones (`0=Sur`, `1=Este`, `2=Norte`, `3=Oeste`).
pub fn generate_carpenter_bench_rot_64(built: bool, rot: u8) -> Sprite {
    let dir = rot % 4;
    if dir == 0 {
        return generate_carpenter_bench_64(built);
    }
    let mut sp = Sprite::new(64, 64);
    if !built {
        let fill = rgba(226, 176, 86, 65);
        let line = rgba(244, 206, 118, 230);
        let front = rgba(254, 234, 156, 255);
        match dir {
            1 => {
                sp.fill_rect(18, 8, 28, 48, fill);
                sp.fill_rect(18, 8, 28, 2, line);
                sp.fill_rect(18, 54, 28, 2, line);
                sp.fill_rect(18, 8, 2, 48, line);
                sp.fill_rect(44, 8, 2, 48, front);
                sp.fill_rect(26, 18, 10, 28, fill);
            }
            2 => {
                sp.fill_rect(8, 16, 48, 30, fill);
                sp.fill_rect(8, 16, 48, 2, front);
                sp.fill_rect(8, 44, 48, 2, line);
                sp.fill_rect(8, 16, 2, 30, line);
                sp.fill_rect(54, 16, 2, 30, line);
                sp.fill_rect(18, 24, 28, 10, fill);
            }
            _ => {
                sp.fill_rect(18, 8, 28, 48, fill);
                sp.fill_rect(18, 8, 28, 2, line);
                sp.fill_rect(18, 54, 28, 2, line);
                sp.fill_rect(18, 8, 2, 48, front);
                sp.fill_rect(44, 8, 2, 48, line);
                sp.fill_rect(26, 18, 10, 28, fill);
            }
        }
        return sp;
    }

    let leg_dark = rgba(76, 48, 28, 255);
    let leg_mid = rgba(112, 74, 42, 255);
    let top_edge = rgba(96, 62, 34, 255);
    let top_mid = rgba(176, 128, 76, 255);
    let top_hi = rgba(208, 158, 98, 255);
    let steel = rgba(184, 196, 206, 255);
    let steel_dark = rgba(92, 102, 112, 255);
    let plank = rgba(222, 180, 116, 255);

    match dir {
        1 => {
            // Orientación Este: mesa vertical con prensa hacia la derecha
            sp.fill_ellipse(32.0, 54.0, 15.0, 6.0, rgba(14, 16, 16, 108));
            sp.fill_rect(18, 48, 6, 8, leg_dark);
            sp.fill_rect(38, 48, 6, 8, leg_dark);
            sp.fill_rect(16, 8, 30, 44, top_edge);
            sp.fill_rect(18, 10, 25, 36, top_mid);
            sp.fill_rect(18, 10, 7, 36, top_hi);
            sp.fill_rect(17, 45, 28, 5, leg_mid);
            sp.fill_rect(45, 24, 5, 10, steel_dark);
            sp.fill_rect(48, 28, 4, 2, steel);
            sp.fill_rect(23, 14, 6, 20, plank);
            sp.fill_rect(32, 28, 5, 12, steel);
            sp.fill_rect(31, 39, 7, 4, rgba(162, 86, 44, 255));
        }
        2 => {
            // Orientación Norte: prensa trasera y tablón invertido
            sp.fill_ellipse(32.0, 51.0, 23.0, 6.5, rgba(14, 16, 16, 110));
            sp.fill_rect(11, 34, 6, 17, leg_dark);
            sp.fill_rect(47, 34, 6, 17, leg_dark);
            sp.fill_rect(16, 42, 32, 4, leg_dark);
            sp.fill_rect(7, 17, 50, 17, top_edge);
            sp.fill_rect(9, 19, 46, 10, top_mid);
            sp.fill_rect(9, 27, 46, 3, top_hi);
            sp.fill_rect(8, 31, 48, 4, leg_mid);
            sp.fill_rect(55, 21, 4, 8, steel_dark);
            sp.fill_rect(57, 24, 4, 2, steel);
            sp.fill_rect(28, 21, 22, 5, plank);
            sp.fill_rect(13, 20, 11, 4, steel);
            sp.fill_rect(11, 19, 4, 6, rgba(162, 86, 44, 255));
        }
        _ => {
            // Orientación Oeste: mesa vertical con prensa hacia la izquierda
            sp.fill_ellipse(32.0, 54.0, 15.0, 6.0, rgba(14, 16, 16, 108));
            sp.fill_rect(20, 48, 6, 8, leg_dark);
            sp.fill_rect(40, 48, 6, 8, leg_dark);
            sp.fill_rect(18, 8, 30, 44, top_edge);
            sp.fill_rect(20, 10, 25, 36, top_mid);
            sp.fill_rect(20, 10, 7, 36, top_hi);
            sp.fill_rect(19, 45, 28, 5, leg_mid);
            sp.fill_rect(14, 24, 5, 10, steel_dark);
            sp.fill_rect(12, 28, 4, 2, steel);
            sp.fill_rect(34, 15, 6, 20, plank);
            sp.fill_rect(25, 28, 5, 12, steel);
            sp.fill_rect(24, 39, 7, 4, rgba(162, 86, 44, 255));
        }
    }

    sp.apply_outline(rgba(18, 20, 22, 240));
    sp
}

/// Genera sprite 64x64 de la Mesa de Cantero (`built = false` plano, `true` mesa de piedra y cincel).
pub fn generate_mason_bench_64(built: bool) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    if !built {
        let fill = rgba(146, 166, 186, 68);
        let line = rgba(188, 212, 232, 230);
        sp.fill_rect(8, 20, 48, 30, fill);
        sp.fill_rect(8, 20, 48, 2, line);
        sp.fill_rect(8, 48, 48, 2, line);
        sp.fill_rect(8, 20, 2, 30, line);
        sp.fill_rect(54, 20, 2, 30, line);
        sp.fill_rect(18, 28, 28, 10, fill);
        return sp;
    }

    sp.fill_ellipse(32.0, 52.0, 23.0, 6.5, rgba(14, 16, 16, 110));

    let stone_dark = rgba(76, 82, 90, 255);
    let stone_mid = rgba(124, 132, 140, 255);
    let stone_hi = rgba(170, 178, 186, 255);
    let wood_dark = rgba(88, 58, 34, 255);
    let wood_mid = rgba(146, 102, 58, 255);
    let steel = rgba(196, 210, 222, 255);

    // Soportes gruesos de mampostería
    sp.fill_rect(10, 35, 8, 17, stone_dark);
    sp.fill_rect(11, 35, 4, 16, stone_mid);
    sp.fill_rect(46, 35, 8, 17, stone_dark);
    sp.fill_rect(47, 35, 4, 16, stone_mid);
    sp.fill_rect(17, 43, 30, 5, wood_dark);

    // Tablero robusto reforzado de losa
    sp.fill_rect(7, 21, 50, 15, stone_dark);
    sp.fill_rect(9, 22, 46, 9, stone_mid);
    sp.fill_rect(9, 22, 46, 3, stone_hi);

    // Bloque de piedra a medio cincelar + cincel y mazo de cantero
    sp.fill_rect(14, 17, 16, 10, stone_dark);
    sp.fill_rect(15, 18, 14, 7, stone_hi);
    sp.fill_rect(35, 25, 12, 3, steel);
    sp.fill_rect(47, 25, 5, 3, wood_mid);
    sp.fill_rect(38, 19, 8, 4, wood_dark);
    sp.fill_rect(42, 22, 2, 7, wood_mid);
    // Virutas de piedra
    sp.set(22, 52, stone_hi);
    sp.set(29, 53, stone_mid);
    sp.set(37, 51, stone_hi);

    sp.apply_outline(rgba(18, 20, 22, 240));
    sp
}

/// Genera la Mesa de Cantero rotada en 4 direcciones (`0=Sur`, `1=Este`, `2=Norte`, `3=Oeste`).
pub fn generate_mason_bench_rot_64(built: bool, rot: u8) -> Sprite {
    let dir = rot % 4;
    if dir == 0 {
        return generate_mason_bench_64(built);
    }
    let mut sp = Sprite::new(64, 64);
    if !built {
        let fill = rgba(146, 166, 186, 68);
        let line = rgba(188, 212, 232, 230);
        let front = rgba(226, 244, 255, 255);
        match dir {
            1 => {
                sp.fill_rect(18, 8, 28, 48, fill);
                sp.fill_rect(18, 8, 28, 2, line);
                sp.fill_rect(18, 54, 28, 2, line);
                sp.fill_rect(18, 8, 2, 48, line);
                sp.fill_rect(44, 8, 2, 48, front);
                sp.fill_rect(26, 18, 10, 28, fill);
            }
            2 => {
                sp.fill_rect(8, 16, 48, 30, fill);
                sp.fill_rect(8, 16, 48, 2, front);
                sp.fill_rect(8, 44, 48, 2, line);
                sp.fill_rect(8, 16, 2, 30, line);
                sp.fill_rect(54, 16, 2, 30, line);
                sp.fill_rect(18, 24, 28, 10, fill);
            }
            _ => {
                sp.fill_rect(18, 8, 28, 48, fill);
                sp.fill_rect(18, 8, 28, 2, line);
                sp.fill_rect(18, 54, 28, 2, line);
                sp.fill_rect(18, 8, 2, 48, front);
                sp.fill_rect(44, 8, 2, 48, line);
                sp.fill_rect(26, 18, 10, 28, fill);
            }
        }
        return sp;
    }

    let stone_dark = rgba(76, 82, 90, 255);
    let stone_mid = rgba(124, 132, 140, 255);
    let stone_hi = rgba(170, 178, 186, 255);
    let wood_dark = rgba(88, 58, 34, 255);
    let wood_mid = rgba(146, 102, 58, 255);
    let steel = rgba(196, 210, 222, 255);

    match dir {
        1 => {
            sp.fill_ellipse(32.0, 54.0, 15.0, 6.0, rgba(14, 16, 16, 108));
            sp.fill_rect(18, 48, 7, 8, stone_dark);
            sp.fill_rect(38, 48, 7, 8, stone_dark);
            sp.fill_rect(16, 8, 30, 44, stone_dark);
            sp.fill_rect(18, 10, 25, 36, stone_mid);
            sp.fill_rect(18, 10, 7, 36, stone_hi);
            sp.fill_rect(17, 45, 28, 5, wood_dark);
            sp.fill_rect(22, 13, 12, 13, stone_dark);
            sp.fill_rect(23, 14, 10, 9, stone_hi);
            sp.fill_rect(28, 32, 12, 3, steel);
            sp.fill_rect(34, 37, 6, 4, wood_mid);
        }
        2 => {
            sp.fill_ellipse(32.0, 51.0, 23.0, 6.5, rgba(14, 16, 16, 110));
            sp.fill_rect(10, 34, 8, 17, stone_dark);
            sp.fill_rect(46, 34, 8, 17, stone_dark);
            sp.fill_rect(17, 42, 30, 5, wood_dark);
            sp.fill_rect(7, 17, 50, 17, stone_dark);
            sp.fill_rect(9, 19, 46, 10, stone_mid);
            sp.fill_rect(9, 27, 46, 3, stone_hi);
            sp.fill_rect(34, 16, 16, 10, stone_dark);
            sp.fill_rect(35, 17, 14, 7, stone_hi);
            sp.fill_rect(15, 23, 12, 3, steel);
            sp.fill_rect(12, 23, 5, 3, wood_mid);
        }
        _ => {
            sp.fill_ellipse(32.0, 54.0, 15.0, 6.0, rgba(14, 16, 16, 108));
            sp.fill_rect(19, 48, 7, 8, stone_dark);
            sp.fill_rect(39, 48, 7, 8, stone_dark);
            sp.fill_rect(18, 8, 30, 44, stone_dark);
            sp.fill_rect(20, 10, 25, 36, stone_mid);
            sp.fill_rect(20, 10, 7, 36, stone_hi);
            sp.fill_rect(19, 45, 28, 5, wood_dark);
            sp.fill_rect(30, 14, 12, 13, stone_dark);
            sp.fill_rect(31, 15, 10, 9, stone_hi);
            sp.fill_rect(22, 33, 12, 3, steel);
            sp.fill_rect(20, 37, 6, 4, wood_mid);
        }
    }

    sp.apply_outline(rgba(18, 20, 22, 240));
    sp
}

/// Genera sprite 64x64 de Horno de mampostería (`built = false` plano, `true` con 2 frames de fuego).
pub fn generate_furnace_64(built: bool, frame: usize) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    if !built {
        let fill = rgba(226, 134, 74, 68);
        let line = rgba(248, 178, 112, 230);
        sp.fill_rect(16, 16, 32, 36, fill);
        sp.fill_rect(16, 16, 32, 2, line);
        sp.fill_rect(16, 50, 32, 2, line);
        sp.fill_rect(16, 16, 2, 36, line);
        sp.fill_rect(46, 16, 2, 36, line);
        sp.fill_rect(24, 34, 16, 16, line);
        return sp;
    }

    sp.fill_ellipse(32.0, 54.0, 20.0, 6.0, rgba(14, 16, 16, 115));

    let stone_dark = rgba(66, 70, 76, 255);
    let stone_mid = rgba(108, 114, 122, 255);
    let stone_hi = rgba(154, 162, 170, 255);
    let soot = rgba(34, 32, 34, 255);
    let flame_outer = rgba(232, 102, 36, 255);
    let flame_core = rgba(252, 208, 92, 255);

    // Chimenea superior
    sp.fill_rect(24, 9, 16, 12, stone_dark);
    sp.fill_rect(25, 10, 14, 10, stone_mid);
    sp.fill_rect(23, 8, 18, 3, stone_hi);
    // Humo sutil animado
    let sx = if frame.is_multiple_of(2) { 30.0 } else { 33.0 };
    sp.fill_ellipse(sx, 5.0, 4.0, 2.5, rgba(164, 170, 178, 130));

    // Cuerpo de ladrillo de piedra del horno
    sp.fill_rect(14, 20, 36, 32, stone_dark);
    sp.fill_rect(16, 22, 32, 28, stone_mid);
    sp.fill_rect(15, 20, 34, 3, stone_hi);
    for row in [27i32, 34, 41] {
        sp.fill_rect(16, row, 32, 1, stone_dark);
    }

    // Boca arqueada con fuego vivo
    sp.fill_rect(23, 35, 18, 15, soot);
    sp.fill_ellipse(32.0, 35.0, 9.0, 4.0, soot);
    let fshift = if frame.is_multiple_of(2) { -1.0 } else { 1.0 };
    sp.fill_ellipse(32.0 + fshift * 0.5, 44.0, 6.2, 5.2, flame_outer);
    sp.fill_ellipse(32.0 - fshift * 0.4, 45.0, 3.6, 3.2, flame_core);

    sp.apply_outline(rgba(18, 20, 22, 240));
    sp
}

/// Genera sprite 64x64 de Estatua conmemorativa de piedra (`built = false` plano, `true` escultura).
pub fn generate_statue_64(built: bool) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    if !built {
        let fill = rgba(154, 198, 224, 68);
        let line = rgba(196, 232, 248, 230);
        sp.fill_rect(18, 14, 28, 38, fill);
        sp.fill_rect(18, 14, 28, 2, line);
        sp.fill_rect(18, 50, 28, 2, line);
        sp.fill_rect(18, 14, 2, 38, line);
        sp.fill_rect(44, 14, 2, 38, line);
        return sp;
    }

    sp.fill_ellipse(32.0, 54.0, 17.0, 5.5, rgba(14, 16, 16, 110));

    let stone_dark = rgba(78, 86, 94, 255);
    let stone_mid = rgba(132, 142, 150, 255);
    let stone_hi = rgba(188, 198, 206, 255);
    let gold = rgba(226, 184, 84, 255);

    // Pedestal escalonado
    sp.fill_rect(16, 44, 32, 9, stone_dark);
    sp.fill_rect(18, 45, 28, 6, stone_mid);
    sp.fill_rect(18, 44, 28, 2, stone_hi);
    sp.fill_rect(20, 37, 24, 8, stone_dark);
    sp.fill_rect(22, 38, 20, 5, stone_mid);
    sp.fill_rect(26, 40, 12, 3, gold);

    // Figura esculpida de colono pionero
    sp.fill_rect(25, 22, 14, 16, stone_mid);
    sp.fill_rect(26, 23, 6, 14, stone_hi);
    sp.fill_capsule(25.0, 25.0, 20.0, 32.0, 2.0, stone_mid);
    sp.fill_capsule(39.0, 25.0, 44.0, 18.0, 2.0, stone_hi);
    // Cabeza con corona de laurel dorado
    sp.fill_ellipse(32.0, 16.0, 5.2, 5.4, stone_hi);
    sp.fill_rect(28, 11, 8, 2, gold);

    sp.apply_outline(rgba(18, 20, 22, 240));
    sp
}
