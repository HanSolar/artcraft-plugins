//! PhotoCraft WebAssembly ABI v1 exports.
//!
//! Agent: Auto — mirrors the host contract in photocraft docs/plugins.md.
//! No panics across the boundary; every entry point is total.

use core::ptr;

use crate::manifest::MANIFEST;
use crate::noise::fbm;
use crate::params::{BandGeometry, NoiseParams};

/// ABI version the host requires.
pub const ABI_VERSION: i32 = 1;

pub const OK: i32 = 0;
pub const ERR_INPUT: i32 = 1;
pub const ERR_PARAMS: i32 = 2;
pub const ERR_GEOMETRY: i32 = 3;

#[unsafe(no_mangle)]
pub extern "C" fn pc_abi_version() -> i32 {
    ABI_VERSION
}

#[unsafe(no_mangle)]
pub extern "C" fn pc_manifest() -> i64 {
    let bytes = MANIFEST.as_bytes();
    let ptr = (bytes.as_ptr() as usize) as u32;
    let len = bytes.len() as u32;
    ((len as i64) << 32) | i64::from(ptr)
}

const ARENA_SIZE: usize = 8 * 1024 * 1024;

#[repr(align(16))]
struct Arena([u8; ARENA_SIZE]);

static mut ARENA: Arena = Arena([0; ARENA_SIZE]);
static mut CURSOR: usize = 0;

/// Bump-allocates `size` bytes for the host (params / pixel buffer).
///
/// # Safety
/// Single-threaded ABI instance; host writes into the returned region.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_alloc(size: i32) -> *mut u8 {
    if size <= 0 {
        return ptr::null_mut();
    }
    let size = size as usize;
    unsafe {
        let aligned = (CURSOR + 15) & !15;
        let end = match aligned.checked_add(size) {
            Some(end) => end,
            None => return ptr::null_mut(),
        };
        if end > ARENA_SIZE {
            return ptr::null_mut();
        }
        CURSOR = end;
        ptr::addr_of_mut!(ARENA.0).cast::<u8>().add(aligned)
    }
}

/// Filters a band in place with seeded noise.
///
/// # Safety
/// `buf` / `params` must be valid for the stated lengths for the call duration.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_filter(
    buf: *mut u8,
    buf_len: i32,
    width: i32,
    height: i32,
    channels: i32,
    format: i32,
    params: *const u8,
    params_len: i32,
) -> i32 {
    if width <= 0 || height <= 0 || !(1..=4).contains(&channels) {
        return ERR_GEOMETRY;
    }

    let depth = format & 0xFF;
    let mode = (format >> 16) & 0xFF;
    let depth_ok = matches!(depth, 0 | 8 | 16 | 32);
    // Indexed (2) stored as RGB, and RGB (3).
    let mode_ok = matches!(mode, 2 | 3);
    if !depth_ok || !mode_ok {
        return ERR_INPUT;
    }

    let width = width as u32;
    let height = height as u32;
    let channels = channels as u32;
    let sample_count = match (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(channels as usize))
    {
        Some(n) => n,
        None => return ERR_GEOMETRY,
    };
    let expected_bytes = match sample_count.checked_mul(4) {
        Some(n) => n,
        None => return ERR_GEOMETRY,
    };
    if buf.is_null() || buf_len < 0 || (buf_len as usize) < expected_bytes {
        return ERR_INPUT;
    }
    if params.is_null() || params_len <= 0 {
        return ERR_PARAMS;
    }

    let (byte_slice, param_slice) = unsafe {
        (
            core::slice::from_raw_parts_mut(buf, expected_bytes),
            core::slice::from_raw_parts(params, params_len as usize),
        )
    };

    let params_text = match core::str::from_utf8(param_slice) {
        Ok(text) => text,
        Err(_) => return ERR_PARAMS,
    };

    let geometry = match BandGeometry::parse(params_text) {
        Some(g) => g,
        None => return ERR_GEOMETRY,
    };
    let cfg = NoiseParams::from_json(params_text);

    if (byte_slice.as_mut_ptr() as usize) % core::mem::align_of::<f32>() != 0 {
        return ERR_INPUT;
    }

    let samples: &mut [f32] = unsafe {
        core::slice::from_raw_parts_mut(byte_slice.as_mut_ptr().cast::<f32>(), sample_count)
    };

    let has_alpha = channels == 4 || ((format >> 8) & 0xFF) == 1 && channels > 1;
    let color_channels = if has_alpha && channels > 1 {
        channels - 1
    } else {
        channels
    };

    let scale = if cfg.scale <= 0.0 { 1.0 } else { cfg.scale };
    let amount = cfg.amount.clamp(0.0, 1.0);

    let mut row = 0_u32;
    while row < height {
        let mut col = 0_u32;
        while col < width {
            let gx = geometry.x.saturating_add(col) as f32;
            let gy = geometry.y.saturating_add(row) as f32;
            let nx = gx / scale;
            let ny = gy / scale;

            let n0 = fbm(cfg.seed, nx, ny, cfg.octaves);
            let n1 = if cfg.mono {
                n0
            } else {
                fbm(cfg.seed.wrapping_add(0xA341_316C), nx, ny, cfg.octaves)
            };
            let n2 = if cfg.mono {
                n0
            } else {
                fbm(cfg.seed.wrapping_add(0xC2B2_AE35), nx, ny, cfg.octaves)
            };

            let base = ((row as usize) * (width as usize) + (col as usize)) * (channels as usize);
            let noise_rgb = [n0, n1, n2];

            let mut c = 0_u32;
            while c < color_channels {
                let idx = base + c as usize;
                let src = samples[idx];
                let noise = noise_rgb[(c as usize).min(2)];
                samples[idx] = src + (noise - src) * amount;
                c += 1;
            }
            // Leave alpha untouched when present.
            col += 1;
        }
        row += 1;
    }

    // Silence unused warning if canvas dims are only for future stretch modes.
    let _ = (geometry.canvas_width, geometry.canvas_height);

    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_is_one() {
        assert_eq!(pc_abi_version(), 1);
    }

    #[test]
    fn manifest_pack_matches_static() {
        let packed = pc_manifest();
        let len = (packed >> 32) as u32;
        assert_eq!(len as usize, MANIFEST.len());
    }

    #[test]
    fn allocation_is_aligned() {
        unsafe {
            let a = pc_alloc(16);
            assert!(!a.is_null());
            assert_eq!(a as usize % 16, 0);
        }
    }
}
