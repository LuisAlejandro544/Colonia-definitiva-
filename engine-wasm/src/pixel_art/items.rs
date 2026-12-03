// pixel_art/items.rs — Sprites 48x48 de herramientas, recursos, menas, cantería y cultivos 64x64.
// Define `ToolKind` (incluyendo Cincel de masón), los 4 tipos de madera de bioma, Palos, Carbón,
// ladrillos/horno/estatua, brote de árbol, herramientas equipables, menas minables y cultivos.

use crate::noise::{hash2d_f32, Rng};

use super::{rgba, Sprite};

/// Tipos de herramientas equipables por los colonos y generadas en 48x48.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolKind {
    None = 0,
    Shovel = 1,  // Pala
    Pickaxe = 2, // Pico
    Sword = 3,   // Espada
    Axe = 4,     // Hacha
    Hoe = 5,     // Azada
    Chisel = 6,  // Cincel de masón
}

impl ToolKind {
    /// Convierte un código numérico (0..=6) al tipo de herramienta correspondiente.
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => ToolKind::Shovel,
            2 => ToolKind::Pickaxe,
            3 => ToolKind::Sword,
            4 => ToolKind::Axe,
            5 => ToolKind::Hoe,
            6 => ToolKind::Chisel,
            _ => ToolKind::None,
        }
    }

    /// Devuelve el nombre visible en español de la herramienta.
    pub fn label_es(self) -> &'static str {
        match self {
            ToolKind::None => "Manos libres",
            ToolKind::Shovel => "Pala",
            ToolKind::Pickaxe => "Pico",
            ToolKind::Sword => "Espada",
            ToolKind::Axe => "Hacha",
            ToolKind::Hoe => "Azada",
            ToolKind::Chisel => "Cincel",
        }
    }
}

/// Genera 4 variantes de troncos de madera por bioma en 48x48 (0=Roble, 1=Pino, 2=Sauce, 3=Palma).
pub fn generate_wood_48(wood_idx: u8) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 12.0, 4.0, rgba(14, 18, 18, 90));

    let (bark_dark, bark_light, ring_col, heart_col) = match wood_idx % 4 {
        0 => (
            rgba(104, 68, 40, 255),
            rgba(136, 92, 54, 255),
            rgba(206, 174, 126, 255),
            rgba(164, 122, 76, 255),
        ),
        1 => (
            rgba(116, 62, 38, 255),
            rgba(156, 86, 52, 255),
            rgba(232, 198, 142, 255),
            rgba(196, 148, 90, 255),
        ),
        2 => (
            rgba(112, 114, 98, 255),
            rgba(148, 150, 132, 255),
            rgba(218, 218, 188, 255),
            rgba(176, 178, 144, 255),
        ),
        _ => (
            rgba(132, 92, 50, 255),
            rgba(168, 122, 68, 255),
            rgba(226, 192, 132, 255),
            rgba(186, 142, 86, 255),
        ),
    };

    sp.fill_capsule(13.0, 35.0, 34.0, 33.0, 3.2, bark_dark);
    sp.fill_capsule(15.0, 30.0, 33.0, 29.0, 3.0, bark_light);
    if wood_idx % 4 == 3 {
        for x in (18..32).step_by(4) {
            sp.fill_rect(x, 28, 1, 5, bark_dark);
        }
    }
    sp.fill_ellipse(14.0, 30.0, 2.7, 2.7, ring_col);
    sp.set(14, 30, heart_col);
    sp.fill_ellipse(13.0, 35.0, 2.7, 2.7, ring_col);
    sp.set(13, 35, heart_col);

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera sprite 48x48 de Palos recogidos al cortar arbustos.
pub fn generate_sticks_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 11.5, 3.6, rgba(14, 18, 18, 85));

    let stick_dark = rgba(98, 70, 42, 255);
    let stick_mid = rgba(136, 98, 58, 255);
    let stick_hi = rgba(168, 126, 78, 255);
    let twig_leaf = rgba(96, 144, 68, 255);

    sp.fill_capsule(12.0, 36.0, 35.0, 27.0, 1.35, stick_dark);
    sp.fill_capsule(14.0, 30.0, 36.0, 34.0, 1.3, stick_mid);
    sp.fill_capsule(13.0, 33.0, 33.0, 23.0, 1.25, stick_hi);
    sp.fill_capsule(24.0, 28.0, 29.0, 21.0, 1.0, stick_mid);
    sp.fill_capsule(21.0, 32.0, 16.0, 25.0, 1.0, stick_dark);
    sp.fill_rect(22, 29, 3, 4, rgba(182, 152, 98, 255));
    sp.set(29, 20, twig_leaf);
    sp.set(30, 21, twig_leaf);

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera 3 tipos de Objetos / Recursos recolectables en 48x48 (Madera base, Piedra mineral, Frutos).
pub fn generate_resource_48(kind: u8) -> Sprite {
    if kind.is_multiple_of(3) {
        return generate_wood_48(0);
    }
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 12.0, 4.0, rgba(14, 18, 18, 90));

    if kind % 3 == 1 {
        sp.fill_ellipse(22.0, 34.0, 10.0, 6.5, rgba(84, 92, 98, 255));
        sp.fill_ellipse(28.0, 31.0, 7.0, 6.0, rgba(118, 128, 134, 255));
        sp.fill_ellipse(25.0, 27.0, 5.0, 4.0, rgba(154, 166, 172, 255));
        sp.fill_rect(26, 28, 2, 2, rgba(212, 226, 186, 255));
    } else {
        sp.fill_ellipse(24.0, 34.0, 9.0, 5.5, rgba(156, 106, 56, 255));
        sp.fill_ellipse(24.0, 31.0, 7.5, 3.5, rgba(196, 140, 78, 255));
        sp.fill_rect(19, 28, 3, 3, rgba(214, 58, 66, 255));
        sp.fill_rect(24, 27, 3, 3, rgba(232, 86, 74, 255));
        sp.fill_rect(27, 29, 3, 3, rgba(196, 44, 58, 255));
    }

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera las 5 herramientas pixel art 48x48 para el suelo/almacén (Pala, Pico, Espada, Hacha, Azada).
pub fn generate_tool_48(kind: ToolKind) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 11.0, 3.5, rgba(14, 18, 18, 85));

    let wood = rgba(128, 88, 52, 255);
    let wood_hi = rgba(164, 118, 72, 255);
    let wood_dark = rgba(88, 58, 32, 255);
    let steel = rgba(168, 182, 194, 255);
    let steel_hi = rgba(228, 238, 246, 255);
    let steel_dark = rgba(96, 108, 118, 255);
    let gold = rgba(218, 176, 78, 255);

    match kind {
        ToolKind::Shovel => {
            sp.fill_rect(9, 32, 6, 6, wood_dark);
            sp.fill_rect(10, 33, 4, 4, rgba(0, 0, 0, 0));
            sp.fill_capsule(10.0, 32.0, 14.0, 36.0, 1.3, wood);
            sp.fill_capsule(9.0, 37.0, 12.0, 34.0, 1.2, wood_hi);
            sp.fill_capsule(13.5, 34.5, 27.0, 21.0, 1.5, wood);
            sp.fill_capsule(14.0, 34.0, 26.5, 21.5, 0.7, wood_hi);
            sp.fill_capsule(25.5, 22.5, 28.0, 20.0, 1.9, steel_dark);
            let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
            for py in 9..26 {
                for px in 23..40 {
                    let dx = px as f32 - 27.5;
                    let dy = py as f32 - 20.5;
                    let u = (dx - dy) * inv_sqrt2;
                    let v = (dx + dy) * inv_sqrt2;
                    if (0.0..=13.2).contains(&u) {
                        let hw = if u < 4.5 {
                            4.8
                        } else {
                            4.8 * (1.0 - (u - 4.5) / 9.0)
                        };
                        if v.abs() <= hw {
                            let col = if u < 1.4 {
                                steel_dark
                            } else if v < -0.6 {
                                steel_hi
                            } else if v > 1.4 || v.abs() > hw - 1.0 {
                                steel_dark
                            } else {
                                steel
                            };
                            sp.set(px, py, col);
                        }
                    }
                }
            }
        }
        ToolKind::Pickaxe => {
            sp.fill_capsule(13.0, 36.0, 31.0, 18.0, 1.7, wood);
            sp.fill_capsule(14.0, 35.0, 30.0, 19.0, 0.8, wood_hi);
            sp.fill_capsule(21.0, 13.0, 30.0, 18.0, 2.1, steel);
            sp.fill_capsule(30.0, 18.0, 36.0, 27.0, 2.1, steel);
            sp.fill_capsule(22.0, 14.0, 29.0, 18.0, 1.0, steel_hi);
            sp.fill_rect(28, 16, 4, 4, steel_dark);
        }
        ToolKind::Sword => {
            sp.fill_capsule(13.0, 35.0, 18.0, 30.0, 1.6, wood);
            sp.fill_ellipse(12.5, 35.5, 2.2, 2.2, gold);
            sp.fill_capsule(15.0, 26.0, 22.0, 33.0, 1.6, gold);
            sp.fill_capsule(19.0, 29.0, 36.0, 12.0, 2.2, steel);
            sp.fill_capsule(19.5, 28.5, 36.0, 12.0, 1.0, steel_hi);
        }
        ToolKind::Axe => {
            sp.fill_capsule(11.0, 37.0, 30.0, 16.0, 1.65, wood);
            sp.fill_capsule(12.0, 36.0, 29.0, 17.0, 0.75, wood_hi);
            sp.fill_ellipse(11.0, 37.0, 2.4, 2.0, wood_dark);
            sp.fill_capsule(26.5, 14.5, 30.5, 18.5, 2.1, steel_dark);
            for py in 12..32 {
                for px in 27..42 {
                    let dx = px as f32 - 28.0;
                    let dy = py as f32 - 17.0;
                    let r = (dx * dx + dy * dy).sqrt();
                    let ang = dy.atan2(dx);
                    if (1.5..=12.2).contains(&r) && (-0.32..=1.08).contains(&ang) {
                        let edge_curve = 10.6 + ((ang - 0.35) * 1.4).cos() * 1.6;
                        if r <= edge_curve {
                            let col = if r >= edge_curve - 1.6 {
                                steel_hi
                            } else if r < 4.4 || ang < -0.15 || ang > 0.90 {
                                steel_dark
                            } else {
                                steel
                            };
                            sp.set(px, py, col);
                        }
                    }
                }
            }
        }
        ToolKind::Hoe | ToolKind::None => {
            sp.fill_capsule(12.0, 36.0, 31.0, 17.0, 1.6, wood);
            sp.fill_capsule(13.0, 35.0, 30.0, 18.0, 0.8, wood_hi);
            sp.fill_capsule(28.0, 14.0, 35.0, 24.0, 2.0, steel);
            sp.fill_rect(32, 20, 4, 5, steel_hi);
            sp.fill_rect(29, 15, 3, 3, steel_dark);
        }
        ToolKind::Chisel => {
            // Mango corto de madera torneada + virola metálica + hoja biselada de cincel de cantero
            sp.fill_capsule(12.0, 36.0, 22.0, 26.0, 2.1, wood);
            sp.fill_capsule(13.0, 35.0, 21.0, 27.0, 0.9, wood_hi);
            sp.fill_ellipse(11.5, 36.5, 2.3, 2.0, gold);
            sp.fill_capsule(21.0, 27.0, 24.0, 24.0, 2.2, steel_dark);
            sp.fill_capsule(24.0, 24.0, 35.0, 13.0, 1.8, steel);
            sp.fill_capsule(25.0, 23.0, 36.0, 12.0, 0.9, steel_hi);
            sp.fill_rect(33, 11, 4, 3, steel_hi);
        }
    }

    sp.apply_outline(rgba(18, 20, 22, 230));
    sp
}

/// Genera 3 variantes de Menas de Roca minables en 48x48 (0=Carbón mineral, 1=Férrica, 2=Cuarzo).
pub fn generate_ore_vein_48(seed: u64, variant: u8) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    let oseed = seed.wrapping_add(variant as u64 * 5113);
    let mut rng = Rng::new(oseed);

    sp.fill_ellipse(24.0, 40.0, 15.0, 5.5, rgba(14, 18, 18, 105));

    let (rock_dark, rock_mid, rock_hi, ore_dark, ore_bright) = match variant % 3 {
        0 => (
            rgba(48, 52, 58, 255),
            rgba(78, 84, 90, 255),
            rgba(118, 126, 134, 255),
            rgba(16, 18, 22, 255),
            rgba(104, 118, 138, 255),
        ),
        1 => (
            rgba(68, 62, 62, 255),
            rgba(104, 96, 94, 255),
            rgba(142, 134, 128, 255),
            rgba(156, 86, 46, 255),
            rgba(228, 154, 82, 255),
        ),
        _ => (
            rgba(60, 68, 76, 255),
            rgba(94, 104, 114, 255),
            rgba(136, 148, 158, 255),
            rgba(64, 128, 152, 255),
            rgba(158, 224, 238, 255),
        ),
    };

    sp.fill_ellipse(24.0, 34.0, 14.0, 9.0, rock_dark);
    sp.fill_ellipse(18.0, 30.0, 8.5, 8.0, rock_mid);
    sp.fill_ellipse(29.0, 31.0, 8.0, 7.5, rock_mid);
    sp.fill_ellipse(24.0, 24.0, 9.5, 8.5, rock_mid);
    sp.fill_ellipse(22.0, 21.0, 6.0, 5.0, rock_hi);
    sp.fill_ellipse(29.0, 27.0, 4.0, 3.2, rock_hi);

    let vein_count = if variant.is_multiple_of(3) { 11 } else { 8 };
    for _ in 0..vein_count {
        let vx = rng.range_i32(13, 34);
        let vy = rng.range_i32(18, 36);
        let vw = if variant.is_multiple_of(3) { 4 } else { 3 };
        sp.fill_rect(vx, vy, vw, 3, ore_dark);
        sp.set(vx + 1, vy, ore_bright);
        if rng.next_f32() > 0.45 {
            sp.set(vx + 1, vy + 1, ore_bright);
        }
    }

    sp.apply_outline(rgba(16, 18, 20, 235));
    sp
}

/// Genera 48x48 de cultivos cosechados en suelo/almacén: 0 = Papas, 1 = Zanahorias.
pub fn generate_crop_item_48(crop_code: u8) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 11.5, 4.0, rgba(14, 18, 18, 90));
    if crop_code == 0 {
        sp.fill_ellipse(18.5, 34.0, 6.2, 4.4, rgba(164, 118, 62, 255));
        sp.fill_ellipse(29.5, 34.5, 6.0, 4.2, rgba(186, 136, 74, 255));
        sp.fill_ellipse(24.0, 29.0, 6.5, 4.6, rgba(212, 162, 90, 255));
        sp.fill_ellipse(22.0, 27.5, 3.0, 1.9, rgba(236, 196, 124, 255));
        sp.fill_ellipse(17.5, 32.8, 2.2, 1.3, rgba(212, 168, 102, 255));
        for &(ox, oy) in &[(18, 34), (25, 30), (30, 34), (21, 29)] {
            sp.set(ox, oy, rgba(102, 68, 34, 255));
        }
    } else {
        sp.fill_capsule(14.0, 35.0, 29.0, 27.0, 2.9, rgba(224, 98, 26, 255));
        sp.fill_capsule(16.0, 37.0, 31.0, 31.0, 2.6, rgba(244, 128, 42, 255));
        sp.fill_capsule(17.0, 31.0, 28.0, 24.0, 2.4, rgba(250, 152, 62, 255));
        sp.set(22, 31, rgba(182, 74, 18, 255));
        sp.set(25, 33, rgba(182, 74, 18, 255));
        sp.fill_capsule(28.0, 26.0, 35.0, 20.0, 2.2, rgba(72, 138, 56, 255));
        sp.fill_capsule(29.0, 29.0, 37.0, 25.0, 1.8, rgba(102, 174, 74, 255));
    }
    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera 48x48 de sacos de semillas plantables en suelo/almacén: 0 = Semillas de Papa, 1 = Semillas de Zanahoria.
pub fn generate_seed_item_48(crop_code: u8) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 40.0, 10.5, 3.6, rgba(14, 18, 18, 90));

    let (sack_dark, sack_mid, sack_hi, tag_col, seed_col) = if crop_code == 0 {
        (
            rgba(124, 94, 58, 255),
            rgba(176, 140, 92, 255),
            rgba(212, 178, 124, 255),
            rgba(196, 148, 78, 255),
            rgba(228, 208, 142, 255),
        )
    } else {
        (
            rgba(132, 86, 52, 255),
            rgba(186, 126, 78, 255),
            rgba(220, 162, 108, 255),
            rgba(238, 118, 38, 255),
            rgba(250, 174, 82, 255),
        )
    };

    // Cuerpo del saco de arpillera atado en el cuello
    sp.fill_ellipse(24.0, 32.0, 8.5, 7.2, sack_dark);
    sp.fill_ellipse(23.5, 31.0, 7.6, 6.2, sack_mid);
    sp.fill_ellipse(21.5, 29.5, 3.8, 3.2, sack_hi);
    // Cuello fruncido y cordón
    sp.fill_rect(20, 21, 8, 4, sack_mid);
    sp.fill_rect(19, 20, 10, 2, sack_hi);
    sp.fill_rect(20, 24, 8, 2, rgba(96, 64, 34, 255));
    // Emblema del cultivo + brote verde
    sp.fill_rect(22, 29, 4, 4, tag_col);
    sp.set(23, 30, seed_col);
    sp.set(25, 31, seed_col);
    sp.fill_capsule(24.0, 21.0, 27.0, 16.0, 1.1, rgba(92, 158, 64, 255));
    sp.set(27, 15, rgba(136, 198, 86, 255));
    // Semillas sueltas junto al saco
    sp.fill_rect(14, 36, 2, 2, seed_col);
    sp.fill_rect(31, 37, 2, 2, seed_col);
    sp.set(17, 38, tag_col);

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera loseta 64x64 de tierra labrada con surcos para zonas de cultivo.
pub fn generate_tilled_soil_64() -> Sprite {
    let mut sp = Sprite::new(64, 64);
    for y in 2..62 {
        for x in 2..62 {
            let furrow = ((y - 2) / 10) % 2;
            let shade = ((y - 2) % 10) < 3;
            let n = hash2d_f32(x, y, 731);
            let col = if shade {
                rgba(58, 40, 28, 235)
            } else if furrow == 0 {
                if n > 0.7 { rgba(86, 60, 40, 240) } else { rgba(74, 52, 35, 240) }
            } else if n > 0.75 {
                rgba(94, 66, 44, 240)
            } else {
                rgba(78, 55, 38, 240)
            };
            sp.set(x, y, col);
        }
    }
    sp
}

/// Genera sprites 64x64 de cultivo en crecimiento (0=brotado, 1=creciendo, 2=maduro) para Papas (0) y Zanahorias (1).
pub fn generate_crop_stage_64(crop_code: u8, stage: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let rows = [14i32, 30, 46];
    let cols = [15i32, 32, 49];

    for &ry in &rows {
        for &cx in &cols {
            if crop_code == 0 {
                match stage {
                    0 => {
                        sp.fill_rect(cx - 1, ry - 2, 2, 3, rgba(84, 138, 58, 255));
                        sp.set(cx - 2, ry - 2, rgba(118, 174, 78, 255));
                        sp.set(cx + 1, ry - 3, rgba(118, 174, 78, 255));
                    }
                    1 => {
                        sp.fill_ellipse(cx as f32, ry as f32, 5.5, 4.0, rgba(52, 98, 44, 255));
                        sp.fill_ellipse((cx - 1) as f32, (ry - 2) as f32, 4.2, 3.0, rgba(90, 148, 66, 255));
                    }
                    _ => {
                        sp.fill_ellipse(cx as f32, (ry - 1) as f32, 6.8, 5.0, rgba(48, 92, 42, 255));
                        sp.fill_ellipse((cx - 1) as f32, (ry - 3) as f32, 5.0, 3.6, rgba(96, 158, 72, 255));
                        sp.fill_rect(cx - 2, ry - 5, 2, 2, rgba(242, 236, 198, 255));
                        sp.fill_ellipse((cx + 3) as f32, (ry + 3) as f32, 2.5, 1.8, rgba(206, 158, 86, 255));
                    }
                }
            } else {
                match stage {
                    0 => {
                        sp.fill_rect(cx, ry - 3, 1, 4, rgba(96, 158, 66, 255));
                        sp.set(cx - 1, ry - 2, rgba(122, 184, 82, 255));
                    }
                    1 => {
                        sp.fill_capsule(cx as f32, ry as f32, (cx - 4) as f32, (ry - 6) as f32, 1.3, rgba(64, 126, 52, 255));
                        sp.fill_capsule(cx as f32, ry as f32, (cx + 4) as f32, (ry - 6) as f32, 1.3, rgba(84, 152, 64, 255));
                        sp.fill_capsule(cx as f32, ry as f32, cx as f32, (ry - 7) as f32, 1.3, rgba(108, 176, 76, 255));
                    }
                    _ => {
                        sp.fill_ellipse(cx as f32, (ry + 1) as f32, 3.2, 2.4, rgba(238, 114, 34, 255));
                        sp.fill_rect(cx - 1, ry, 2, 1, rgba(252, 158, 72, 255));
                        sp.fill_capsule(cx as f32, (ry - 1) as f32, (cx - 5) as f32, (ry - 9) as f32, 1.5, rgba(64, 126, 52, 255));
                        sp.fill_capsule(cx as f32, (ry - 1) as f32, (cx + 5) as f32, (ry - 9) as f32, 1.5, rgba(84, 152, 64, 255));
                        sp.fill_capsule(cx as f32, (ry - 1) as f32, cx as f32, (ry - 10) as f32, 1.5, rgba(114, 184, 80, 255));
                    }
                }
            }
        }
    }
    sp
}

/// Genera sprite 48x48 de pila de tablones de madera aserrada en la mesa del carpintero.
pub fn generate_plank_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 12.5, 4.0, rgba(14, 18, 18, 90));

    let edge = rgba(122, 82, 46, 255);
    let mid = rgba(182, 134, 78, 255);
    let hi = rgba(216, 168, 106, 255);
    let end_grain = rgba(228, 192, 136, 255);

    // Tablón inferior
    sp.fill_rect(11, 32, 26, 5, edge);
    sp.fill_rect(12, 33, 24, 3, mid);
    sp.fill_rect(11, 32, 3, 5, end_grain);

    // Tablón medio
    sp.fill_rect(13, 27, 25, 5, edge);
    sp.fill_rect(14, 28, 23, 3, hi);
    sp.fill_rect(13, 27, 3, 5, end_grain);

    // Tablón superior inclinado levemente
    sp.fill_rect(12, 22, 24, 5, edge);
    sp.fill_rect(13, 23, 22, 2, hi);
    sp.fill_rect(12, 22, 3, 5, end_grain);
    for x in (17..34).step_by(5) {
        sp.set(x, 24, edge);
        sp.set(x + 1, 29, edge);
    }

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera sprite 48x48 de vasos de madera torneada (jarra y vaso menor).
pub fn generate_wooden_cup_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 10.0, 3.4, rgba(14, 18, 18, 85));

    let dark = rgba(108, 70, 38, 255);
    let mid = rgba(164, 114, 64, 255);
    let hi = rgba(206, 154, 96, 255);
    let rim = rgba(224, 184, 128, 255);

    // Jarra principal
    sp.fill_rect(15, 23, 11, 14, dark);
    sp.fill_rect(16, 24, 9, 12, mid);
    sp.fill_rect(17, 25, 3, 10, hi);
    sp.fill_rect(15, 22, 11, 2, rim);
    sp.fill_rect(14, 26, 2, 7, dark);
    sp.fill_rect(15, 34, 11, 2, dark);

    // Vaso secundario al costado
    sp.fill_rect(27, 27, 7, 10, dark);
    sp.fill_rect(28, 28, 5, 8, mid);
    sp.fill_rect(29, 29, 2, 6, hi);
    sp.fill_rect(27, 26, 7, 2, rim);

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera sprite 48x48 de cubo de madera con aros oscuros y asa superior.
pub fn generate_wooden_bucket_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.5, 10.5, 3.6, rgba(14, 18, 18, 90));

    let wood_dark = rgba(112, 74, 42, 255);
    let wood_mid = rgba(164, 116, 68, 255);
    let wood_hi = rgba(202, 152, 96, 255);
    let iron = rgba(84, 94, 104, 255);
    let water_rim = rgba(124, 184, 202, 255);

    // Asa metálica curva
    sp.fill_capsule(16.0, 24.0, 24.0, 15.0, 1.1, iron);
    sp.fill_capsule(24.0, 15.0, 32.0, 24.0, 1.1, iron);

    // Cuerpo cónico de duelas
    for y in 23..38 {
        let t = (y - 23) as f32 / 14.0;
        let hw = (8.5 - t * 2.2).round() as i32;
        for x in (24 - hw)..=(24 + hw) {
            let col = if x < 21 {
                wood_hi
            } else if x > 26 || (x % 4 == 0) {
                wood_dark
            } else {
                wood_mid
            };
            sp.set(x, y, col);
        }
    }
    sp.fill_ellipse(24.0, 23.0, 7.5, 2.2, rgba(72, 48, 28, 255));
    sp.fill_ellipse(24.0, 23.2, 5.8, 1.4, water_rim);
    // Aros de refuerzo
    sp.fill_rect(16, 26, 17, 2, iron);
    sp.fill_rect(18, 34, 13, 2, iron);

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera sprite 48x48 de puerta ensamblada de tablones lista para instalar.
pub fn generate_wooden_door_item_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 40.0, 10.5, 3.4, rgba(14, 18, 18, 85));

    let frame = rgba(96, 62, 34, 255);
    let plank_mid = rgba(158, 112, 64, 255);
    let plank_hi = rgba(192, 142, 86, 255);
    let iron = rgba(88, 98, 108, 255);
    let brass = rgba(224, 184, 88, 255);

    sp.fill_rect(15, 13, 18, 26, frame);
    sp.fill_rect(17, 15, 14, 22, plank_mid);
    sp.fill_rect(18, 16, 4, 20, plank_hi);
    sp.fill_rect(22, 15, 1, 22, frame);
    sp.fill_rect(26, 15, 1, 22, frame);
    // Travesaños y herrajes
    sp.fill_rect(16, 19, 16, 3, frame);
    sp.fill_rect(16, 30, 16, 3, frame);
    sp.fill_rect(17, 20, 6, 1, iron);
    sp.fill_rect(17, 31, 6, 1, iron);
    sp.fill_rect(29, 24, 2, 3, brass);

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera sprite 48x48 de barril artesanal de madera con flejes metálicos.
pub fn generate_wooden_barrel_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 40.0, 11.0, 3.6, rgba(14, 18, 18, 95));

    let wood_dark = rgba(102, 66, 38, 255);
    let wood_mid = rgba(154, 106, 62, 255);
    let wood_hi = rgba(194, 142, 88, 255);
    let iron = rgba(78, 86, 94, 255);
    let iron_hi = rgba(132, 144, 154, 255);

    sp.fill_ellipse(24.0, 27.0, 9.5, 11.5, wood_mid);
    sp.fill_ellipse(21.0, 27.0, 4.0, 9.5, wood_hi);
    sp.fill_ellipse(24.0, 17.5, 7.2, 2.5, rgba(186, 140, 88, 255));
    sp.fill_ellipse(24.0, 17.5, 5.5, 1.5, wood_dark);

    for &rx in &[20i32, 24, 28] {
        sp.fill_rect(rx, 19, 1, 17, wood_dark);
    }
    // Flejes horizontales
    sp.fill_rect(15, 22, 18, 2, iron);
    sp.fill_rect(17, 22, 6, 1, iron_hi);
    sp.fill_rect(15, 32, 18, 2, iron);
    sp.fill_rect(17, 32, 6, 1, iron_hi);

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera sprite 48x48 de trozos de Carbón mineral extraídos de vetas oscuras.
pub fn generate_coal_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.5, 12.0, 4.0, rgba(14, 18, 18, 95));

    let coal_deep = rgba(22, 24, 30, 255);
    let coal_mid = rgba(44, 48, 56, 255);
    let coal_hi = rgba(96, 108, 126, 255);
    let ember = rgba(194, 112, 58, 255);

    sp.fill_ellipse(19.0, 33.0, 7.2, 5.4, coal_deep);
    sp.fill_ellipse(29.0, 34.0, 6.5, 4.8, coal_deep);
    sp.fill_ellipse(24.0, 27.0, 6.8, 5.2, coal_mid);
    sp.fill_ellipse(18.0, 31.5, 3.6, 2.5, coal_mid);
    sp.fill_ellipse(23.0, 25.0, 3.2, 2.2, coal_hi);
    sp.fill_rect(28, 31, 2, 2, coal_hi);
    sp.set(20, 33, ember);
    sp.set(27, 28, coal_hi);

    sp.apply_outline(rgba(12, 14, 16, 235));
    sp
}

/// Genera sprite 48x48 de pila de Ladrillos de piedra tallada por el masón.
pub fn generate_stone_brick_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.5, 13.0, 4.0, rgba(14, 18, 18, 95));

    let stone_dark = rgba(76, 84, 92, 255);
    let stone_mid = rgba(124, 134, 142, 255);
    let stone_hi = rgba(168, 178, 186, 255);

    // Fila inferior (2 ladrillos)
    sp.fill_rect(11, 31, 13, 6, stone_dark);
    sp.fill_rect(12, 32, 11, 3, stone_mid);
    sp.fill_rect(12, 32, 11, 1, stone_hi);
    sp.fill_rect(25, 31, 12, 6, stone_dark);
    sp.fill_rect(26, 32, 10, 3, stone_mid);
    sp.fill_rect(26, 32, 10, 1, stone_hi);

    // Fila media (1 ladrillo centrado + medio)
    sp.fill_rect(15, 25, 18, 6, stone_dark);
    sp.fill_rect(16, 26, 16, 3, stone_mid);
    sp.fill_rect(16, 26, 16, 1, stone_hi);

    // Ladrillo superior
    sp.fill_rect(18, 19, 13, 6, stone_dark);
    sp.fill_rect(19, 20, 11, 3, stone_hi);

    sp.apply_outline(rgba(18, 20, 22, 230));
    sp
}

/// Genera sprite 48x48 de módulo de Horno de piedra portátil listo para instalar.
pub fn generate_furnace_item_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 40.0, 11.5, 3.8, rgba(14, 18, 18, 95));

    let stone_dark = rgba(72, 76, 82, 255);
    let stone_mid = rgba(116, 122, 128, 255);
    let stone_hi = rgba(154, 162, 168, 255);
    let flame = rgba(236, 118, 44, 255);
    let ember = rgba(252, 204, 92, 255);

    sp.fill_rect(19, 13, 10, 8, stone_dark);
    sp.fill_rect(20, 14, 8, 6, stone_mid);
    sp.fill_rect(13, 20, 22, 18, stone_dark);
    sp.fill_rect(15, 22, 18, 14, stone_mid);
    sp.fill_rect(15, 21, 18, 2, stone_hi);
    // Boca arqueada con ascua encendida
    sp.fill_rect(19, 27, 10, 9, rgba(32, 26, 24, 255));
    sp.fill_ellipse(24.0, 32.0, 3.5, 3.2, flame);
    sp.fill_ellipse(24.0, 33.0, 2.0, 1.8, ember);

    sp.apply_outline(rgba(18, 20, 22, 230));
    sp
}

/// Genera sprite 48x48 de Estatua de piedra tallada portátil lista para emplazar.
pub fn generate_statue_item_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 40.0, 10.5, 3.6, rgba(14, 18, 18, 95));

    let stone_dark = rgba(86, 94, 100, 255);
    let stone_mid = rgba(138, 148, 156, 255);
    let stone_hi = rgba(188, 198, 204, 255);
    let gold = rgba(226, 184, 84, 255);

    sp.fill_rect(15, 33, 18, 5, stone_dark);
    sp.fill_rect(16, 33, 16, 2, stone_mid);
    sp.fill_rect(18, 22, 12, 11, stone_mid);
    sp.fill_rect(19, 23, 5, 9, stone_hi);
    sp.fill_ellipse(24.0, 17.5, 4.5, 4.5, stone_hi);
    sp.fill_rect(21, 13, 6, 2, gold);

    sp.apply_outline(rgba(18, 20, 22, 230));
    sp
}

/// Genera sprite 48x48 de Brote de árbol joven con cepellón de tierra para plantar.
pub fn generate_tree_sapling_48() -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.5, 10.0, 3.4, rgba(14, 18, 18, 85));

    // Cepellón húmedo de raíces
    sp.fill_ellipse(24.0, 35.0, 7.5, 4.2, rgba(84, 56, 36, 255));
    sp.fill_ellipse(23.0, 33.5, 5.5, 2.5, rgba(114, 78, 50, 255));
    // Tallo leñoso tierno
    sp.fill_capsule(24.0, 34.0, 24.0, 19.0, 1.4, rgba(108, 74, 44, 255));
    sp.fill_capsule(24.0, 25.0, 18.0, 20.0, 1.0, rgba(96, 68, 40, 255));
    sp.fill_capsule(24.0, 23.0, 30.0, 18.0, 1.0, rgba(96, 68, 40, 255));
    // Hojas frescas del brote
    sp.fill_ellipse(17.0, 19.0, 4.5, 3.2, rgba(72, 132, 58, 255));
    sp.fill_ellipse(16.5, 18.0, 2.5, 1.8, rgba(124, 184, 84, 255));
    sp.fill_ellipse(30.5, 17.5, 4.5, 3.2, rgba(64, 122, 54, 255));
    sp.fill_ellipse(30.0, 16.5, 2.5, 1.8, rgba(118, 178, 80, 255));
    sp.fill_ellipse(24.0, 15.0, 4.2, 3.4, rgba(92, 154, 68, 255));
    sp.fill_ellipse(23.5, 14.0, 2.2, 1.8, rgba(144, 204, 96, 255));

    sp.apply_outline(rgba(18, 22, 20, 225));
    sp
}
