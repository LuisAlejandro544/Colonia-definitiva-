// pixel_art/colonist.rs — Generador procedural de sprites 48x48 para colonos humanos.
// Dibuja apariencia única por semilla, animaciones (Idle, Walk, Work, Carry, Swim, Sleep),
// manos articuladas, herramienta equipada y carga visible sobre los brazos.

use crate::noise::Rng;

use super::items::ToolKind;
use super::{rgba, Rgba, Sprite};

/// Dibuja una mano articulada pixel art en 48x48 (palma + nudillos + pulgar sutil).
fn draw_hand(sp: &mut Sprite, hx: i32, hy: i32, palm: Rgba, hi: Rgba, shade: Rgba, flip: bool) {
    sp.fill_rect(hx - 1, hy - 1, 3, 3, palm);
    sp.set(hx, hy - 1, hi);
    sp.set(hx + if flip { -1 } else { 1 }, hy, hi);
    sp.set(hx, hy + 1, shade);
    sp.set(hx + if flip { 1 } else { -1 }, hy - 1, palm);
}

/// Estados de animación soportados por los sprites 48x48 de colonos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColonistAnim {
    Idle = 0,
    Walk = 1,
    Work = 2,
    Carry = 3,
    Swim = 4,
    Sleep = 5,
}

/// Rasgos visuales deterministas generados por semilla para cada colono humano.
#[derive(Clone, Copy)]
pub struct ColonistAppearance {
    pub seed: u64,
    pub skin_base: Rgba,
    pub skin_hi: Rgba,
    pub skin_shade: Rgba,
    pub hair_base: Rgba,
    pub hair_shade: Rgba,
    pub tunic_base: Rgba,
    pub tunic_shade: Rgba,
    pub pants_col: Rgba,
    pub hair_style: u8, // 0: corto, 1: melena, 2: coleta, 3: flequillo/ondulado
}

impl ColonistAppearance {
    /// Deriva tonos de piel, cabello, túnica, pantalón y peinado desde `seed`.
    pub fn from_seed(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let skins = [
            (rgba(238, 198, 168, 255), rgba(250, 218, 190, 255), rgba(196, 152, 122, 255)),
            (rgba(219, 174, 138, 255), rgba(235, 194, 160, 255), rgba(176, 132, 98, 255)),
            (rgba(186, 138, 102, 255), rgba(206, 160, 124, 255), rgba(144, 102, 72, 255)),
            (rgba(142, 98, 68, 255), rgba(164, 118, 86, 255), rgba(104, 68, 46, 255)),
            (rgba(244, 212, 186, 255), rgba(254, 230, 208, 255), rgba(206, 168, 140, 255)),
        ];
        let hairs = [
            (rgba(44, 34, 30, 255), rgba(24, 18, 16, 255)),     // Negro azabache
            (rgba(92, 58, 38, 255), rgba(62, 36, 22, 255)),     // Castaño oscuro
            (rgba(148, 86, 46, 255), rgba(108, 58, 28, 255)),   // Cobrizo
            (rgba(196, 158, 84, 255), rgba(152, 116, 54, 255)), // Rubio cálido
            (rgba(74, 70, 68, 255), rgba(48, 44, 44, 255)),     // Cenizo
        ];
        let tunics = [
            (rgba(181, 88, 60, 255), rgba(126, 54, 36, 255)),   // Terracota
            (rgba(76, 122, 92, 255), rgba(48, 84, 62, 255)),    // Musgo
            (rgba(194, 145, 64, 255), rgba(138, 98, 36, 255)),  // Ocre
            (rgba(74, 114, 134, 255), rgba(48, 78, 94, 255)),   // Azul pizarra
            (rgba(142, 94, 126, 255), rgba(96, 58, 86, 255)),   // Borgoña suave
        ];
        let pants = [
            rgba(62, 54, 48, 255),
            rgba(52, 64, 72, 255),
            rgba(78, 62, 46, 255),
            rgba(48, 52, 50, 255),
        ];

        let sk = skins[(rng.next_u64() as usize) % skins.len()];
        let hr = hairs[(rng.next_u64() as usize) % hairs.len()];
        let tn = tunics[(rng.next_u64() as usize) % tunics.len()];
        let pn = pants[(rng.next_u64() as usize) % pants.len()];
        let hair_style = (rng.next_u64() % 4) as u8;
        Self {
            seed,
            skin_base: sk.0,
            skin_hi: sk.1,
            skin_shade: sk.2,
            hair_base: hr.0,
            hair_shade: hr.1,
            tunic_base: tn.0,
            tunic_shade: tn.1,
            pants_col: pn,
            hair_style,
        }
    }
}

/// Dibuja en la mano derecha del colono la herramienta equipada (Pala, Pico, Espada, Hacha o Azada).
fn draw_tool_in_hand(sp: &mut Sprite, tool: ToolKind, hx: f32, hy: f32, dir_x: f32, working: bool, f: usize) {
    if tool == ToolKind::None {
        return;
    }
    let side = if dir_x < 0.0 { -1.0 } else { 1.0 };
    let swing = if working && f == 2 { 3.5 } else { 0.0 };
    let wood = rgba(132, 90, 52, 255);
    let wood_hi = rgba(164, 118, 72, 255);
    let steel = rgba(182, 194, 202, 255);
    let steel_hi = rgba(226, 236, 242, 255);
    let steel_dark = rgba(108, 118, 126, 255);
    let gold = rgba(212, 170, 74, 255);

    let tx = hx + side * (5.5 + swing * 0.6);
    let ty = hy - 7.0 + swing * 1.4;
    let bx = hx - side * 2.0;
    let by = hy + 3.0;

    match tool {
        ToolKind::Shovel => {
            sp.fill_capsule(bx, by, tx, ty, 0.85, wood);
            sp.fill_rect(bx.round() as i32 - 1, by.round() as i32, 3, 1, wood_hi);
            let ix = tx.round() as i32;
            let iy = ty.round() as i32;
            sp.fill_rect(ix - 2, iy - 2, 5, 2, steel_dark);
            sp.fill_rect(ix - 1, iy - 4, 3, 3, steel);
            sp.set(ix, iy - 5, steel_hi);
            sp.set(ix - 1, iy - 3, steel_hi);
        }
        ToolKind::Pickaxe => {
            sp.fill_capsule(bx, by, tx, ty, 0.85, wood);
            sp.fill_capsule(tx - 4.0, ty + 1.5, tx + 4.0, ty + 1.5, 0.9, steel);
            sp.set((tx - 4.0).round() as i32, (ty + 2.5).round() as i32, steel_hi);
            sp.set((tx + 4.0).round() as i32, (ty + 2.5).round() as i32, steel_hi);
        }
        ToolKind::Sword => {
            let hilt_x = hx + side * 1.0;
            let hilt_y = hy - 1.0;
            let tip_x = hx + side * (7.5 + swing * 0.7);
            let tip_y = hy - 9.5 + swing * 1.8;
            sp.fill_capsule(hx - side, hy + 2.0, hilt_x, hilt_y, 0.85, wood_hi);
            sp.fill_rect(hilt_x.round() as i32 - 2, hilt_y.round() as i32, 5, 1, gold);
            sp.fill_capsule(hilt_x, hilt_y - 1.0, tip_x, tip_y, 1.0, steel);
            sp.fill_capsule(hilt_x + side * 0.4, hilt_y - 1.5, tip_x, tip_y, 0.5, steel_hi);
        }
        ToolKind::Axe => {
            sp.fill_capsule(bx, by, tx, ty, 0.9, wood);
            let ix = tx.round() as i32;
            let iy = ty.round() as i32;
            let s = if side < 0.0 { -1 } else { 1 };
            sp.fill_rect(ix, iy - 1, 2, 2, steel_dark);
            sp.fill_rect(ix + s, iy - 2, 2, 3, steel);
            sp.fill_rect(ix + s * 2, iy - 2, 2, 5, steel);
            sp.fill_rect(ix + s * 3, iy - 2, 1, 5, steel_hi);
        }
        ToolKind::Hoe => {
            sp.fill_capsule(bx, by, tx, ty, 0.85, wood);
            let ix = tx.round() as i32;
            let iy = ty.round() as i32;
            let blade_x = if side < 0.0 { ix - 3 } else { ix };
            sp.fill_rect(blade_x, iy - 1, 4, 2, steel);
            sp.fill_rect(blade_x + if side < 0.0 { 0 } else { 3 }, iy + 1, 1, 2, steel_hi);
        }
        ToolKind::Chisel => {
            sp.fill_capsule(bx, by, tx - side * 1.5, ty + 2.0, 0.9, wood);
            let ix = (tx - side * 1.0).round() as i32;
            let iy = (ty + 1.0).round() as i32;
            sp.fill_capsule(ix as f32, iy as f32, tx + side * 1.2, ty - 2.5, 0.8, steel);
            sp.set((tx + side * 1.2).round() as i32, (ty - 2.5).round() as i32, steel_hi);
        }
        ToolKind::None => {}
    }
}

/// Genera un sprite 48x48 de colono HUMANO procedural en vista centinela con manos visibles, herramientas y carga.
/// `facing`: 0 = Sur (frente), 1 = Este (derecha), 2 = Norte (espalda), 3 = Oeste (izquierda).
/// `carry_kind`: 0=roble, 1=piedra, 2=bayas, 3..7=herramientas, 8=papas, 9=zanahorias, 10=palos,
/// 11..13=maderas, 14..18=carpintería, 19..20=semillas, 21=carbón, 22=cincel, 23=ladrillos,
/// 24=horno, 25=estatua, 26=brote de árbol.
pub fn generate_colonist_frame(
    app: &ColonistAppearance,
    anim: ColonistAnim,
    frame: usize,
    facing: u8,
    carry_kind: u8,
    equipped_tool: ToolKind,
) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    let f = frame % 4;

    if anim == ColonistAnim::Sleep {
        let breath = if f == 1 || f == 2 { -1.0 } else { 0.0 };
        sp.fill_ellipse(24.0, 39.0, 16.0, 5.0, rgba(14, 18, 18, 100));
        sp.fill_rect(10, 33, 28, 7, rgba(84, 72, 54, 255));
        sp.fill_rect(11, 34, 26, 5, rgba(112, 94, 68, 255));
        sp.fill_capsule(25.0, 35.0, 34.0, 36.0, 2.0, app.pants_col);
        sp.fill_rect(34, 34, 3, 3, rgba(44, 34, 28, 255));
        sp.fill_ellipse(22.0, 34.0 + breath * 0.5, 7.0, 3.6, app.tunic_base);
        sp.fill_ellipse(22.0, 35.0, 6.5, 2.4, app.tunic_shade);
        draw_hand(&mut sp, 22, (34.0 + breath * 0.5).round() as i32, app.skin_base, app.skin_hi, app.skin_shade, true);
        sp.fill_ellipse(13.5, 32.5, 4.6, 4.4, app.skin_base);
        sp.fill_ellipse(11.5, 31.2, 4.2, 2.6, app.hair_base);
        sp.fill_rect(13, 32, 2, 1, rgba(26, 28, 34, 255));
        sp.apply_outline(rgba(18, 20, 22, 255));
        return sp;
    }

    let phase = (f as f32) * std::f32::consts::FRAC_PI_2;
    let bob_y = match anim {
        ColonistAnim::Idle => if f == 1 || f == 2 { -1.0 } else { 0.0 },
        ColonistAnim::Walk | ColonistAnim::Carry => (phase.sin().abs() * -2.0).round(),
        ColonistAnim::Work => if f == 2 { 1.5 } else { -0.5 },
        ColonistAnim::Swim => (phase.sin() * 1.0).round(),
        ColonistAnim::Sleep => 0.0,
    };

    let cx = 24.0;
    let base_y = 38.0 + bob_y;
    let dir_x: f32 = match facing {
        1 => 1.0,
        3 => -1.0,
        _ => 0.0,
    };

    if anim != ColonistAnim::Swim {
        let stride = if anim == ColonistAnim::Walk || anim == ColonistAnim::Carry {
            phase.sin() * 3.2
        } else {
            0.0
        };
        let lx = cx - 2.6 + if facing == 1 || facing == 3 { stride } else { 0.0 };
        let rx = cx + 2.6 - if facing == 1 || facing == 3 { stride } else { 0.0 };
        let ly_off = if facing == 0 || facing == 2 { stride * 0.5 } else { 0.0 };
        let ry_off = if facing == 0 || facing == 2 { -stride * 0.5 } else { 0.0 };

        sp.fill_capsule(cx - 2.4, base_y - 5.0, lx, base_y + 2.0 + ly_off, 1.8, app.pants_col);
        sp.fill_capsule(cx + 2.4, base_y - 5.0, rx, base_y + 2.0 + ry_off, 1.8, app.pants_col);
        sp.fill_rect((lx - 1.5).round() as i32, (base_y + 2.0 + ly_off).round() as i32, 3, 2, rgba(44, 34, 28, 255));
        sp.fill_rect((rx - 1.5).round() as i32, (base_y + 2.0 + ry_off).round() as i32, 3, 2, rgba(44, 34, 28, 255));
    }

    sp.fill_rect((cx - 5.0).round() as i32, (base_y - 14.0).round() as i32, 10, 10, app.tunic_base);
    sp.fill_rect((cx - 5.0).round() as i32, (base_y - 10.0).round() as i32, 10, 6, app.tunic_shade);
    sp.fill_rect((cx - 5.0).round() as i32, (base_y - 7.0).round() as i32, 10, 2, rgba(68, 46, 30, 255));
    sp.set(cx.round() as i32, (base_y - 7.0).round() as i32, rgba(212, 174, 88, 255));

    sp.fill_rect((cx - 1.5).round() as i32, (base_y - 16.0).round() as i32, 3, 3, app.skin_shade);

    let head_x = cx + dir_x * 0.8 + if anim == ColonistAnim::Work && f == 2 { dir_x * 1.6 } else { 0.0 };
    let head_y = base_y - 20.0;

    if app.hair_style == 1 {
        sp.fill_ellipse(head_x - dir_x * 1.2, head_y + 1.5, 5.8, 5.2, app.hair_shade);
    } else if app.hair_style == 2 {
        sp.fill_capsule(head_x - dir_x * 3.5, head_y - 1.0, head_x - dir_x * 5.8, head_y + 4.0, 1.8, app.hair_shade);
    }

    sp.fill_ellipse(head_x, head_y, 4.9, 5.1, app.skin_base);
    sp.fill_ellipse(head_x - 1.0, head_y - 1.0, 2.5, 2.5, app.skin_hi);
    if facing == 0 || facing == 2 {
        sp.fill_rect((head_x - 5.5).round() as i32, (head_y - 1.0).round() as i32, 1, 3, app.skin_shade);
        sp.fill_rect((head_x + 4.5).round() as i32, (head_y - 1.0).round() as i32, 1, 3, app.skin_shade);
    }

    if facing == 2 {
        sp.fill_ellipse(head_x, head_y - 1.0, 5.2, 5.2, app.hair_base);
        sp.fill_ellipse(head_x, head_y + 1.5, 4.6, 3.0, app.hair_shade);
    } else {
        sp.fill_ellipse(head_x, head_y - 3.6, 5.1, 2.8, app.hair_base);
        if app.hair_style == 3 {
            sp.fill_rect((head_x - 4.0).round() as i32, (head_y - 3.0).round() as i32, 5, 2, app.hair_shade);
        } else if app.hair_style == 0 {
            sp.fill_rect((head_x - 4.8).round() as i32, (head_y - 3.0).round() as i32, 1, 3, app.hair_shade);
            sp.fill_rect((head_x + 3.8).round() as i32, (head_y - 3.0).round() as i32, 1, 3, app.hair_shade);
        }
    }

    if facing != 2 {
        let blink = anim == ColonistAnim::Idle && f == 3;
        let eye_col = rgba(26, 28, 34, 255);
        let eye_offset = dir_x * 1.8;
        let ey = head_y.round() as i32;
        if blink {
            sp.fill_rect((head_x + eye_offset - 2.6).round() as i32, ey, 2, 1, eye_col);
            sp.fill_rect((head_x + eye_offset + 1.0).round() as i32, ey, 2, 1, eye_col);
        } else {
            sp.fill_rect((head_x + eye_offset - 2.6).round() as i32, ey - 1, 2, 2, eye_col);
            sp.fill_rect((head_x + eye_offset + 1.0).round() as i32, ey - 1, 2, 2, eye_col);
            sp.fill_rect((head_x + eye_offset - 2.8).round() as i32, ey - 2, 2, 1, app.hair_shade);
            sp.fill_rect((head_x + eye_offset + 1.0).round() as i32, ey - 2, 2, 1, app.hair_shade);
        }
        sp.set((head_x + eye_offset).round() as i32, ey + 2, app.skin_shade);
    }

    let (lhx, lhy, rhx, rhy) = match anim {
        ColonistAnim::Idle => {
            let sway = if f.is_multiple_of(2) { 0.0 } else { 0.8 };
            (cx - 7.5, base_y - 6.0 + sway, cx + 7.5, base_y - 6.0 - sway)
        }
        ColonistAnim::Walk => {
            let swing = phase.sin() * 4.0;
            (cx - 7.8 + dir_x * swing, base_y - 6.5 - swing * 0.5, cx + 7.8 - dir_x * swing, base_y - 6.5 + swing * 0.5)
        }
        ColonistAnim::Work => {
            let reach = match f {
                0 => -3.5,
                1 => -5.5,
                2 => 4.2,
                _ => 1.0,
            };
            let forward = dir_x * 6.0;
            (cx - 4.8 + forward + reach * 0.4, base_y - 10.0 + reach, cx + 4.8 + forward + reach * 0.4, base_y - 10.0 + reach)
        }
        ColonistAnim::Carry => (cx - 6.0, base_y - 16.0, cx + 6.0, base_y - 16.0),
        ColonistAnim::Swim => {
            let stroke = phase.cos() * 3.5;
            (cx - 9.0, base_y - 7.5 + stroke, cx + 9.0, base_y - 7.5 - stroke)
        }
        ColonistAnim::Sleep => (cx, base_y, cx, base_y),
    };

    let l_mid_x = (cx - 5.0 + lhx) * 0.5;
    let l_mid_y = (base_y - 12.0 + lhy) * 0.5;
    let r_mid_x = (cx + 5.0 + rhx) * 0.5;
    let r_mid_y = (base_y - 12.0 + rhy) * 0.5;

    sp.fill_capsule(cx - 4.8, base_y - 12.0, l_mid_x, l_mid_y, 1.7, app.tunic_shade);
    sp.fill_capsule(l_mid_x, l_mid_y, lhx, lhy, 1.3, app.skin_shade);

    sp.fill_capsule(cx + 4.8, base_y - 12.0, r_mid_x, r_mid_y, 1.7, app.tunic_base);
    sp.fill_capsule(r_mid_x, r_mid_y, rhx, rhy, 1.3, app.skin_base);

    draw_hand(&mut sp, lhx.round() as i32, lhy.round() as i32, app.skin_base, app.skin_hi, app.skin_shade, false);
    draw_hand(&mut sp, rhx.round() as i32, rhy.round() as i32, app.skin_base, app.skin_hi, app.skin_shade, true);

    if anim != ColonistAnim::Carry {
        draw_tool_in_hand(&mut sp, equipped_tool, rhx, rhy, dir_x, anim == ColonistAnim::Work, f);
    }

    if anim == ColonistAnim::Carry {
        let bx = cx.round() as i32;
        let by = (base_y - 19.0).round() as i32;
        match carry_kind {
            0 | 11 | 12 | 13 => {
                let (bark, ring) = match carry_kind {
                    11 => (rgba(132, 74, 46, 255), rgba(226, 186, 132, 255)),
                    12 => (rgba(128, 132, 114, 255), rgba(212, 214, 186, 255)),
                    13 => (rgba(154, 112, 62, 255), rgba(224, 190, 126, 255)),
                    _ => (rgba(116, 78, 46, 255), rgba(206, 170, 124, 255)),
                };
                sp.fill_rect(bx - 6, by - 2, 12, 4, bark);
                sp.fill_rect(bx - 6, by - 2, 2, 4, ring);
            }
            1 => {
                sp.fill_ellipse(bx as f32, by as f32, 5.0, 3.5, rgba(126, 134, 140, 255));
                sp.fill_ellipse((bx - 1) as f32, (by - 1) as f32, 2.5, 1.5, rgba(176, 184, 188, 255));
            }
            2 => {
                sp.fill_ellipse(bx as f32, by as f32, 5.0, 3.5, rgba(178, 124, 68, 255));
                sp.set(bx - 2, by - 2, rgba(214, 58, 66, 255));
                sp.set(bx + 1, by - 2, rgba(232, 86, 74, 255));
                sp.set(bx, by - 3, rgba(214, 58, 66, 255));
            }
            3..=7 => {
                let tk = ToolKind::from_u8(carry_kind - 2);
                draw_tool_in_hand(&mut sp, tk, (bx - 2) as f32, (by + 3) as f32, 1.0, false, 0);
            }
            8 => {
                // Papas cosechadas con sombra y brillo claro en las manos
                sp.fill_ellipse((bx - 2) as f32, (by + 1) as f32, 4.0, 2.8, rgba(164, 118, 62, 255));
                sp.fill_ellipse((bx + 2) as f32, by as f32, 3.8, 2.7, rgba(212, 162, 90, 255));
                sp.fill_ellipse((bx + 1) as f32, (by - 1) as f32, 2.0, 1.3, rgba(238, 196, 124, 255));
                sp.set(bx - 2, by + 1, rgba(104, 68, 36, 255));
                sp.set(bx + 3, by, rgba(104, 68, 36, 255));
            }
            9 => {
                // Zanahorias frescas con tallos verdes visibles en las manos
                sp.fill_capsule((bx - 5) as f32, (by + 1) as f32, (bx + 2) as f32, (by - 2) as f32, 1.7, rgba(226, 102, 28, 255));
                sp.fill_capsule((bx - 3) as f32, (by + 2) as f32, (bx + 3) as f32, (by - 1) as f32, 1.6, rgba(248, 146, 56, 255));
                sp.fill_rect(bx + 2, by - 4, 4, 3, rgba(84, 152, 64, 255));
                sp.set(bx + 5, by - 4, rgba(118, 188, 86, 255));
            }
            10 => {
                sp.fill_capsule((bx - 5) as f32, (by + 1) as f32, (bx + 5) as f32, (by - 2) as f32, 0.9, rgba(126, 92, 56, 255));
                sp.fill_capsule((bx - 5) as f32, (by - 1) as f32, (bx + 4) as f32, (by + 2) as f32, 0.9, rgba(154, 116, 72, 255));
                sp.fill_capsule((bx - 3) as f32, (by + 2) as f32, (bx + 5) as f32, (by - 1) as f32, 0.8, rgba(102, 74, 44, 255));
            }
            14 => {
                // Tablones aserrados
                sp.fill_rect(bx - 6, by - 3, 12, 3, rgba(188, 140, 82, 255));
                sp.fill_rect(bx - 6, by + 1, 12, 3, rgba(212, 166, 102, 255));
                sp.fill_rect(bx - 6, by - 3, 2, 7, rgba(228, 192, 136, 255));
            }
            15 => {
                // Vasos de madera
                sp.fill_rect(bx - 3, by - 3, 4, 6, rgba(176, 122, 68, 255));
                sp.fill_rect(bx + 1, by - 2, 3, 5, rgba(202, 148, 90, 255));
            }
            16 => {
                // Cubo de madera
                sp.fill_rect(bx - 4, by - 3, 8, 6, rgba(164, 116, 68, 255));
                sp.fill_rect(bx - 4, by - 1, 8, 1, rgba(84, 94, 104, 255));
                sp.fill_rect(bx - 3, by - 4, 6, 1, rgba(124, 184, 202, 255));
            }
            17 => {
                // Puerta de madera
                sp.fill_rect(bx - 4, by - 5, 8, 10, rgba(142, 96, 52, 255));
                sp.fill_rect(bx - 3, by - 4, 6, 8, rgba(182, 132, 78, 255));
                sp.fill_rect(bx - 3, by - 1, 6, 2, rgba(96, 62, 34, 255));
            }
            18 => {
                // Barril de madera
                sp.fill_ellipse(bx as f32, by as f32, 4.5, 5.0, rgba(154, 106, 62, 255));
                sp.fill_rect(bx - 4, by - 2, 8, 1, rgba(78, 86, 94, 255));
                sp.fill_rect(bx - 4, by + 1, 8, 1, rgba(78, 86, 94, 255));
            }
            19 => {
                // Saco de semillas de papa
                sp.fill_ellipse(bx as f32, by as f32, 4.2, 3.6, rgba(178, 142, 94, 255));
                sp.fill_rect(bx - 2, by - 4, 4, 2, rgba(212, 178, 124, 255));
                sp.fill_rect(bx - 1, by - 1, 2, 2, rgba(232, 208, 136, 255));
                sp.set(bx + 1, by - 5, rgba(102, 174, 74, 255));
            }
            20 => {
                // Saco de semillas de zanahoria (20)
                sp.fill_ellipse(bx as f32, by as f32, 4.2, 3.6, rgba(188, 128, 78, 255));
                sp.fill_rect(bx - 2, by - 4, 4, 2, rgba(224, 162, 108, 255));
                sp.fill_rect(bx - 1, by - 1, 2, 2, rgba(242, 124, 38, 255));
                sp.set(bx + 1, by - 5, rgba(102, 174, 74, 255));
            }
            21 => {
                // Trozos de Carbón mineral
                sp.fill_ellipse(bx as f32, by as f32, 4.8, 3.4, rgba(24, 26, 32, 255));
                sp.fill_ellipse((bx - 1) as f32, (by - 1) as f32, 2.2, 1.5, rgba(84, 96, 116, 255));
                sp.set(bx + 2, by, rgba(194, 112, 58, 255));
            }
            22 => {
                // Cincel de masón
                draw_tool_in_hand(&mut sp, ToolKind::Chisel, (bx - 2) as f32, (by + 3) as f32, 1.0, false, 0);
            }
            23 => {
                // Ladrillos de piedra
                sp.fill_rect(bx - 5, by - 2, 10, 3, rgba(124, 134, 142, 255));
                sp.fill_rect(bx - 4, by - 4, 8, 2, rgba(168, 178, 186, 255));
                sp.fill_rect(bx - 5, by + 1, 10, 2, rgba(86, 94, 102, 255));
            }
            24 => {
                // Horno de piedra portátil
                sp.fill_rect(bx - 4, by - 4, 8, 7, rgba(108, 114, 122, 255));
                sp.fill_rect(bx - 2, by - 1, 4, 4, rgba(232, 112, 44, 255));
            }
            25 => {
                // Estatua portátil
                sp.fill_rect(bx - 3, by - 5, 6, 8, rgba(164, 174, 182, 255));
                sp.fill_rect(bx - 2, by - 6, 4, 2, rgba(226, 184, 84, 255));
            }
            _ => {
                // Brote de árbol (26)
                sp.fill_ellipse(bx as f32, (by + 2) as f32, 3.5, 2.0, rgba(94, 64, 40, 255));
                sp.fill_rect(bx, by - 3, 1, 5, rgba(108, 74, 44, 255));
                sp.fill_ellipse((bx - 2) as f32, (by - 3) as f32, 2.2, 1.5, rgba(88, 152, 66, 255));
                sp.fill_ellipse((bx + 2) as f32, (by - 4) as f32, 2.2, 1.5, rgba(124, 184, 84, 255));
            }
        }
    }

    if anim == ColonistAnim::Swim {
        sp.fill_rect(14, 35, 20, 9, rgba(32, 92, 104, 150));
        sp.fill_rect(15, 34, 18, 1, rgba(164, 214, 210, 190));
    }

    sp.apply_outline(rgba(18, 20, 22, 255));
    sp
}
