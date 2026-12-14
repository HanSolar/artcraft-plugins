//! Cheap seeded value noise and fBm for PhotoCraft's interpreter budget.
//!
//! Agent: Auto — value noise (not gradient) keeps each octave to a few hashes
//! and lerps so banded wasm runs stay under the host fuel limit.

/// Integer avalanche (xxHash-style) for lattice corners.
#[inline]
fn avalanche(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    x
}

#[inline]
fn corner(seed: u32, x: i32, y: i32) -> u32 {
    let a = (x as u32).wrapping_mul(0x9E37_79B1) ^ seed.rotate_left(13);
    let b = (y as u32).wrapping_mul(0x85EB_CA77);
    avalanche(a ^ b)
}

/// Lattice sample in `0.0..1.0`.
#[inline]
fn lattice(seed: u32, x: i32, y: i32) -> f32 {
    ((corner(seed, x, y) >> 8) as f32) * (1.0 / 16_777_216.0)
}

#[inline]
fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Single-octave value noise in `0.0..1.0`.
#[inline]
pub fn value_noise(seed: u32, x: f32, y: f32) -> f32 {
    if !x.is_finite() || !y.is_finite() {
        return 0.5;
    }

    let xf = x.floor();
    let yf = y.floor();
    let ix = xf as i32;
    let iy = yf as i32;
    let fx = x - xf;
    let fy = y - yf;

    let u = fade(fx);
    let v = fade(fy);

    let n00 = lattice(seed, ix, iy);
    let n10 = lattice(seed, ix + 1, iy);
    let n01 = lattice(seed, ix, iy + 1);
    let n11 = lattice(seed, ix + 1, iy + 1);

    lerp(lerp(n00, n10, u), lerp(n01, n11, u), v)
}

const LACUNARITY: f32 = 2.0;
const GAIN: f32 = 0.5;

/// Fractal Brownian motion, normalised to `0.0..1.0`.
#[inline]
pub fn fbm(seed: u32, x: f32, y: f32, octaves: u32) -> f32 {
    let octaves = octaves.clamp(1, 8);
    let mut amp = 1.0_f32;
    let mut freq = 1.0_f32;
    let mut sum = 0.0_f32;
    let mut norm = 0.0_f32;

    let mut o = 0_u32;
    while o < octaves {
        // Offset each octave so lattices do not align.
        let ox = x * freq + (o as f32) * 17.0;
        let oy = y * freq + (o as f32) * 31.0;
        sum += value_noise(seed.wrapping_add(o.wrapping_mul(0x9E37_79B9)), ox, oy) * amp;
        norm += amp;
        amp *= GAIN;
        freq *= LACUNARITY;
        o += 1;
    }

    if norm <= 0.0 {
        0.5
    } else {
        (sum / norm).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sample() {
        let a = fbm(42, 3.25, 7.5, 4);
        let b = fbm(42, 3.25, 7.5, 4);
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_differ() {
        let a = fbm(1, 10.0, 10.0, 3);
        let b = fbm(2, 10.0, 10.0, 3);
        assert_ne!(a, b);
    }

    #[test]
    fn output_stays_in_unit_interval() {
        for y in 0..16 {
            for x in 0..16 {
                let n = fbm(99, x as f32 * 0.37, y as f32 * 0.41, 5);
                assert!((0.0..=1.0).contains(&n), "n={n}");
            }
        }
    }
}
