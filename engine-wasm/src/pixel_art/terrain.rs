// pixel_art/terrain.rs — Generadores procedurales de terreno, flora y refugio en Pixel Art.
// Incluye losetas 64x64 sin costuras (tierra en 4 variantes, piedra, mar),
// 4 especies de árboles (64x64), refugio animado (64x64) y 3 arbustos (48x48).

use crate::noise::{fbm_2d, hash2d, hash2d_f32, tiled_fbm_2d, Rng};

use super::{rgba, Sprite};

/// Genera 5 texturas 64x64 diferenciadas de Tierra (sin costuras) en vista centinela:
/// 0 = Césped Completo, 1 = Tierra con Musgo, 2 = Lodo Húmedo, 3 = Tierra Seca / Arcilla, 4 = Arena Costera.
pub fn generate_earth_tile_64(seed: u64, variant: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let vseed = seed.wrapping_add(variant as u64 * 9173);
    let v = variant % 5;

    for y in 0..64 {
        for x in 0..64 {
            let n1 = tiled_fbm_2d(x, y, 64, 4, vseed, 3);
            let n2 = tiled_fbm_2d(x, y, 64, 8, vseed + 51, 2);
            let grit = hash2d_f32(x, y, vseed + 99);

            let mut c = match v {
                0 => {
                    if n1 > 0.63 || n2 > 0.72 {
                        rgba(116, 154, 74, 255)
                    } else if n1 > 0.44 {
                        rgba(86, 124, 58, 255)
                    } else if n2 > 0.34 {
                        rgba(66, 102, 48, 255)
                    } else {
                        rgba(52, 84, 42, 255)
                    }
                }
                1 => {
                    // Musgo forestal orgánico sin cortes horizontales oscuros entre losetas vecinas
                    let blend = n1 * 0.54 + n2 * 0.46 + (grit - 0.5) * 0.14;
                    if blend > 0.68 {
                        rgba(108, 142, 70, 255)
                    } else if blend > 0.50 {
                        rgba(84, 118, 58, 255)
                    } else if blend > 0.34 {
                        rgba(66, 98, 48, 255)
                    } else if n1 < 0.32 && n2 < 0.48 {
                        rgba(96, 76, 52, 255)
                    } else {
                        rgba(56, 84, 43, 255)
                    }
                }
                2 => {
                    let puddle = n1 < 0.34 && n2 < 0.48;
                    if puddle {
                        rgba(46, 62, 60, 255)
                    } else if n1 > 0.64 {
                        rgba(86, 68, 52, 255)
                    } else if n2 > 0.46 {
                        rgba(68, 52, 40, 255)
                    } else {
                        rgba(52, 40, 31, 255)
                    }
                }
                3 => {
                    let crack = ((n1 * 8.0).fract() - 0.5).abs() < 0.035;
                    if crack {
                        rgba(82, 58, 40, 255)
                    } else if n1 > 0.60 {
                        rgba(146, 112, 78, 255)
                    } else if n2 > 0.42 {
                        rgba(124, 92, 64, 255)
                    } else {
                        rgba(102, 74, 50, 255)
                    }
                }
                _ => {
                    let ripple = ((n1 * 6.0 + n2 * 2.0).fract() - 0.5).abs() < 0.08;
                    if ripple && n1 > 0.48 {
                        rgba(224, 202, 152, 255)
                    } else if n1 > 0.58 {
                        rgba(216, 192, 140, 255)
                    } else if n2 > 0.42 {
                        rgba(198, 172, 120, 255)
                    } else {
                        rgba(178, 150, 102, 255)
                    }
                }
            };

            match v {
                0 => {
                    if grit > 0.986 {
                        c = rgba(232, 214, 128, 255);
                    } else if grit < 0.04 {
                        c = rgba(44, 72, 36, 255);
                    }
                }
                1 => {
                    if grit > 0.968 {
                        c = rgba(126, 144, 82, 255);
                    } else if grit < 0.035 {
                        c = rgba(68, 54, 38, 255);
                    }
                }
                2 => {
                    if grit > 0.955 {
                        c = rgba(114, 118, 104, 255);
                    }
                }
                3 => {
                    if grit > 0.935 {
                        c = rgba(164, 140, 114, 255);
                    }
                }
                _ => {
                    if grit > 0.978 {
                        c = rgba(242, 232, 206, 255); // Conchilla clara costera
                    } else if grit < 0.035 {
                        c = rgba(146, 124, 88, 255); // Guijarro cálido
                    }
                }
            }
            sp.set(x, y, c);
        }
    }

    let mut rng = Rng::new(vseed ^ 0xA55A);
    let blade_count = match v {
        0 => 32,
        1 => 18,
        2 => 8,
        3 => 10,
        _ => 7,
    };
    for _ in 0..blade_count {
        let bx = rng.range_i32(4, 60);
        let by = rng.range_i32(5, 59);
        match v {
            0 => {
                sp.set(bx, by, rgba(50, 82, 38, 255));
                sp.set(bx, by - 1, rgba(134, 174, 84, 255));
                if rng.next_f32() > 0.45 {
                    sp.set(bx + 1, by - 2, rgba(154, 192, 98, 255));
                }
            }
            1 => {
                sp.set(bx, by, rgba(52, 74, 42, 255));
                sp.set(bx, by - 1, rgba(120, 152, 78, 255));
            }
            2 => {
                sp.set(bx, by, rgba(64, 92, 62, 255));
                sp.set(bx, by - 1, rgba(84, 116, 72, 255));
            }
            3 => {
                sp.set(bx, by, rgba(112, 86, 54, 255));
                sp.set(bx, by - 1, rgba(152, 134, 86, 255));
            }
            _ => {
                sp.set(bx, by, rgba(146, 126, 86, 255));
                sp.set(bx + 1, by, rgba(238, 224, 188, 255));
            }
        }
    }
    sp
}

/// Genera textura 64x64 de Piedra / Roca Estratificada en vista centinela.
pub fn generate_stone_tile_64(seed: u64, variant: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let vseed = seed.wrapping_add(variant as u64 * 4099 + 777);

    for y in 0..64 {
        for x in 0..64 {
            let strata = fbm_2d(x as f32 * 0.08, (y as f32 + x as f32 * 0.25) * 0.14, vseed, 3);
            let grain = hash2d_f32(x, y, vseed + 313);
            let crack = ((strata * 9.0).fract() - 0.5).abs();

            let mut c = if crack < 0.045 {
                rgba(46, 51, 56, 255)
            } else if strata > 0.65 {
                rgba(136, 145, 148, 255)
            } else if strata > 0.45 {
                rgba(104, 113, 118, 255)
            } else {
                rgba(76, 84, 89, 255)
            };

            if grain > 0.94 && crack >= 0.05 {
                c = if variant.is_multiple_of(2) {
                    rgba(176, 178, 152, 255)
                } else {
                    rgba(96, 124, 92, 255)
                };
            }
            sp.set(x, y, c);
        }
    }

    for x in 0..64 {
        if !hash2d(x, 0, vseed).is_multiple_of(3) {
            sp.set(x, 0, rgba(156, 165, 168, 120));
        }
    }
    sp
}

/// Genera textura 64x64 de Mar / Agua serena y sin costuras (sin cuadros desplazándose).
pub fn generate_sea_tile_64(seed: u64, variant: usize) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let wseed = seed.wrapping_add(1901 + (variant as u64) * 317);

    for y in 0..64 {
        for x in 0..64 {
            let depth = tiled_fbm_2d(x, y, 64, 4, wseed, 3);
            let caustics = tiled_fbm_2d(x, y, 64, 8, wseed + 77, 2);

            let c = if variant % 2 == 1 {
                if depth > 0.68 && caustics > 0.56 {
                    rgba(52, 114, 120, 255)
                } else if depth > 0.44 {
                    rgba(38, 94, 104, 255)
                } else {
                    rgba(29, 78, 88, 255)
                }
            } else if depth > 0.70 && caustics > 0.58 {
                rgba(34, 82, 94, 255)
            } else if depth > 0.42 {
                rgba(26, 68, 80, 255)
            } else {
                rgba(20, 56, 68, 255)
            };
            sp.set(x, y, c);
        }
    }
    sp
}

/// Genera textura 64x64 de Río de Agua Dulce turquesa-cristalina con sutiles ondas de corriente.
pub fn generate_river_tile_64(seed: u64, variant: usize) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let rseed = seed.wrapping_add(4703 + (variant as u64) * 419);
    let vx_off = (variant * 13) as i32;
    let vy_off = (variant * 7) as i32;

    for y in 0..64i32 {
        for x in 0..64i32 {
            let flow = tiled_fbm_2d((x + vx_off) % 64, y, 64, 5, rseed, 3);
            let shimmer = tiled_fbm_2d(x, (y + vy_off) % 64, 64, 10, rseed + 83, 2);
            let ripple =
                ((x as f32 * 0.28 + flow * 4.5 + variant as f32).sin() * 0.5 + 0.5) * shimmer;

            let c = if ripple > 0.62 && flow > 0.52 {
                rgba(116, 206, 224, 255)
            } else if flow > 0.64 {
                rgba(76, 174, 198, 255)
            } else if flow > 0.40 {
                rgba(52, 146, 174, 255)
            } else {
                rgba(38, 122, 152, 255)
            };
            sp.set(x, y, c);
        }
    }
    sp
}

/// Genera 4 tipos distintos de Árboles procedurales en 64x64 (Roble, Pino, Sauce, Palma).
pub fn generate_tree_64(seed: u64, species: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let tseed = seed.wrapping_add(species as u64 * 6007);
    let mut rng = Rng::new(tseed);

    sp.fill_ellipse(32.0, 55.0, 17.0, 6.0, rgba(16, 20, 18, 95));

    match species % 4 {
        0 => {
            let bark = rgba(86, 60, 42, 255);
            let bark_hi = rgba(122, 88, 62, 255);
            sp.fill_capsule(32.0, 56.0, 32.0, 32.0, 4.2, bark);
            sp.fill_capsule(31.0, 55.0, 31.0, 33.0, 1.5, bark_hi);
            sp.fill_capsule(30.0, 54.0, 23.0, 58.0, 1.8, bark);
            sp.fill_capsule(34.0, 54.0, 41.0, 58.0, 1.8, bark);

            let clusters = [
                (22.0, 28.0, 13.0, 10.0),
                (42.0, 29.0, 12.0, 10.0),
                (32.0, 20.0, 16.0, 13.0),
            ];
            for &(cx, cy, rx, ry) in &clusters {
                sp.fill_ellipse(cx, cy + 2.0, rx, ry, rgba(38, 66, 44, 255));
                sp.fill_ellipse(cx, cy, rx - 1.0, ry - 1.0, rgba(64, 106, 64, 255));
                sp.fill_ellipse(cx - 2.0, cy - 3.0, rx * 0.65, ry * 0.55, rgba(108, 152, 86, 255));
            }
            for _ in 0..7 {
                let vx = rng.range_i32(15, 50);
                let len = rng.range_i32(4, 10);
                for dy in 0..len {
                    sp.set(vx, 34 + dy, rgba(96, 138, 78, 255));
                }
            }
        }
        1 => {
            sp.fill_capsule(32.0, 57.0, 32.0, 24.0, 3.0, rgba(78, 52, 38, 255));
            for tier in 0..4 {
                let y = 40.0 - tier as f32 * 9.0;
                let w = 18.0 - tier as f32 * 3.5;
                sp.fill_ellipse(32.0, y + 2.0, w, 6.0, rgba(28, 56, 46, 255));
                sp.fill_ellipse(32.0, y, w - 1.5, 5.0, rgba(46, 88, 68, 255));
                sp.fill_ellipse(30.0, y - 1.5, w * 0.55, 2.8, rgba(78, 128, 92, 255));
            }
            sp.fill_ellipse(32.0, 9.0, 4.0, 5.0, rgba(92, 144, 102, 255));
        }
        2 => {
            sp.fill_capsule(31.0, 56.0, 34.0, 28.0, 3.8, rgba(132, 124, 112, 255));
            sp.fill_capsule(30.0, 55.0, 32.0, 30.0, 1.6, rgba(168, 160, 146, 255));
            sp.fill_ellipse(33.0, 21.0, 18.0, 11.0, rgba(56, 86, 72, 255));
            sp.fill_ellipse(31.0, 18.0, 14.0, 8.0, rgba(90, 132, 104, 255));
            for x in (16..50).step_by(3) {
                let drop = rng.range_i32(12, 24);
                for dy in 0..drop {
                    let c = if dy == drop - 1 {
                        rgba(226, 198, 108, 255)
                    } else if dy % 2 == 0 {
                        rgba(82, 122, 94, 255)
                    } else {
                        rgba(64, 98, 76, 255)
                    };
                    sp.set(x, 25 + dy, c);
                }
            }
        }
        _ => {
            for i in 0..24 {
                let t = i as f32 / 24.0;
                let tx = 30.0 + (t * 2.2).sin() * 6.0;
                let ty = 56.0 - t * 34.0;
                let col = if i % 3 == 0 {
                    rgba(104, 78, 54, 255)
                } else {
                    rgba(134, 102, 72, 255)
                };
                sp.fill_ellipse(tx, ty, 2.8 - t * 0.8, 2.0, col);
            }
            let top_x = 34.8;
            let top_y = 21.0;
            let angles = [-2.6f32, -1.9, -0.9, -0.2, 0.5, 1.3];
            for &ang in &angles {
                let ex = top_x + ang.cos() * 19.0;
                let ey = top_y + ang.sin() * 11.0 + 3.0;
                sp.fill_capsule(top_x, top_y, ex, ey, 2.6, rgba(58, 108, 62, 255));
                sp.fill_capsule(top_x, top_y - 1.0, ex * 0.92 + top_x * 0.08, ey - 1.5, 1.3, rgba(114, 166, 86, 255));
            }
        }
    }

    sp.apply_outline(rgba(18, 22, 20, 220));
    sp
}

/// Genera sprites 64x64 de árbol plantado según etapa de crecimiento:
/// `stage = 0` (Pequeño/brote), `stage = 1` (Mediano/joven), `stage >= 2` (Grande/maduro).
pub fn generate_tree_stage_64(seed: u64, species: u8, stage: u8) -> Sprite {
    if stage >= 2 {
        return generate_tree_64(seed, species);
    }
    let mut sp = Sprite::new(64, 64);
    let leaf_dark = match species % 4 {
        1 => rgba(32, 68, 54, 255),
        2 => rgba(58, 92, 74, 255),
        3 => rgba(54, 102, 58, 255),
        _ => rgba(46, 86, 52, 255),
    };
    let leaf_mid = match species % 4 {
        1 => rgba(52, 102, 76, 255),
        2 => rgba(84, 128, 100, 255),
        3 => rgba(88, 146, 74, 255),
        _ => rgba(76, 126, 68, 255),
    };
    let leaf_hi = match species % 4 {
        1 => rgba(88, 144, 102, 255),
        2 => rgba(124, 170, 126, 255),
        3 => rgba(132, 188, 94, 255),
        _ => rgba(118, 176, 92, 255),
    };

    if stage == 0 {
        // Etapa 0: Brote pequeño recién plantado en montículo de tierra removida
        sp.fill_ellipse(32.0, 54.0, 9.5, 3.6, rgba(66, 46, 30, 255));
        sp.fill_ellipse(31.5, 53.2, 6.5, 2.2, rgba(94, 66, 44, 255));
        sp.fill_capsule(32.0, 53.0, 32.0, 39.0, 1.4, rgba(102, 72, 46, 255));
        sp.fill_ellipse(27.0, 41.0, 4.5, 2.8, leaf_mid);
        sp.fill_ellipse(37.0, 40.0, 4.5, 2.8, leaf_dark);
        sp.fill_ellipse(32.0, 35.5, 5.2, 3.8, leaf_mid);
        sp.fill_ellipse(31.0, 34.0, 2.8, 2.0, leaf_hi);
    } else {
        // Etapa 1: Árbol mediano en pleno desarrollo por especie
        sp.fill_ellipse(32.0, 55.0, 13.0, 4.5, rgba(16, 20, 18, 85));
        let trunk_col = if species % 4 == 2 {
            rgba(136, 128, 114, 255)
        } else {
            rgba(92, 64, 42, 255)
        };
        sp.fill_capsule(32.0, 55.0, 32.0, 34.0, 2.4, trunk_col);
        match species % 4 {
            1 => {
                for tier in 0..3 {
                    let y = 44.0 - tier as f32 * 7.5;
                    let w = 12.5 - tier as f32 * 2.8;
                    sp.fill_ellipse(32.0, y + 1.5, w, 4.2, leaf_dark);
                    sp.fill_ellipse(32.0, y, w - 1.2, 3.6, leaf_mid);
                    sp.fill_ellipse(30.5, y - 1.0, w * 0.5, 2.0, leaf_hi);
                }
            }
            3 => {
                for &(dx, dy) in &[(-11.0, 4.0), (11.0, 4.0), (-8.0, -5.0), (8.0, -5.0)] {
                    sp.fill_capsule(32.0, 33.0, 32.0 + dx, 33.0 + dy, 2.0, leaf_mid);
                    sp.fill_capsule(32.0, 32.0, 32.0 + dx * 0.75, 32.0 + dy * 0.75, 1.1, leaf_hi);
                }
            }
            _ => {
                sp.fill_ellipse(25.5, 34.0, 8.5, 6.5, leaf_dark);
                sp.fill_ellipse(38.5, 34.5, 8.0, 6.0, leaf_dark);
                sp.fill_ellipse(32.0, 28.5, 11.0, 8.5, leaf_mid);
                sp.fill_ellipse(30.0, 26.0, 6.5, 4.5, leaf_hi);
            }
        }
    }

    sp.apply_outline(rgba(18, 22, 20, 215));
    sp
}

/// Genera 64x64 Refugio / Hoguera central de la colonia (2 frames con fuego animado).
pub fn generate_refuge_64(frame: usize) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    sp.fill_ellipse(32.0, 53.0, 24.0, 8.0, rgba(14, 18, 18, 110));

    sp.fill_ellipse(32.0, 44.0, 22.0, 12.0, rgba(84, 90, 94, 255));
    sp.fill_ellipse(32.0, 42.0, 20.0, 10.0, rgba(112, 120, 122, 255));

    sp.fill_capsule(14.0, 44.0, 24.0, 18.0, 2.5, rgba(106, 72, 46, 255));
    sp.fill_capsule(50.0, 44.0, 40.0, 18.0, 2.5, rgba(106, 72, 46, 255));
    sp.fill_ellipse(32.0, 22.0, 19.0, 9.0, rgba(146, 78, 54, 255));
    sp.fill_ellipse(32.0, 19.0, 16.0, 6.0, rgba(184, 104, 68, 255));

    sp.fill_ellipse(32.0, 47.0, 7.0, 4.0, rgba(44, 34, 30, 255));
    let fshift = if frame.is_multiple_of(2) { -1.0 } else { 1.0 };
    sp.fill_ellipse(32.0 + fshift * 0.5, 45.0, 4.5, 5.0, rgba(224, 106, 42, 255));
    sp.fill_ellipse(32.0 - fshift * 0.4, 44.0, 2.8, 3.6, rgba(248, 202, 92, 255));
    sp.set(32, 38 - (frame % 2) as i32, rgba(255, 236, 154, 255));

    sp.apply_outline(rgba(18, 18, 20, 240));
    sp
}

/// Genera 3 tipos distintos de Arbustos en 48x48 (Bayas, Helecho, Junco Costero).
pub fn generate_shrub_48(seed: u64, species: u8) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    let sseed = seed.wrapping_add(species as u64 * 3313);
    let mut rng = Rng::new(sseed);

    sp.fill_ellipse(24.0, 40.0, 13.0, 4.5, rgba(16, 20, 18, 85));

    match species % 3 {
        0 => {
            sp.fill_ellipse(18.0, 32.0, 9.0, 7.0, rgba(42, 76, 46, 255));
            sp.fill_ellipse(30.0, 32.0, 9.0, 7.0, rgba(42, 76, 46, 255));
            sp.fill_ellipse(24.0, 27.0, 11.0, 8.5, rgba(68, 114, 64, 255));
            sp.fill_ellipse(22.0, 24.0, 7.5, 5.5, rgba(102, 150, 82, 255));
            for _ in 0..9 {
                let bx = rng.range_i32(15, 34);
                let by = rng.range_i32(21, 34);
                sp.fill_rect(bx, by, 2, 2, rgba(218, 58, 64, 255));
                sp.set(bx, by, rgba(252, 132, 116, 255));
            }
        }
        1 => {
            let fronds = [(-13.0, -7.0), (-8.0, -14.0), (0.0, -16.0), (8.0, -14.0), (13.0, -7.0)];
            for &(dx, dy) in &fronds {
                sp.fill_capsule(24.0, 38.0, 24.0 + dx, 36.0 + dy, 2.4, rgba(44, 92, 68, 255));
                sp.fill_capsule(24.0, 37.0, 24.0 + dx * 0.85, 35.0 + dy * 0.85, 1.2, rgba(96, 152, 102, 255));
            }
        }
        _ => {
            for x in [17.0f32, 21.0, 25.0, 29.0, 32.0] {
                let h = rng.range_i32(14, 22) as f32;
                let lean = (rng.next_f32() - 0.5) * 5.0;
                sp.fill_capsule(x, 40.0, x + lean, 40.0 - h, 1.1, rgba(106, 136, 72, 255));
                sp.fill_capsule(x + lean, 40.0 - h + 2.0, x + lean, 40.0 - h - 2.0, 1.6, rgba(114, 72, 46, 255));
            }
        }
    }

    sp.apply_outline(rgba(18, 22, 20, 220));
    sp
}
