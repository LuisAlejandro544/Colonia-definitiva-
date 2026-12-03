// noise.rs — Generador pseudoaleatorio determinista (SplitMix64) y funciones de ruido 2D / FBM
// para generar terrenos, costas marinas, biomas y texturas pixel art por semilla.

#[derive(Clone, Copy)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_add(0x9E37_79B9_7F4A_7C15),
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    pub fn range_i32(&mut self, min: i32, max_exclusive: i32) -> i32 {
        if max_exclusive <= min {
            return min;
        }
        let span = (max_exclusive - min) as u64;
        min + (self.next_u64() % span) as i32
    }
}

#[inline]
pub fn hash2d(x: i32, y: i32, seed: u64) -> u64 {
    let mut h = seed
        ^ (x as i64 as u64).wrapping_mul(0x517C_C1B7_2722_0A95)
        ^ (y as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

#[inline]
pub fn hash2d_f32(x: i32, y: i32, seed: u64) -> f32 {
    ((hash2d(x, y, seed) >> 40) as f32) / ((1u32 << 24) as f32)
}

#[inline]
fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Ruido de valor 2D continuo entre 0.0 y 1.0
pub fn value_noise_2d(x: f32, y: f32, seed: u64) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let x1 = x0 + 1;
    let y1 = y0 + 1;

    let sx = smoothstep(x - x0 as f32);
    let sy = smoothstep(y - y0 as f32);

    let n00 = hash2d_f32(x0, y0, seed);
    let n10 = hash2d_f32(x1, y0, seed);
    let n01 = hash2d_f32(x0, y1, seed);
    let n11 = hash2d_f32(x1, y1, seed);

    let nx0 = lerp(n00, n10, sx);
    let nx1 = lerp(n01, n11, sx);
    lerp(nx0, nx1, sy)
}

/// Movimiento Browniano Fractal (FBM) en 2D normalizado aproximadamente en [0.0, 1.0]
pub fn fbm_2d(x: f32, y: f32, seed: u64, octaves: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.5f32;
    let mut freq = 1.0f32;
    let mut norm = 0.0f32;

    for i in 0..octaves {
        sum += amp * value_noise_2d(x * freq, y * freq, seed.wrapping_add(i as u64 * 1013));
        norm += amp;
        amp *= 0.5;
        freq *= 2.02;
    }

    if norm > 0.0 { sum / norm } else { 0.0 }
}

/// FBM 2D con estiramiento de contraste para aprovechar todo el rango [0.0, 1.0].
pub fn contrast_fbm_2d(x: f32, y: f32, seed: u64, octaves: u32) -> f32 {
    let raw = fbm_2d(x, y, seed, octaves);
    ((raw - 0.27) / 0.46).clamp(0.0, 1.0)
}

/// Ruido de valor 2D periódico (toroidal) sobre un bloque de tamaño `size` píxeles y `cells` celdas base.
/// Garantiza que los bordes x=0 y x=size coincidan sin costuras visibles al repetir losetas.
pub fn tiled_value_noise_2d(px: i32, py: i32, size: i32, cells: i32, seed: u64) -> f32 {
    let c = cells.max(1);
    let ux = (px.rem_euclid(size) as f32 / size as f32) * c as f32;
    let uy = (py.rem_euclid(size) as f32 / size as f32) * c as f32;

    let x0 = (ux.floor() as i32).rem_euclid(c);
    let y0 = (uy.floor() as i32).rem_euclid(c);
    let x1 = (x0 + 1).rem_euclid(c);
    let y1 = (y0 + 1).rem_euclid(c);

    let sx = smoothstep(ux - ux.floor());
    let sy = smoothstep(uy - uy.floor());

    let n00 = hash2d_f32(x0, y0, seed);
    let n10 = hash2d_f32(x1, y0, seed);
    let n01 = hash2d_f32(x0, y1, seed);
    let n11 = hash2d_f32(x1, y1, seed);

    let nx0 = lerp(n00, n10, sx);
    let nx1 = lerp(n01, n11, sx);
    lerp(nx0, nx1, sy)
}

/// FBM periódico (sin costuras) para texturas 64x64 tileables.
pub fn tiled_fbm_2d(px: i32, py: i32, size: i32, base_cells: i32, seed: u64, octaves: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.5f32;
    let mut cells = base_cells.max(1);
    let mut norm = 0.0f32;

    for i in 0..octaves {
        sum += amp * tiled_value_noise_2d(px, py, size, cells, seed.wrapping_add(i as u64 * 2029));
        norm += amp;
        amp *= 0.5;
        cells *= 2;
    }

    if norm > 0.0 { sum / norm } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_rng_produces_identical_sequences() {
        let mut a = Rng::new(4242);
        let mut b = Rng::new(4242);
        for _ in 0..32 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn fbm_stays_within_unit_interval() {
        for y in 0..20 {
            for x in 0..20 {
                let v = fbm_2d(x as f32 * 0.17, y as f32 * 0.17, 99, 4);
                assert!((0.0..=1.0).contains(&v));
            }
        }
    }

    #[test]
    fn tiled_fbm_wraps_seamlessly() {
        for y in 0..64 {
            let a = tiled_fbm_2d(0, y, 64, 4, 123, 3);
            let b = tiled_fbm_2d(64, y, 64, 4, 123, 3);
            assert!((a - b).abs() < 1e-6);
        }
    }
}
