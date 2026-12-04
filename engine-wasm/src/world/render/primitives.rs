// world/render/primitives.rs — Primitivas raster por software en punto fijo 16.16:
// blitting de sprites con transparencia, rectángulos de color, bordes de zonas, anillos y corona del Líder.

use crate::pixel_art::{rgba, Sprite};

/// Dibuja el contorno perimetral compartido de zonas de almacenamiento, suelos o cultivos.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_zone_border(
    fb: &mut [u8],
    w: usize,
    h: usize,
    wx: f32,
    wy: f32,
    thick: f32,
    col: [u8; 4],
    has_n: bool,
    has_s: bool,
    has_w: bool,
    has_e: bool,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    if !has_n {
        fill_world_rect(fb, w, h, wx + 2.0, wy + 2.0, 60.0, thick, col, view_l, view_t, zoom);
    }
    if !has_s {
        fill_world_rect(
            fb,
            w,
            h,
            wx + 2.0,
            wy + 62.0 - thick,
            60.0,
            thick,
            col,
            view_l,
            view_t,
            zoom,
        );
    }
    if !has_w {
        fill_world_rect(fb, w, h, wx + 2.0, wy + 2.0, thick, 60.0, col, view_l, view_t, zoom);
    }
    if !has_e {
        fill_world_rect(
            fb,
            w,
            h,
            wx + 62.0 - thick,
            wy + 2.0,
            thick,
            60.0,
            col,
            view_l,
            view_t,
            zoom,
        );
    }
}

/// Blit optimizado en punto fijo 16.16 (sin divisiones ni floor() dentro del bucle interno de píxeles).
#[allow(clippy::too_many_arguments)]
pub(super) fn blit_sprite(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    sp: &Sprite,
    wx: f32,
    wy: f32,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let sx0 = ((wx - view_l) * zoom).floor() as i32;
    let sy0 = ((wy - view_t) * zoom).floor() as i32;
    let sx1 = ((wx + sp.w as f32 - view_l) * zoom).ceil() as i32;
    let sy1 = ((wy + sp.h as f32 - view_t) * zoom).ceil() as i32;

    if sx1 <= 0 || sy1 <= 0 || sx0 >= fb_w as i32 || sy0 >= fb_h as i32 {
        return;
    }

    let cx0 = sx0.max(0);
    let cy0 = sy0.max(0);
    let cx1 = sx1.min(fb_w as i32);
    let cy1 = sy1.min(fb_h as i32);
    let inv_zoom = 1.0 / zoom;
    let step_fp = (inv_zoom * 65536.0) as i32;
    let start_src_x_fp = (((cx0 as f32 + 0.5) * inv_zoom + view_l - wx) * 65536.0) as i32;
    let mut src_y_fp = (((cy0 as f32 + 0.5) * inv_zoom + view_t - wy) * 65536.0) as i32;
    let sp_w_i = sp.w as i32;
    let sp_h_i = sp.h as i32;

    for py in cy0..cy1 {
        let src_y = src_y_fp >> 16;
        src_y_fp += step_fp;
        if src_y < 0 || src_y >= sp_h_i {
            continue;
        }
        let dst_row = (py as usize) * fb_w;
        let src_row = (src_y as usize) * sp.w;
        let mut src_x_fp = start_src_x_fp;

        for px in cx0..cx1 {
            let src_x = src_x_fp >> 16;
            src_x_fp += step_fp;
            if src_x < 0 || src_x >= sp_w_i {
                continue;
            }
            let sidx = (src_row + src_x as usize) * 4;
            let a = sp.pixels[sidx + 3];
            if a == 0 {
                continue;
            }
            let didx = (dst_row + px as usize) * 4;
            if a == 255 {
                fb[didx] = sp.pixels[sidx];
                fb[didx + 1] = sp.pixels[sidx + 1];
                fb[didx + 2] = sp.pixels[sidx + 2];
                fb[didx + 3] = 255;
            } else {
                let sa = a as u16;
                let da = 255 - sa;
                fb[didx] = ((sp.pixels[sidx] as u16 * sa + fb[didx] as u16 * da) / 255) as u8;
                fb[didx + 1] =
                    ((sp.pixels[sidx + 1] as u16 * sa + fb[didx + 1] as u16 * da) / 255) as u8;
                fb[didx + 2] =
                    ((sp.pixels[sidx + 2] as u16 * sa + fb[didx + 2] as u16 * da) / 255) as u8;
                fb[didx + 3] = 255;
            }
        }
    }
}

/// Rellena un rectángulo en coordenadas de mundo con mezcla alfa directa sobre el framebuffer.
#[allow(clippy::too_many_arguments)]
pub(super) fn fill_world_rect(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    wx: f32,
    wy: f32,
    ww: f32,
    wh: f32,
    c: [u8; 4],
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let x0 = ((wx - view_l) * zoom).floor() as i32;
    let y0 = ((wy - view_t) * zoom).floor() as i32;
    let x1 = ((wx + ww - view_l) * zoom).ceil() as i32;
    let y1 = ((wy + wh - view_t) * zoom).ceil() as i32;
    let cx0 = x0.max(0);
    let cy0 = y0.max(0);
    let cx1 = x1.min(fb_w as i32);
    let cy1 = y1.min(fb_h as i32);
    let sa = c[3] as u16;
    let da = 255 - sa;
    for y in cy0..cy1 {
        let row = (y as usize) * fb_w;
        for x in cx0..cx1 {
            let idx = (row + x as usize) * 4;
            if sa == 255 {
                fb[idx] = c[0];
                fb[idx + 1] = c[1];
                fb[idx + 2] = c[2];
                fb[idx + 3] = 255;
            } else {
                fb[idx] = ((c[0] as u16 * sa + fb[idx] as u16 * da) / 255) as u8;
                fb[idx + 1] = ((c[1] as u16 * sa + fb[idx + 1] as u16 * da) / 255) as u8;
                fb[idx + 2] = ((c[2] as u16 * sa + fb[idx + 2] as u16 * da) / 255) as u8;
            }
        }
    }
}

/// Dibuja una elipse punteada de selección o aura de moral en perspectiva 2.5D.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_selection_ring(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    wx: f32,
    wy: f32,
    radius: f32,
    c: [u8; 4],
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let steps = 24;
    for i in 0..steps {
        let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
        let px = wx + a.cos() * radius;
        let py = wy + a.sin() * (radius * 0.45);
        fill_world_rect(fb, fb_w, fb_h, px - 1.0, py - 1.0, 2.0, 2.0, c, view_l, view_t, zoom);
    }
}

/// Dibuja la corona dorada en pixel art sobre la cabeza del Líder elegido por la colonia.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_leader_crown(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    cx: f32,
    cy: f32,
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let gold_dark = rgba(168, 114, 34, 255);
    let gold = rgba(238, 192, 68, 255);
    let gold_hi = rgba(254, 232, 138, 255);
    let gem = rgba(214, 68, 64, 255);
    fill_world_rect(fb, fb_w, fb_h, cx - 5.0, cy - 2.0, 10.0, 2.5, gold_dark, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx - 4.0, cy - 3.0, 8.0, 2.0, gold, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx - 4.5, cy - 5.5, 2.0, 3.0, gold_hi, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx - 1.0, cy - 6.0, 2.0, 3.5, gold_hi, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx + 2.5, cy - 5.5, 2.0, 3.0, gold_hi, view_l, view_t, zoom);
    fill_world_rect(fb, fb_w, fb_h, cx - 0.8, cy - 2.5, 1.6, 1.6, gem, view_l, view_t, zoom);
}

/// Mapa de bits 3x5 (5 filas de 3 bits) para dígitos `0..=9` y separador `/`.
#[inline]
fn glyph_3x5(ch: char) -> [u8; 5] {
    match ch {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        '/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        _ => [0b000, 0b000, 0b000, 0b000, 0b000],
    }
}

/// Dibuja una insignia pixel art compacta con texto numérico (ej. `4` o `2/6`) en coordenadas de mundo.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_pixel_text_badge(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    wx: f32,
    wy: f32,
    text: &str,
    fg: [u8; 4],
    bg: [u8; 4],
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let char_count = text.chars().count();
    if char_count == 0 {
        return;
    }
    let scale = 1.45_f32;
    let cw = 3.0 * scale;
    let gap = 1.15 * scale;
    let total_w = (char_count as f32) * cw + ((char_count.saturating_sub(1)) as f32) * gap;
    let total_h = 5.0 * scale;
    let pad_x = 2.0;
    let pad_y = 1.4;

    fill_world_rect(
        fb,
        fb_w,
        fb_h,
        wx - pad_x,
        wy - pad_y,
        total_w + pad_x * 2.0,
        total_h + pad_y * 2.0,
        bg,
        view_l,
        view_t,
        zoom,
    );

    let mut cur_x = wx;
    for ch in text.chars() {
        let rows = glyph_3x5(ch);
        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..3 {
                if (bits & (1 << (2 - rx))) != 0 {
                    fill_world_rect(
                        fb,
                        fb_w,
                        fb_h,
                        cur_x + rx as f32 * scale,
                        wy + ry as f32 * scale,
                        scale + 0.15,
                        scale + 0.15,
                        fg,
                        view_l,
                        view_t,
                        zoom,
                    );
                }
            }
        }
        cur_x += cw + gap;
    }
}

/// Dibuja una insignia numérica entera sobre objetos del suelo.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_pixel_number_badge(
    fb: &mut [u8],
    fb_w: usize,
    fb_h: usize,
    wx: f32,
    wy: f32,
    amount: i32,
    fg: [u8; 4],
    bg: [u8; 4],
    view_l: f32,
    view_t: f32,
    zoom: f32,
) {
    let text = amount.max(0).to_string();
    draw_pixel_text_badge(fb, fb_w, fb_h, wx, wy, &text, fg, bg, view_l, view_t, zoom);
}
