//! PhotoCraft WebAssembly ABI v1 exports for the grid filter.
//!
//! Agent: Auto — the entire host boundary lives here. Everything above this layer
//! is plain Rust; this module is the only place that deals in raw pointers, and it
//! is written so that **no input can make it panic**: every failure becomes an
//! error code, because a trap across the wasm boundary aborts the host's render.
//!
//! # Host contract (ABI v1)
//!
//! The host looks up four exports by name after instantiating the module with an
//! empty `Linker` (the plug-in must not import anything):
//!
//! | Export | Signature | Purpose |
//! |---|---|---|
//! | `pc_abi_version` | `() -> i32` | Must return `1`. |
//! | `pc_manifest` | `() -> i64` | Packs `(ptr, len)` of the manifest JSON. |
//! | `pc_alloc` | `(i32) -> i32` | Hands the host writable memory for buffers. |
//! | `pc_filter` | `(8 × i32) -> i32` | Rewrites one pixel band in place. |
//!
//! # Band rendering model
//!
//! The host splits a large image into horizontal bands and may run each band in a
//! **fresh instance**, so this module must not depend on state carried between
//! calls. Everything a band needs arrives as arguments.
//!
//! # Buffer layout
//!
//! `pc_filter` receives a buffer of little-endian **`f32` samples**, not packed
//! bytes. Samples are interleaved by channel and laid out row-major:
//!
//! ```text
//! index = (row * width + col) * channels + channel
//! ```
//!
//! A 4-channel RGBA buffer of `3 × 2` pixels is therefore:
//!
//! ```text
//! [r00 g00 b00 a00][r01 g01 b01 a01][r02 g02 b02 a02]
//! [r10 g10 b10 a10][r11 g11 b11 a11][r12 g12 b12 a12]
//! ```
//!
//! and its byte length is `width × height × channels × 4`.

use core::ptr;

use crate::grid::is_grid_line;
use crate::manifest::MANIFEST;
use crate::params::BandGeometry;

/// ABI version the host requires.
pub const ABI_VERSION: i32 = 1;

/// Every sample was processed and the band was rewritten in place.
pub const OK: i32 = 0;
/// The buffer or the format word was malformed (null pointer, short length,
/// unsupported depth/mode, or a misaligned buffer).
pub const ERR_INPUT: i32 = 1;
/// The params blob was absent, not valid UTF-8.
pub const ERR_PARAMS: i32 = 2;
/// The band geometry was absent from params or the dimensions overflowed.
pub const ERR_GEOMETRY: i32 = 3;

/// Returns the ABI version so the host can reject incompatible plug-ins.
#[unsafe(no_mangle)]
pub extern "C" fn pc_abi_version() -> i32 {
    ABI_VERSION
}

/// Returns the manifest as a packed `(length << 32) | pointer`.
///
/// wasm32 can only return one scalar to the host, so the pointer and the length of
/// the static manifest string are packed into a single `i64`. The pointer half is
/// always within 32 bits on wasm32. The host splits it back apart, then copies the
/// bytes out of this module's linear memory.
#[unsafe(no_mangle)]
pub extern "C" fn pc_manifest() -> i64 {
    let bytes = MANIFEST.as_bytes();
    let ptr = (bytes.as_ptr() as usize) as u32;
    let len = bytes.len() as u32;
    ((len as i64) << 32) | i64::from(ptr)
}

/// Size of the static bump arena handed out by [`pc_alloc`].
///
/// 8 MiB comfortably covers the host's largest band buffer plus the params blob.
/// It is a fixed array rather than a real allocator so the plug-in needs no
/// allocator machinery and stays tiny.
const ARENA_SIZE: usize = 8 * 1024 * 1024;

/// Backing storage for [`pc_alloc`], aligned to 16 bytes.
///
/// The alignment matters: the host may hand the buffer back to us as `f32`
/// samples, and [`pc_filter`] rejects a buffer that is not at least `f32`-aligned.
#[repr(align(16))]
struct Arena([u8; ARENA_SIZE]);

/// The heap the host allocates from. `static mut` is sound here because a wasm
/// instance is single-threaded and the host never calls `pc_alloc` concurrently.
static mut ARENA: Arena = Arena([0; ARENA_SIZE]);

/// Next free offset inside [`ARENA`].
static mut CURSOR: usize = 0;

/// Bump-allocates `size` bytes for the host (parameter blob and pixel buffer).
///
/// This is a simple bump allocator: allocations are handed out one after another,
/// always 16-byte aligned, and are never freed. That is fine because the host
/// allocates a small, bounded set of buffers per instance and then drops the whole
/// instance.
///
/// Returns a null pointer when `size` is not positive, when the request would
/// overflow `usize`, or when the arena is exhausted.
///
/// # Safety
/// Single-threaded ABI instance; the host writes into the returned region and must
/// not read past `size` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pc_alloc(size: i32) -> *mut u8 {
    if size <= 0 {
        return ptr::null_mut();
    }
    let size = size as usize;
    unsafe {
        // Round the cursor up to the next 16-byte boundary, then reserve `size`
        // bytes after it.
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

/// Paints the fixed 10 px grid into one band, in place.
///
/// For every pixel, the *document* coordinate (`_image.x + col`, `_image.y + row`)
/// is tested with [`is_grid_line`]. Grid pixels get their colour channels set to
/// `0.0` (black); every other pixel and the alpha channel are left exactly as the
/// host delivered them.
///
/// Using document coordinates rather than band-local ones is what keeps the grid
/// continuous: a band starting at row 40 picks up the pattern at row 40 instead of
/// restarting it at its own row 0.
///
/// # Parameters
///
/// - `buf` / `buf_len` — the `f32` sample buffer and its length **in bytes**.
/// - `width` / `height` — band size in pixels.
/// - `channels` — samples per pixel (1 = grey, 3 = RGB, 4 = RGBA).
/// - `format` — bit-packed descriptor: depth in bits `0..8`, alpha flag in bit 8,
///   colour mode in bits `16..24` (2 = indexed stored as RGB, 3 = RGB).
/// - `params` / `params_len` — UTF-8 JSON containing the `_image` geometry block.
///
/// # Returns
///
/// [`OK`] when the band was rewritten, otherwise one of [`ERR_INPUT`],
/// [`ERR_PARAMS`] or [`ERR_GEOMETRY`]. The function never unwinds, so the host can
/// treat any non-zero code as "leave this band untouched".
///
/// # Safety
/// `buf` / `params` must be valid for the stated lengths for the duration of the
/// call, and `buf` must be writable.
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
    // --- 1. Reject impossible geometry before touching any memory. -------------
    if width <= 0 || height <= 0 || !(1..=4).contains(&channels) {
        return ERR_GEOMETRY;
    }

    // --- 2. Validate the packed format word. -----------------------------------
    // Bits 0..8 hold the bit depth; 0 means "unknown but host-normalised".
    let depth = format & 0xFF;
    // Bits 16..24 hold the colour mode. Indexed (2) is stored as RGB by the host.
    let mode = (format >> 16) & 0xFF;
    let depth_ok = matches!(depth, 0 | 8 | 16 | 32);
    let mode_ok = matches!(mode, 2 | 3);
    if !depth_ok || !mode_ok {
        return ERR_INPUT;
    }

    // --- 3. Compute the expected buffer size with overflow checks. -------------
    let width = width as u32;
    let height = height as u32;
    let channels = channels as u32;
    // samples = width × height × channels, each sample being one f32 (4 bytes).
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
    // The host is allowed to hand us a larger buffer than needed, but never a
    // smaller one, and a negative length is nonsense.
    if buf.is_null() || buf_len < 0 || (buf_len as usize) < expected_bytes {
        return ERR_INPUT;
    }
    if params.is_null() || params_len <= 0 {
        return ERR_PARAMS;
    }

    // --- 4. View the raw memory as a writable byte slice and a params slice. ---
    // The lengths were verified above, so these views are in bounds. They live
    // only for the duration of this function; nothing escapes to the host.
    let (byte_slice, param_slice) = unsafe {
        (
            core::slice::from_raw_parts_mut(buf, expected_bytes),
            core::slice::from_raw_parts(params, params_len as usize),
        )
    };

    // --- 5. Parse the params JSON (UTF-8) and pull out the band geometry. ------
    let params_text = match core::str::from_utf8(param_slice) {
        Ok(text) => text,
        Err(_) => return ERR_PARAMS,
    };
    let geometry = match BandGeometry::parse(params_text) {
        Some(g) => g,
        None => return ERR_GEOMETRY,
    };

    // --- 6. The buffer must be f32-aligned before we reinterpret it. ----------
    if (byte_slice.as_mut_ptr() as usize) % core::mem::align_of::<f32>() != 0 {
        return ERR_INPUT;
    }

    // --- 7. Reinterpret the bytes as interleaved f32 samples. ----------------
    // The host uses native-endian f32, and wasm32 is little-endian, so the sample
    // order in memory matches the little-endian layout documented above.
    let samples: &mut [f32] = unsafe {
        core::slice::from_raw_parts_mut(byte_slice.as_mut_ptr().cast::<f32>(), sample_count)
    };

    // --- 8. Work out how many leading channels are colour (not alpha). -------
    // Alpha is either implied by 4 channels, or declared by bit 8 of the format
    // word for non-4-channel buffers. Alpha is never written, so the grid never
    // punches holes in transparent areas.
    let has_alpha = channels == 4 || ((format >> 8) & 0xFF) == 1 && channels > 1;
    let color_channels = if has_alpha && channels > 1 {
        channels - 1
    } else {
        channels
    };

    // --- 9. Walk the band, converting band-local to document coordinates. ----
    let mut row = 0_u32;
    while row < height {
        let mut col = 0_u32;
        while col < width {
            // Document-space position, i.e. where this pixel sits in the full
            // image. `saturating_add` keeps absurd offsets from wrapping.
            let gx = geometry.x.saturating_add(col);
            let gy = geometry.y.saturating_add(row);

            if is_grid_line(gx, gy) {
                // Row-major, channel-interleaved index of this pixel's first sample.
                let base =
                    ((row as usize) * (width as usize) + (col as usize)) * (channels as usize);
                // Write black into the colour channels only; alpha is preserved.
                let mut c = 0_u32;
                while c < color_channels {
                    samples[base + c as usize] = 0.0;
                    c += 1;
                }
            }
            col += 1;
        }
        row += 1;
    }

    // Canvas dimensions are parsed for ABI completeness and for Step 2 modes that
    // need to know where the image edges are (e.g. margin-aware grids).
    let _ = (geometry.canvas_width, geometry.canvas_height);
    OK
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The host refuses plug-ins whose ABI version it does not know.
    #[test]
    fn abi_version_is_one() {
        assert_eq!(pc_abi_version(), 1);
    }

    /// The packed manifest must report the exact static length, otherwise the host
    /// would read past (or short of) the string.
    #[test]
    fn manifest_pack_matches_static() {
        let packed = pc_manifest();
        let len = (packed >> 32) as u32;
        assert_eq!(len as usize, MANIFEST.len());
    }

    /// Every allocation the host receives must be suitably aligned for `f32`
    /// samples; the arena guarantees 16 bytes. Non-positive requests are host
    /// bugs and are reported as a null pointer rather than a zero-byte block.
    ///
    /// Kept as a single test because `pc_alloc` mutates the shared static arena
    /// cursor, which is single-threaded by contract but not under the default
    /// multi-threaded test harness.
    #[test]
    fn allocation_is_aligned_and_rejects_non_positive() {
        unsafe {
            let a = pc_alloc(16);
            assert!(!a.is_null());
            assert_eq!(a as usize % 16, 0);

            // An unaligned-size request still lands on a 16-byte boundary.
            let b = pc_alloc(5);
            assert!(!b.is_null());
            assert_eq!(b as usize % 16, 0);

            assert!(pc_alloc(0).is_null());
            assert!(pc_alloc(-4).is_null());
        }
    }

    /// Grid pixels lose their colour; off-grid pixels keep theirs, and alpha is
    /// never modified.
    #[test]
    fn filter_only_rewrites_colour_channels() {
        // 2×2 RGBA band at the very origin: (0,0) and (1,0)/(0,1) are on grid
        // lines, (1,1) is not.
        let mut pixels = [
            0.5f32, 0.5, 0.5, 0.25, // (0,0) on grid → black
            0.5, 0.5, 0.5, 0.25, // (1,0) on grid (y = 0) → black
            0.5, 0.5, 0.5, 0.25, // (0,1) on grid (x = 0) → black
            0.5, 0.5, 0.5, 0.25, // (1,1) off grid → unchanged
        ];
        let params = r#"{"_image":{"x":0,"y":0,"canvasWidth":2,"canvasHeight":2}}"#;
        let format = 8 | (1 << 8) | (3 << 16);
        let bytes = pixels.len() * 4;

        let code = unsafe {
            pc_filter(
                pixels.as_mut_ptr().cast::<u8>(),
                bytes as i32,
                2,
                2,
                4,
                format,
                params.as_ptr(),
                params.len() as i32,
            )
        };

        assert_eq!(code, OK);
        assert_eq!(&pixels[0..3], &[0.0, 0.0, 0.0], "grid pixel (0,0)");
        assert_eq!(&pixels[4..7], &[0.0, 0.0, 0.0], "grid pixel (1,0) via y = 0");
        assert_eq!(&pixels[8..11], &[0.0, 0.0, 0.0], "grid pixel (0,1) via x = 0");
        assert_eq!(&pixels[12..15], &[0.5, 0.5, 0.5], "off-grid pixel (1,1)");
        // Alpha survives everywhere.
        assert_eq!(pixels[3], 0.25);
        assert_eq!(pixels[7], 0.25);
        assert_eq!(pixels[11], 0.25);
        assert_eq!(pixels[15], 0.25);
    }

    /// Missing geometry is a hard error so the host leaves the band alone rather
    /// than rendering a misaligned grid.
    #[test]
    fn filter_reports_missing_geometry() {
        let mut pixels = [0.5f32; 4 * 4];
        let params = r#"{"gridSize":10}"#;
        let format = 8 | (1 << 8) | (3 << 16);
        let code = unsafe {
            pc_filter(
                pixels.as_mut_ptr().cast::<u8>(),
                (pixels.len() * 4) as i32,
                2,
                2,
                4,
                format,
                params.as_ptr(),
                params.len() as i32,
            )
        };
        assert_eq!(code, ERR_GEOMETRY);
    }

    /// A buffer shorter than the declared geometry must be rejected, not read.
    #[test]
    fn filter_reports_short_buffer() {
        let mut pixels = [0.5f32; 4];
        let params = r#"{"_image":{"x":0,"y":0,"canvasWidth":4,"canvasHeight":4}}"#;
        let format = 8 | (1 << 8) | (3 << 16);
        // Claim 4×4 RGBA (64 bytes) while providing only 16 bytes.
        let code = unsafe {
            pc_filter(
                pixels.as_mut_ptr().cast::<u8>(),
                (pixels.len() * 4) as i32,
                4,
                4,
                4,
                format,
                params.as_ptr(),
                params.len() as i32,
            )
        };
        assert_eq!(code, ERR_INPUT);
    }
}
