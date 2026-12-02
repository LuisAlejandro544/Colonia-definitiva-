// pixel_art.rs — Generador procedural de sprites y texturas Pixel Art en Rust.
// Produce texturas 64x64 para elementos grandes (tierra, piedra, mar, 4 especies de árboles, refugio)
// y sprites 48x48 para objetos, arbustos y colonos procedurales con manos y animaciones en vista centinela.

use crate::noise::{fbm_2d, hash2d, hash2d_f32, tiled_fbm_2d, Rng};

pub type Rgba = [u8; 4];

pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    [r, g, b, a]
}

#[derive(Clone)]
pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
}

impl Sprite {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![0; w * h * 4],
        }
    }

    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Rgba) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let idx = ((y as usize) * self.w + (x as usize)) * 4;
        if c[3] == 255 {
            self.pixels[idx] = c[0];
            self.pixels[idx + 1] = c[1];
            self.pixels[idx + 2] = c[2];
            self.pixels[idx + 3] = 255;
        } else if c[3] > 0 {
            let sa = c[3] as f32 / 255.0;
            let da = 1.0 - sa;
            self.pixels[idx] = (c[0] as f32 * sa + self.pixels[idx] as f32 * da) as u8;
            self.pixels[idx + 1] = (c[1] as f32 * sa + self.pixels[idx + 1] as f32 * da) as u8;
            self.pixels[idx + 2] = (c[2] as f32 * sa + self.pixels[idx + 2] as f32 * da) as u8;
            self.pixels[idx + 3] = self.pixels[idx + 3].max(c[3]);
        }
    }

    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Rgba {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return [0, 0, 0, 0];
        }
        let idx = ((y as usize) * self.w + (x as usize)) * 4;
        [
            self.pixels[idx],
            self.pixels[idx + 1],
            self.pixels[idx + 2],
            self.pixels[idx + 3],
        ]
    }

    pub fn fill_rect(&mut self, x0: i32, y0: i32, w: i32, h: i32, c: Rgba) {
        for y in y0..(y0 + h) {
            for x in x0..(x0 + w) {
                self.set(x, y, c);
            }
        }
    }

    pub fn fill_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba) {
        let min_x = (cx - rx - 1.0).floor() as i32;
        let max_x = (cx + rx + 1.0).ceil() as i32;
        let min_y = (cy - ry - 1.0).floor() as i32;
        let max_y = (cy + ry + 1.0).ceil() as i32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = (x as f32 + 0.5 - cx) / rx.max(0.5);
                let dy = (y as f32 + 0.5 - cy) / ry.max(0.5);
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }

    /// Traza un segmento grueso redondeado (útil para brazos, piernas, troncos y ramas)
    pub fn fill_capsule(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, c: Rgba) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = ((dx * dx + dy * dy).sqrt() * 2.0).ceil().max(1.0) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.fill_ellipse(x0 + dx * t, y0 + dy * t, radius, radius, c);
        }
    }

    /// Añade un contorno pixel art oscuro de 1px alrededor de píxeles opacos
    pub fn apply_outline(&mut self, outline: Rgba) {
        let copy = self.pixels.clone();
        let sw = self.w;
        let w = sw as i32;
        let h = self.h as i32;
        let is_opaque = |x: i32, y: i32| -> bool {
            if x < 0 || y < 0 || x >= w || y >= h {
                return false;
            }
            copy[((y as usize) * sw + (x as usize)) * 4 + 3] > 200
        };
        for y in 0..h {
            for x in 0..w {
                if !is_opaque(x, y)
                    && (is_opaque(x - 1, y)
                        || is_opaque(x + 1, y)
                        || is_opaque(x, y - 1)
                        || is_opaque(x, y + 1))
                {
                    self.set(x, y, outline);
                }
            }
        }
    }
}

/// Dibuja un mano articulada pixel art en 48x48 (palma + nudillos + pulgar sutil)
fn draw_hand(sp: &mut Sprite, hx: i32, hy: i32, palm: Rgba, hi: Rgba, shade: Rgba, flip: bool) {
    sp.fill_rect(hx - 1, hy - 1, 3, 3, palm);
    sp.set(hx, hy - 1, hi);
    sp.set(hx + if flip { -1 } else { 1 }, hy, hi);
    sp.set(hx, hy + 1, shade);
    // Pulgar sutil hacia adentro
    sp.set(hx + if flip { 1 } else { -1 }, hy - 1, palm);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolKind {
    None = 0,
    Shovel = 1,  // Pala
    Pickaxe = 2, // Pico
    Sword = 3,   // Espada
    Axe = 4,     // Hacha
    Hoe = 5,     // Azada
}

impl ToolKind {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => ToolKind::Shovel,
            2 => ToolKind::Pickaxe,
            3 => ToolKind::Sword,
            4 => ToolKind::Axe,
            5 => ToolKind::Hoe,
            _ => ToolKind::None,
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            ToolKind::None => "Manos libres",
            ToolKind::Shovel => "Pala",
            ToolKind::Pickaxe => "Pico",
            ToolKind::Sword => "Espada",
            ToolKind::Axe => "Hacha",
            ToolKind::Hoe => "Azada",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ColonistAnim {
    Idle = 0,
    Walk = 1,
    Work = 2,
    Carry = 3,
    Swim = 4,
}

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

/// Dibuja en la mano derecha del colono la herramienta equipada (Pala, Pico, Espada, Hacha o Azada)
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

    // Extremo superior/frontal de la herramienta respecto a la mano (hx, hy)
    let tx = hx + side * (5.5 + swing * 0.6);
    let ty = hy - 7.0 + swing * 1.4;
    let bx = hx - side * 2.0;
    let by = hy + 3.0;

    match tool {
        ToolKind::Shovel => {
            // Pala: mango largo + hoja ancha plana
            sp.fill_capsule(bx, by, tx, ty, 0.85, wood);
            let ix = tx.round() as i32;
            let iy = ty.round() as i32;
            sp.fill_rect(ix - 2, iy - 3, 4, 4, steel);
            sp.fill_rect(ix - 1, iy - 4, 2, 1, steel_hi);
            sp.set(ix, iy, steel_dark);
        }
        ToolKind::Pickaxe => {
            // Pico: mango + arco metálico doble punta
            sp.fill_capsule(bx, by, tx, ty, 0.85, wood);
            sp.fill_capsule(tx - 4.0, ty + 1.5, tx + 4.0, ty + 1.5, 0.9, steel);
            sp.set((tx - 4.0).round() as i32, (ty + 2.5).round() as i32, steel_hi);
            sp.set((tx + 4.0).round() as i32, (ty + 2.5).round() as i32, steel_hi);
        }
        ToolKind::Sword => {
            // Espada: empuñadura, guarda dorada y hoja larga brillante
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
            // Hacha: mango + filo ancho lateral
            sp.fill_capsule(bx, by, tx, ty, 0.9, wood);
            let ix = tx.round() as i32;
            let iy = ty.round() as i32;
            let blade_dir = if side < 0.0 { -2 } else { 1 };
            sp.fill_rect(ix + blade_dir, iy - 2, 3, 4, steel);
            sp.fill_rect(ix + blade_dir + if side < 0.0 { 0 } else { 2 }, iy - 2, 1, 4, steel_hi);
        }
        ToolKind::Hoe => {
            // Azada: mango + hoja en L perpendicular para labrar tierra
            sp.fill_capsule(bx, by, tx, ty, 0.85, wood);
            let ix = tx.round() as i32;
            let iy = ty.round() as i32;
            let blade_x = if side < 0.0 { ix - 3 } else { ix };
            sp.fill_rect(blade_x, iy - 1, 4, 2, steel);
            sp.fill_rect(blade_x + if side < 0.0 { 0 } else { 3 }, iy + 1, 1, 2, steel_hi);
        }
        ToolKind::None => {}
    }
}

/// Genera un sprite 48x48 de colono HUMANO procedural en vista centinela con manos visibles, herramientas y carga.
/// `facing`: 0 = Sur (frente), 1 = Este (derecha), 2 = Norte (espalda), 3 = Oeste (izquierda).
/// `carry_kind`: 0=madera, 1=piedra, 2=bayas, 3=pala, 4=pico, 5=espada, 6=hacha, 7=azada.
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
    let phase = (f as f32) * std::f32::consts::FRAC_PI_2;

    let bob_y = match anim {
        ColonistAnim::Idle => if f == 1 || f == 2 { -1.0 } else { 0.0 },
        ColonistAnim::Walk | ColonistAnim::Carry => (phase.sin().abs() * -2.0).round(),
        ColonistAnim::Work => if f == 2 { 1.5 } else { -0.5 },
        ColonistAnim::Swim => (phase.sin() * 1.0).round(),
    };

    let cx = 24.0;
    let base_y = 38.0 + bob_y;
    let dir_x: f32 = match facing {
        1 => 1.0,
        3 => -1.0,
        _ => 0.0,
    };

    // Piernas humanas con pantalón y botas (ocultas bajo el agua si nada)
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
        // Botas oscuras
        sp.fill_rect((lx - 1.5).round() as i32, (base_y + 2.0 + ly_off).round() as i32, 3, 2, rgba(44, 34, 28, 255));
        sp.fill_rect((rx - 1.5).round() as i32, (base_y + 2.0 + ry_off).round() as i32, 3, 2, rgba(44, 34, 28, 255));
    }

    // Torso humano con túnica, cuello y cinturón
    sp.fill_rect((cx - 5.0).round() as i32, (base_y - 14.0).round() as i32, 10, 10, app.tunic_base);
    sp.fill_rect((cx - 5.0).round() as i32, (base_y - 10.0).round() as i32, 10, 6, app.tunic_shade);
    // Cinturón de cuero
    sp.fill_rect((cx - 5.0).round() as i32, (base_y - 7.0).round() as i32, 10, 2, rgba(68, 46, 30, 255));
    sp.set(cx.round() as i32, (base_y - 7.0).round() as i32, rgba(212, 174, 88, 255));

    // Cuello humano
    sp.fill_rect((cx - 1.5).round() as i32, (base_y - 16.0).round() as i32, 3, 3, app.skin_shade);

    // Cabeza humana proporcionada (sin orejas animales)
    let head_x = cx + dir_x * 0.8 + if anim == ColonistAnim::Work && f == 2 { dir_x * 1.6 } else { 0.0 };
    let head_y = base_y - 20.0;

    // Cabello trasero si tiene melena o coleta
    if app.hair_style == 1 {
        sp.fill_ellipse(head_x - dir_x * 1.2, head_y + 1.5, 5.8, 5.2, app.hair_shade);
    } else if app.hair_style == 2 {
        sp.fill_capsule(head_x - dir_x * 3.5, head_y - 1.0, head_x - dir_x * 5.8, head_y + 4.0, 1.8, app.hair_shade);
    }

    // Rostro humano
    sp.fill_ellipse(head_x, head_y, 4.9, 5.1, app.skin_base);
    sp.fill_ellipse(head_x - 1.0, head_y - 1.0, 2.5, 2.5, app.skin_hi);
    // Orejas humanas pequeñas laterales cuando mira de frente o espalda
    if facing == 0 || facing == 2 {
        sp.fill_rect((head_x - 5.5).round() as i32, (head_y - 1.0).round() as i32, 1, 3, app.skin_shade);
        sp.fill_rect((head_x + 4.5).round() as i32, (head_y - 1.0).round() as i32, 1, 3, app.skin_shade);
    }

    // Cabello superior / flequillo humano
    if facing == 2 {
        // Vista de espalda: cubre toda la nuca
        sp.fill_ellipse(head_x, head_y - 1.0, 5.2, 5.2, app.hair_base);
        sp.fill_ellipse(head_x, head_y + 1.5, 4.6, 3.0, app.hair_shade);
    } else {
        sp.fill_ellipse(head_x, head_y - 3.6, 5.1, 2.8, app.hair_base);
        if app.hair_style == 3 {
            // Flequillo inclinado
            sp.fill_rect((head_x - 4.0).round() as i32, (head_y - 3.0).round() as i32, 5, 2, app.hair_shade);
        } else if app.hair_style == 0 {
            // Corte corto con patillas
            sp.fill_rect((head_x - 4.8).round() as i32, (head_y - 3.0).round() as i32, 1, 3, app.hair_shade);
            sp.fill_rect((head_x + 3.8).round() as i32, (head_y - 3.0).round() as i32, 1, 3, app.hair_shade);
        }
    }

    // Ojos humanos expresivos (parpadean en frame 3 de Idle)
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
            // Cejas sutiles
            sp.fill_rect((head_x + eye_offset - 2.8).round() as i32, ey - 2, 2, 1, app.hair_shade);
            sp.fill_rect((head_x + eye_offset + 1.0).round() as i32, ey - 2, 2, 1, app.hair_shade);
        }
        // Boca humana sutil
        sp.set((head_x + eye_offset).round() as i32, ey + 2, app.skin_shade);
    }

    // BRAZOS CON MANGAS Y MANOS HUMANAS ARTICULADAS
    let (lhx, lhy, rhx, rhy) = match anim {
        ColonistAnim::Idle => {
            let sway = if f % 2 == 0 { 0.0 } else { 0.8 };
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
        ColonistAnim::Carry => {
            (cx - 6.0, base_y - 16.0, cx + 6.0, base_y - 16.0)
        }
        ColonistAnim::Swim => {
            let stroke = phase.cos() * 3.5;
            (cx - 9.0, base_y - 7.5 + stroke, cx + 9.0, base_y - 7.5 - stroke)
        }
    };

    // Mangas superiores de la túnica + antebrazos humanos
    let l_mid_x = (cx - 5.0 + lhx) * 0.5;
    let l_mid_y = (base_y - 12.0 + lhy) * 0.5;
    let r_mid_x = (cx + 5.0 + rhx) * 0.5;
    let r_mid_y = (base_y - 12.0 + rhy) * 0.5;

    sp.fill_capsule(cx - 4.8, base_y - 12.0, l_mid_x, l_mid_y, 1.7, app.tunic_shade);
    sp.fill_capsule(l_mid_x, l_mid_y, lhx, lhy, 1.3, app.skin_shade);

    sp.fill_capsule(cx + 4.8, base_y - 12.0, r_mid_x, r_mid_y, 1.7, app.tunic_base);
    sp.fill_capsule(r_mid_x, r_mid_y, rhx, rhy, 1.3, app.skin_base);

    // Manos humanas claramente visibles
    draw_hand(&mut sp, lhx.round() as i32, lhy.round() as i32, app.skin_base, app.skin_hi, app.skin_shade, false);
    draw_hand(&mut sp, rhx.round() as i32, rhy.round() as i32, app.skin_base, app.skin_hi, app.skin_shade, true);

    // Herramienta equipada visible en la mano derecha (si no carga un bulto con ambas manos)
    if anim != ColonistAnim::Carry {
        let tool_to_draw = if anim == ColonistAnim::Work && equipped_tool == ToolKind::None {
            ToolKind::Axe
        } else {
            equipped_tool
        };
        draw_tool_in_hand(&mut sp, tool_to_draw, rhx, rhy, dir_x, anim == ColonistAnim::Work, f);
    }

    // Objeto sostenido con ambas manos al acarrear del piso al almacén
    if anim == ColonistAnim::Carry {
        let bx = cx.round() as i32;
        let by = (base_y - 19.0).round() as i32;
        match carry_kind {
            0 => {
                sp.fill_rect(bx - 6, by - 2, 12, 4, rgba(126, 86, 52, 255));
                sp.fill_rect(bx - 6, by - 2, 2, 4, rgba(206, 170, 124, 255));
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
            _ => {}
        }
    }

    // Aro suave de agua si vadea la orilla (sin cuadros parpadeantes)
    if anim == ColonistAnim::Swim {
        sp.fill_rect(14, 35, 20, 9, rgba(32, 92, 104, 150));
        sp.fill_rect(15, 34, 18, 1, rgba(164, 214, 210, 190));
    }

    sp.apply_outline(rgba(18, 20, 22, 255));
    sp
}

/// Genera 4 texturas 64x64 diferenciadas de Tierra (sin costuras) en vista centinela:
/// 0 = Césped Completo (pradera verde densa con tréboles y florecillas)
/// 1 = Tierra con Musgo (suelo fértil húmedo con parches de musgo y piedritas)
/// 2 = Lodo Húmedo (cieno oscuro costero con charcos sutiles)
/// 3 = Tierra Seca / Arcilla (tierra cálida compacta con gravilla y grietas finas)
pub fn generate_earth_tile_64(seed: u64, variant: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let vseed = seed.wrapping_add(variant as u64 * 9173);

    for y in 0..64 {
        for x in 0..64 {
            let n1 = tiled_fbm_2d(x, y, 64, 4, vseed, 3);
            let n2 = tiled_fbm_2d(x, y, 64, 8, vseed + 51, 2);
            let grit = hash2d_f32(x, y, vseed + 99);

            let mut c = match variant % 4 {
                0 => {
                    // 0: Césped completo (verde frondoso continuo)
                    if n1 > 0.63 || n2 > 0.72 {
                        rgba(116, 154, 74, 255) // Hierba iluminada
                    } else if n1 > 0.44 {
                        rgba(86, 124, 58, 255)  // Césped medio
                    } else if n2 > 0.34 {
                        rgba(66, 102, 48, 255)  // Césped denso
                    } else {
                        rgba(52, 84, 42, 255)   // Sombra de tallos
                    }
                }
                1 => {
                    // 1: Tierra orgánica con musgo
                    if n1 > 0.50 {
                        if n2 > 0.56 {
                            rgba(94, 130, 66, 255) // Musgo vivo
                        } else {
                            rgba(68, 98, 52, 255)  // Musgo oscuro
                        }
                    } else if n2 > 0.54 {
                        rgba(112, 84, 58, 255)     // Tierra media
                    } else if n2 > 0.35 {
                        rgba(88, 64, 45, 255)      // Tierra húmeda
                    } else {
                        rgba(68, 49, 34, 255)      // Tierra profunda
                    }
                }
                2 => {
                    // 2: Lodo húmedo / cieno ribereño
                    let puddle = n1 < 0.34 && n2 < 0.48;
                    if puddle {
                        rgba(46, 62, 60, 255)      // Charco somero verdoso
                    } else if n1 > 0.64 {
                        rgba(86, 68, 52, 255)      // Borde de lodo seco
                    } else if n2 > 0.46 {
                        rgba(68, 52, 40, 255)      // Lodo medio
                    } else {
                        rgba(52, 40, 31, 255)      // Cieno oscuro
                    }
                }
                _ => {
                    // 3: Tierra seca / arcilla cálida
                    let crack = ((n1 * 8.0).fract() - 0.5).abs() < 0.035;
                    if crack {
                        rgba(82, 58, 40, 255)      // Grieta fina de sequía
                    } else if n1 > 0.60 {
                        rgba(146, 112, 78, 255)    // Arcilla clara
                    } else if n2 > 0.42 {
                        rgba(124, 92, 64, 255)     // Tierra cálida
                    } else {
                        rgba(102, 74, 50, 255)     // Tierra compacta
                    }
                }
            };

            // Detalles minerales/botánicos según variante
            match variant % 4 {
                0 => {
                    if grit > 0.986 {
                        c = rgba(232, 214, 128, 255); // Florecilla silvestre
                    } else if grit < 0.04 {
                        c = rgba(44, 72, 36, 255);
                    }
                }
                1 => {
                    if grit > 0.945 {
                        c = rgba(136, 124, 108, 255); // Guijarro
                    } else if grit < 0.05 {
                        c = rgba(50, 36, 26, 255);
                    }
                }
                2 => {
                    if grit > 0.955 {
                        c = rgba(114, 118, 104, 255); // Brillo húmedo sutil
                    }
                }
                _ => {
                    if grit > 0.935 {
                        c = rgba(164, 140, 114, 255); // Gravilla seca
                    }
                }
            }
            sp.set(x, y, c);
        }
    }

    // Briznas sutiles dentro del área central (lejos de bordes para mantener tileo limpio)
    let mut rng = Rng::new(vseed ^ 0xA55A);
    let blade_count = match variant % 4 {
        0 => 32,
        1 => 18,
        2 => 8,
        _ => 10,
    };
    for _ in 0..blade_count {
        let bx = rng.range_i32(4, 60);
        let by = rng.range_i32(5, 59);
        match variant % 4 {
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
            _ => {
                sp.set(bx, by, rgba(112, 86, 54, 255));
                sp.set(bx, by - 1, rgba(152, 134, 86, 255));
            }
        }
    }
    sp
}

/// Genera textura 64x64 de Piedra / Roca Estratificada en vista centinela
pub fn generate_stone_tile_64(seed: u64, variant: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let vseed = seed.wrapping_add(variant as u64 * 4099 + 777);

    for y in 0..64 {
        for x in 0..64 {
            // Estratos inclinados y grietas
            let strata = fbm_2d(x as f32 * 0.08, (y as f32 + x as f32 * 0.25) * 0.14, vseed, 3);
            let grain = hash2d_f32(x, y, vseed + 313);
            let crack = ((strata * 9.0).fract() - 0.5).abs();

            let mut c = if crack < 0.045 {
                rgba(46, 51, 56, 255) // Grieta oscura
            } else if strata > 0.65 {
                rgba(136, 145, 148, 255) // Cresta clara
            } else if strata > 0.45 {
                rgba(104, 113, 118, 255) // Roca media
            } else {
                rgba(76, 84, 89, 255)    // Roca sombreada
            };

            if grain > 0.94 && crack >= 0.05 {
                // Veta mineral o liquen
                c = if variant % 2 == 0 {
                    rgba(176, 178, 152, 255)
                } else {
                    rgba(96, 124, 92, 255)
                };
            }
            sp.set(x, y, c);
        }
    }

    // Bisel superior de roca para lectura táctil en vista centinela
    for x in 0..64 {
        if hash2d(x, 0, vseed) % 3 != 0 {
            sp.set(x, 0, rgba(156, 165, 168, 120));
        }
    }
    sp
}

/// Genera textura 64x64 de Mar / Agua serena y sin costuras (sin cuadros desplazándose).
/// `variant`: 0 = mar profundo tranquilo, 1 = agua costera somera, 2..3 = variaciones suaves de profundidad.
pub fn generate_sea_tile_64(seed: u64, variant: usize) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let wseed = seed.wrapping_add(1901 + (variant as u64) * 317);

    for y in 0..64 {
        for x in 0..64 {
            // Ruido periódico toroidal: garantiza que los bordes de 64x64 encajen sin líneas ni cuadros visibles
            let depth = tiled_fbm_2d(x, y, 64, 4, wseed, 3);
            let caustics = tiled_fbm_2d(x, y, 64, 8, wseed + 77, 2);

            let c = if variant % 2 == 1 {
                // Bajío costero más claro y sereno
                if depth > 0.68 && caustics > 0.56 {
                    rgba(52, 114, 120, 255)
                } else if depth > 0.44 {
                    rgba(38, 94, 104, 255)
                } else {
                    rgba(29, 78, 88, 255)
                }
            } else {
                // Mar abierto profundo y relajado (contraste bajo para no marear)
                if depth > 0.70 && caustics > 0.58 {
                    rgba(34, 82, 94, 255)
                } else if depth > 0.42 {
                    rgba(26, 68, 80, 255)
                } else {
                    rgba(20, 56, 68, 255)
                }
            };
            sp.set(x, y, c);
        }
    }
    sp
}

/// Genera 4 tipos distintos de Árboles procedurales en 64x64 (Roble de Musgo, Pino Centinela, Sauce de Limo, Palma Costera)
pub fn generate_tree_64(seed: u64, species: u8) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    let tseed = seed.wrapping_add(species as u64 * 6007);
    let mut rng = Rng::new(tseed);

    // Sombra proyectada en el suelo (vista centinela)
    sp.fill_ellipse(32.0, 55.0, 17.0, 6.0, rgba(16, 20, 18, 95));

    match species % 4 {
        0 => {
            // 0: Roble de Musgo (copa frondosa en capas + musgo colgante)
            let bark = rgba(86, 60, 42, 255);
            let bark_hi = rgba(122, 88, 62, 255);
            sp.fill_capsule(32.0, 56.0, 32.0, 32.0, 4.2, bark);
            sp.fill_capsule(31.0, 55.0, 31.0, 33.0, 1.5, bark_hi);
            // Raíces
            sp.fill_capsule(30.0, 54.0, 23.0, 58.0, 1.8, bark);
            sp.fill_capsule(34.0, 54.0, 41.0, 58.0, 1.8, bark);

            // Copa en 3 niveles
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
            // Zarcillos de musgo colgante estilo Rain World
            for _ in 0..7 {
                let vx = rng.range_i32(15, 50);
                let len = rng.range_i32(4, 10);
                for dy in 0..len {
                    sp.set(vx, 34 + dy, rgba(96, 138, 78, 255));
                }
            }
        }
        1 => {
            // 1: Pino Centinela (conífera en 4 pisos cónicos)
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
            // 2: Sauce de Limo (tronco claro + cortinas colgantes con esporas luminosas)
            sp.fill_capsule(31.0, 56.0, 34.0, 28.0, 3.8, rgba(132, 124, 112, 255));
            sp.fill_capsule(30.0, 55.0, 32.0, 30.0, 1.6, rgba(168, 160, 146, 255));
            sp.fill_ellipse(33.0, 21.0, 18.0, 11.0, rgba(56, 86, 72, 255));
            sp.fill_ellipse(31.0, 18.0, 14.0, 8.0, rgba(90, 132, 104, 255));
            for x in (16..50).step_by(3) {
                let drop = rng.range_i32(12, 24);
                for dy in 0..drop {
                    let c = if dy == drop - 1 {
                        rgba(226, 198, 108, 255) // Espora ámbar en la punta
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
            // 3: Palma Costera (crece cerca de la costa marina)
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
            // Frondas radiales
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

/// Genera 64x64 Refugio / Hoguera central de la colonia (2 frames con fuego animado)
pub fn generate_refuge_64(frame: usize) -> Sprite {
    let mut sp = Sprite::new(64, 64);
    sp.fill_ellipse(32.0, 53.0, 24.0, 8.0, rgba(14, 18, 18, 110));

    // Base de piedra circular
    sp.fill_ellipse(32.0, 44.0, 22.0, 12.0, rgba(84, 90, 94, 255));
    sp.fill_ellipse(32.0, 42.0, 20.0, 10.0, rgba(112, 120, 122, 255));

    // Techo / dosel de madera y tela tejida
    sp.fill_capsule(14.0, 44.0, 24.0, 18.0, 2.5, rgba(106, 72, 46, 255));
    sp.fill_capsule(50.0, 44.0, 40.0, 18.0, 2.5, rgba(106, 72, 46, 255));
    sp.fill_ellipse(32.0, 22.0, 19.0, 9.0, rgba(146, 78, 54, 255));
    sp.fill_ellipse(32.0, 19.0, 16.0, 6.0, rgba(184, 104, 68, 255));

    // Hoguera central encendida
    sp.fill_ellipse(32.0, 47.0, 7.0, 4.0, rgba(44, 34, 30, 255));
    let fshift = if frame % 2 == 0 { -1.0 } else { 1.0 };
    sp.fill_ellipse(32.0 + fshift * 0.5, 45.0, 4.5, 5.0, rgba(224, 106, 42, 255));
    sp.fill_ellipse(32.0 - fshift * 0.4, 44.0, 2.8, 3.6, rgba(248, 202, 92, 255));
    sp.set(32, 38 - (frame % 2) as i32, rgba(255, 236, 154, 255));

    sp.apply_outline(rgba(18, 18, 20, 240));
    sp
}

/// Genera 3 tipos distintos de Arbustos en 48x48 (Bayas, Helecho, Junco Costero)
pub fn generate_shrub_48(seed: u64, species: u8) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    let sseed = seed.wrapping_add(species as u64 * 3313);
    let mut rng = Rng::new(sseed);

    sp.fill_ellipse(24.0, 40.0, 13.0, 4.5, rgba(16, 20, 18, 85));

    match species % 3 {
        0 => {
            // Arbusto de Bayas
            sp.fill_ellipse(18.0, 32.0, 9.0, 7.0, rgba(42, 76, 46, 255));
            sp.fill_ellipse(30.0, 32.0, 9.0, 7.0, rgba(42, 76, 46, 255));
            sp.fill_ellipse(24.0, 27.0, 11.0, 8.5, rgba(68, 114, 64, 255));
            sp.fill_ellipse(22.0, 24.0, 7.5, 5.5, rgba(102, 150, 82, 255));
            // Bayas rojas/ámbar
            for _ in 0..9 {
                let bx = rng.range_i32(15, 34);
                let by = rng.range_i32(21, 34);
                sp.fill_rect(bx, by, 2, 2, rgba(218, 58, 64, 255));
                sp.set(bx, by, rgba(252, 132, 116, 255));
            }
        }
        1 => {
            // Helecho de Sombra
            let fronds = [(-13.0, -7.0), (-8.0, -14.0), (0.0, -16.0), (8.0, -14.0), (13.0, -7.0)];
            for &(dx, dy) in &fronds {
                sp.fill_capsule(24.0, 38.0, 24.0 + dx, 36.0 + dy, 2.4, rgba(44, 92, 68, 255));
                sp.fill_capsule(24.0, 37.0, 24.0 + dx * 0.85, 35.0 + dy * 0.85, 1.2, rgba(96, 152, 102, 255));
            }
        }
        _ => {
            // Junco Costero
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

/// Genera 3 tipos de Objetos / Recursos recolectables en 48x48 (Madera, Piedra mineral, Frutos)
pub fn generate_resource_48(kind: u8) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 12.0, 4.0, rgba(14, 18, 18, 90));

    match kind % 3 {
        0 => {
            // Pila de troncos caídos
            sp.fill_capsule(13.0, 35.0, 34.0, 33.0, 3.2, rgba(108, 72, 44, 255));
            sp.fill_capsule(15.0, 30.0, 33.0, 29.0, 3.0, rgba(132, 92, 56, 255));
            sp.fill_ellipse(14.0, 30.0, 2.5, 2.5, rgba(206, 174, 126, 255));
            sp.fill_ellipse(13.0, 35.0, 2.5, 2.5, rgba(196, 162, 114, 255));
        }
        1 => {
            // Afloramiento de piedra mineral
            sp.fill_ellipse(22.0, 34.0, 10.0, 6.5, rgba(84, 92, 98, 255));
            sp.fill_ellipse(28.0, 31.0, 7.0, 6.0, rgba(118, 128, 134, 255));
            sp.fill_ellipse(25.0, 27.0, 5.0, 4.0, rgba(154, 166, 172, 255));
            // Destello mineral
            sp.fill_rect(26, 28, 2, 2, rgba(212, 226, 186, 255));
        }
        _ => {
            // Cesta de frutos silvestres
            sp.fill_ellipse(24.0, 34.0, 9.0, 5.5, rgba(156, 106, 56, 255));
            sp.fill_ellipse(24.0, 31.0, 7.5, 3.5, rgba(196, 140, 78, 255));
            sp.fill_rect(19, 28, 3, 3, rgba(214, 58, 66, 255));
            sp.fill_rect(24, 27, 3, 3, rgba(232, 86, 74, 255));
            sp.fill_rect(27, 29, 3, 3, rgba(196, 44, 58, 255));
        }
    }

    sp.apply_outline(rgba(18, 20, 22, 225));
    sp
}

/// Genera las 5 herramientas pixel art 48x48 para el suelo/almacén (Pala, Pico, Espada, Hacha, Azada)
pub fn generate_tool_48(kind: ToolKind) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    sp.fill_ellipse(24.0, 39.0, 11.0, 3.5, rgba(14, 18, 18, 85));

    let wood = rgba(128, 88, 52, 255);
    let wood_hi = rgba(164, 118, 72, 255);
    let steel = rgba(172, 184, 194, 255);
    let steel_hi = rgba(224, 234, 242, 255);
    let steel_dark = rgba(102, 112, 120, 255);
    let gold = rgba(218, 176, 78, 255);

    match kind {
        ToolKind::Shovel => {
            // Pala inclinada con empuñadura en D y hoja curva
            sp.fill_capsule(13.0, 35.0, 28.0, 20.0, 1.7, wood);
            sp.fill_capsule(14.0, 34.0, 27.0, 21.0, 0.8, wood_hi);
            sp.fill_rect(10, 33, 5, 4, wood);
            sp.fill_ellipse(32.0, 17.0, 6.0, 5.0, steel);
            sp.fill_ellipse(33.0, 15.5, 4.0, 3.0, steel_hi);
            sp.fill_rect(29, 19, 3, 2, steel_dark);
        }
        ToolKind::Pickaxe => {
            // Pico minero con doble punta curva
            sp.fill_capsule(13.0, 36.0, 31.0, 18.0, 1.7, wood);
            sp.fill_capsule(14.0, 35.0, 30.0, 19.0, 0.8, wood_hi);
            sp.fill_capsule(21.0, 13.0, 30.0, 18.0, 2.1, steel);
            sp.fill_capsule(30.0, 18.0, 36.0, 27.0, 2.1, steel);
            sp.fill_capsule(22.0, 14.0, 29.0, 18.0, 1.0, steel_hi);
            sp.fill_rect(28, 16, 4, 4, steel_dark);
        }
        ToolKind::Sword => {
            // Espada de hierro con guarda dorada
            sp.fill_capsule(13.0, 35.0, 18.0, 30.0, 1.6, wood);
            sp.fill_ellipse(12.5, 35.5, 2.2, 2.2, gold);
            sp.fill_capsule(15.0, 26.0, 22.0, 33.0, 1.6, gold);
            sp.fill_capsule(19.0, 29.0, 36.0, 12.0, 2.2, steel);
            sp.fill_capsule(19.5, 28.5, 36.0, 12.0, 1.0, steel_hi);
        }
        ToolKind::Axe => {
            // Hacha de leñador con filo amplio
            sp.fill_capsule(13.0, 36.0, 32.0, 17.0, 1.8, wood);
            sp.fill_capsule(14.0, 35.0, 31.0, 18.0, 0.8, wood_hi);
            sp.fill_ellipse(32.0, 21.0, 5.5, 6.5, steel);
            sp.fill_rect(35, 16, 2, 10, steel_hi);
            sp.fill_rect(27, 17, 4, 4, steel_dark);
        }
        ToolKind::Hoe | ToolKind::None => {
            // Azada de labranza
            sp.fill_capsule(12.0, 36.0, 31.0, 17.0, 1.6, wood);
            sp.fill_capsule(13.0, 35.0, 30.0, 18.0, 0.8, wood_hi);
            sp.fill_capsule(28.0, 14.0, 35.0, 24.0, 2.0, steel);
            sp.fill_rect(32, 20, 4, 5, steel_hi);
            sp.fill_rect(29, 15, 3, 3, steel_dark);
        }
    }

    sp.apply_outline(rgba(18, 20, 22, 230));
    sp
}

/// Genera 3 variantes de Menas de Roca minables en 48x48 (Granito/Carbón, Mena Férrica/Cobre, Cuarzo/Plata)
pub fn generate_ore_vein_48(seed: u64, variant: u8) -> Sprite {
    let mut sp = Sprite::new(48, 48);
    let oseed = seed.wrapping_add(variant as u64 * 5113);
    let mut rng = Rng::new(oseed);

    // Sombra base en el suelo
    sp.fill_ellipse(24.0, 40.0, 15.0, 5.5, rgba(14, 18, 18, 105));

    let (rock_dark, rock_mid, rock_hi, ore_dark, ore_bright) = match variant % 3 {
        0 => (
            // Mena de roca oscura / carbón
            rgba(56, 60, 66, 255),
            rgba(88, 94, 100, 255),
            rgba(128, 136, 142, 255),
            rgba(26, 28, 34, 255),
            rgba(182, 194, 206, 255),
        ),
        1 => (
            // Mena férrica / bronce mineral
            rgba(68, 62, 62, 255),
            rgba(104, 96, 94, 255),
            rgba(142, 134, 128, 255),
            rgba(156, 86, 46, 255),
            rgba(228, 154, 82, 255),
        ),
        _ => (
            // Mena de cuarzo / mineral azulado
            rgba(60, 68, 76, 255),
            rgba(94, 104, 114, 255),
            rgba(136, 148, 158, 255),
            rgba(64, 128, 152, 255),
            rgba(158, 224, 238, 255),
        ),
    };

    // Cuerpo estratificado de la mena rocosa
    sp.fill_ellipse(24.0, 34.0, 14.0, 9.0, rock_dark);
    sp.fill_ellipse(18.0, 30.0, 8.5, 8.0, rock_mid);
    sp.fill_ellipse(29.0, 31.0, 8.0, 7.5, rock_mid);
    sp.fill_ellipse(24.0, 24.0, 9.5, 8.5, rock_mid);
    sp.fill_ellipse(22.0, 21.0, 6.0, 5.0, rock_hi);
    sp.fill_ellipse(29.0, 27.0, 4.0, 3.2, rock_hi);

    // Grietas y vetas minerales incrustadas
    for _ in 0..8 {
        let vx = rng.range_i32(14, 33);
        let vy = rng.range_i32(19, 36);
        sp.fill_rect(vx, vy, 3, 2, ore_dark);
        sp.set(vx, vy, ore_bright);
        if rng.next_f32() > 0.45 {
            sp.set(vx + 1, vy + 1, ore_bright);
        }
    }

    sp.apply_outline(rgba(16, 18, 20, 235));
    sp
}

/// Banco completo de texturas y sprites generados por semilla en Rust
pub struct PixelAtlas {
    pub earth: Vec<Sprite>,     // 4 x 64x64
    pub stone: Vec<Sprite>,     // 4 x 64x64
    pub sea: Vec<Sprite>,       // 4 x 64x64
    pub trees: Vec<Sprite>,     // 4 x 64x64 (especies)
    pub refuge: Vec<Sprite>,    // 2 x 64x64 (frames)
    pub shrubs: Vec<Sprite>,    // 3 x 48x48 (especies)
    pub resources: Vec<Sprite>, // 3 x 48x48 (Madera, Piedra, Frutos)
    pub ores: Vec<Sprite>,      // 3 x 48x48 (Menas de roca minables)
    pub tools: Vec<Sprite>,     // 5 x 48x48 (Pala, Pico, Espada, Hacha, Azada)
}

impl PixelAtlas {
    pub fn generate(seed: u64) -> Self {
        Self {
            earth: (0..4).map(|v| generate_earth_tile_64(seed, v)).collect(),
            stone: (0..4).map(|v| generate_stone_tile_64(seed, v)).collect(),
            sea: (0..4).map(|f| generate_sea_tile_64(seed, f)).collect(),
            trees: (0..4).map(|s| generate_tree_64(seed, s)).collect(),
            refuge: (0..2).map(generate_refuge_64).collect(),
            shrubs: (0..3).map(|s| generate_shrub_48(seed, s)).collect(),
            resources: (0..3).map(generate_resource_48).collect(),
            ores: (0..3).map(|v| generate_ore_vein_48(seed, v)).collect(),
            tools: vec![
                generate_tool_48(ToolKind::Shovel),
                generate_tool_48(ToolKind::Pickaxe),
                generate_tool_48(ToolKind::Sword),
                generate_tool_48(ToolKind::Axe),
                generate_tool_48(ToolKind::Hoe),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprite_dimensions_match_spec_64_and_48() {
        let atlas = PixelAtlas::generate(12345);
        assert_eq!(atlas.earth[0].w, 64);
        assert_eq!(atlas.earth[0].h, 64);
        assert_eq!(atlas.stone[0].w, 64);
        assert_eq!(atlas.sea[0].w, 64);
        assert_eq!(atlas.trees[0].w, 64);
        assert_eq!(atlas.refuge[0].w, 64);

        assert_eq!(atlas.shrubs[0].w, 48);
        assert_eq!(atlas.shrubs[0].h, 48);
        assert_eq!(atlas.resources[0].w, 48);
        assert_eq!(atlas.ores.len(), 3);
        assert_eq!(atlas.ores[0].w, 48);
        assert_eq!(atlas.ores[0].h, 48);
        assert_eq!(atlas.tools.len(), 5);
        assert_eq!(atlas.tools[0].w, 48);
        assert_eq!(atlas.tools[4].h, 48);

        let app = ColonistAppearance::from_seed(77);
        let col = generate_colonist_frame(&app, ColonistAnim::Work, 1, 1, 0, ToolKind::Pickaxe);
        assert_eq!(col.w, 48);
        assert_eq!(col.h, 48);
        // Asegura que hay píxeles opacos dibujados
        assert!(col.pixels.chunks_exact(4).any(|px| px[3] == 255));
    }
}
