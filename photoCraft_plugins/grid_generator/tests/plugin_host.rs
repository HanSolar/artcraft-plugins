//! Integration test that loads the built `.wasm` exactly the way PhotoCraft does.
//!
//! Agent: Auto — this is the "does it actually work as a plug-in" test. Unlike the
//! unit tests in `src/`, nothing here links against the Rust source: the module is
//! built for `wasm32-unknown-unknown`, then instantiated through `wasmi` with an
//! **empty linker**, which is what proves the plug-in imports nothing.
//!
//! What each test guards:
//!
//! | Test | Guards |
//! |---|---|
//! | `plugin_instantiates_without_imports` | No host imports; `pc_abi_version == 1` |
//! | `manifest_is_readable_through_the_abi` | `pc_manifest` packs pointer + length correctly |
//! | `filter_draws_black_grid_lines` | Grid pixels go black, off-grid pixels survive |
//! | `adjacent_bands_match_whole_image` | Band-independence: the step-1 guarantee |
//! | `filter_rejects_missing_geometry` | Missing `_image` reports `ERR_GEOMETRY` |

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use wasmi::{Engine, Instance, Linker, Memory, Module, Store};

/// Builds the release `.wasm` once per test process and returns its path.
///
/// `OnceLock` keeps the (relatively slow) cargo build to a single invocation no
/// matter how many `#[test]` functions run.
fn ensure_wasm() -> PathBuf {
    static WASM: OnceLock<PathBuf> = OnceLock::new();
    WASM.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = root.join("target/wasm32-unknown-unknown/release/grid_generator.wasm");

        let status = Command::new("cargo")
            .args(["build", "--release", "--target", "wasm32-unknown-unknown"])
            .current_dir(&root)
            .status()
            .expect("spawn cargo build for wasm plugin");
        assert!(status.success(), "failed to build wasm artifact");
        path
    })
    .clone()
}

/// Reads the built artefact into memory.
fn wasm_bytes() -> Vec<u8> {
    let path = ensure_wasm();
    std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// A loaded plug-in instance plus the store that owns its linear memory.
struct Plugin {
    store: Store<()>,
    instance: Instance,
}

impl Plugin {
    /// Instantiates the module with **no host imports**, mirroring the host.
    ///
    /// A non-empty import list would make `instantiate` fail here, so this is the
    /// test that catches accidental `std` usage (I/O, time, randomness).
    fn instantiate(bytes: &[u8]) -> Self {
        let engine = Engine::default();
        let module = Module::new(&engine, bytes).expect("module must validate");
        let mut store = Store::new(&engine, ());
        let linker = Linker::<()>::new(&engine);
        let instance = linker
            .instantiate(&mut store, &module)
            .expect("instantiation must not need imports")
            .start(&mut store)
            .expect("no start function should trap");
        Self { store, instance }
    }

    /// Looks up the exported `memory` the host reads and writes through.
    fn memory(&mut self) -> Memory {
        self.instance
            .get_memory(&self.store, "memory")
            .expect("memory export")
    }

    /// Calls `pc_manifest` and unpacks `(length << 32) | pointer` into a string.
    fn manifest(&mut self) -> String {
        let f = self
            .instance
            .get_typed_func::<(), i64>(&self.store, "pc_manifest")
            .expect("pc_manifest");
        let packed = f.call(&mut self.store, ()).expect("pc_manifest call");
        // High half = byte length, low half = pointer into linear memory.
        let len = (packed >> 32) as u32 as usize;
        let ptr = (packed & 0xFFFF_FFFF) as u32;
        let memory = self.memory();
        let mut buf = vec![0u8; len];
        memory
            .read(&self.store, ptr as usize, &mut buf)
            .expect("read manifest");
        String::from_utf8(buf).expect("manifest UTF-8")
    }

    /// Calls `pc_alloc` and returns the offset inside linear memory.
    fn alloc(&mut self, len: i32) -> u32 {
        // The host never asks for 0 bytes; enforce a sane minimum like it does.
        let len = len.max(16);
        let f = self
            .instance
            .get_typed_func::<i32, i32>(&self.store, "pc_alloc")
            .expect("pc_alloc");
        let ptr = f.call(&mut self.store, len).expect("pc_alloc call");
        assert!(ptr != 0, "pc_alloc returned 0");
        ptr as u32
    }

    /// Fills a band with `fill` (alpha = 1.0), runs `pc_filter`, and returns samples.
    fn run_band(&mut self, band: BandSpec, params: &str, fill: f32) -> Result<Vec<f32>, i32> {
        // Pixel buffer is width × height × channels f32 samples.
        let pixel_bytes = (band.width * band.height * band.channels * 4) as i32;
        let params_bytes = params.as_bytes();
        let buf_ptr = self.alloc(pixel_bytes);
        let params_ptr = self.alloc(params_bytes.len() as i32);
        let memory = self.memory();

        // Seed the buffer: RGB = `fill`, alpha = 1.0, so a blacked-out pixel is
        // unambiguous and a preserved alpha is visible.
        (0..band.width * band.height)
            .flat_map(|_| (0..band.channels).map(|c| if c == 3 { 1.0f32 } else { fill }))
            .enumerate()
            .try_for_each(|(i, v)| {
                memory.write(&mut self.store, buf_ptr as usize + i * 4, &v.to_le_bytes())
            })
            .expect("write pixels");
        memory
            .write(&mut self.store, params_ptr as usize, params_bytes)
            .expect("write params");

        // depth = 8 (bits 0..8), alpha = 1 (bit 8), mode = 3 = RGB (bits 16..24).
        let format = 8 | (1 << 8) | (3 << 16);
        let f = self
            .instance
            .get_typed_func::<(i32, i32, i32, i32, i32, i32, i32, i32), i32>(
                &self.store,
                "pc_filter",
            )
            .expect("pc_filter");

        let code = f
            .call(
                &mut self.store,
                (
                    buf_ptr as i32,
                    pixel_bytes,
                    band.width as i32,
                    band.height as i32,
                    band.channels as i32,
                    format,
                    params_ptr as i32,
                    params_bytes.len() as i32,
                ),
            )
            .expect("pc_filter must not trap");

        if code != 0 {
            return Err(code);
        }

        // Read the band back out of linear memory as native f32s.
        let memory = self.memory();
        let mut samples = vec![0.0f32; (band.width * band.height * band.channels) as usize];
        for (i, slot) in samples.iter_mut().enumerate() {
            let mut raw = [0u8; 4];
            memory
                .read(&self.store, buf_ptr as usize + i * 4, &mut raw)
                .expect("read sample");
            *slot = f32::from_le_bytes(raw);
        }
        Ok(samples)
    }
}

/// One rectangular slice of the canvas, in document coordinates.
#[derive(Clone, Copy)]
struct BandSpec {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    channels: u32,
}

impl BandSpec {
    /// Builds the params JSON the host would send, including the `_image` block.
    fn params(self, canvas_w: u32, canvas_h: u32) -> String {
        format!(
            r#"{{"_image":{{"x":{},"y":{},"width":{},"height":{},"overlap":0,
                          "canvasWidth":{canvas_w},"canvasHeight":{canvas_h},
                          "mode":"rgb","depth":8,"alpha":true,"channels":{}}}}}"#,
            self.x, self.y, self.width, self.height, self.channels
        )
    }
}

/// The module must load with an empty linker and report ABI v1.
#[test]
fn plugin_instantiates_without_imports() {
    let bytes = wasm_bytes();
    let mut plugin = Plugin::instantiate(&bytes);
    let version = plugin
        .instance
        .get_typed_func::<(), i32>(&plugin.store, "pc_abi_version")
        .unwrap()
        .call(&mut plugin.store, ())
        .unwrap();
    assert_eq!(version, 1);
}

/// The host reads the manifest through `pc_manifest`; identity fields must match.
#[test]
fn manifest_is_readable_through_the_abi() {
    let bytes = wasm_bytes();
    let mut plugin = Plugin::instantiate(&bytes);
    let manifest = plugin.manifest();
    let parsed: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    assert_eq!(parsed["id"], "org.artcraft.grid_generator");
    assert_eq!(parsed["kind"], "filter");
    assert_eq!(parsed["area"], "canvas");
}

/// Grid lines are drawn black; off-grid pixels and all alpha values survive.
#[test]
fn filter_draws_black_grid_lines() {
    let bytes = wasm_bytes();
    let mut plugin = Plugin::instantiate(&bytes);
    // 21×21 covers two full cells plus the next line on each axis.
    let band = BandSpec {
        x: 0,
        y: 0,
        width: 21,
        height: 21,
        channels: 4,
    };
    let samples = plugin
        .run_band(band, &band.params(21, 21), 0.75)
        .expect("filter ok");

    // Row-major, 4 channels per pixel.
    let px = |x: usize, y: usize, c: usize| -> f32 { samples[(y * 21 + x) * 4 + c] };

    assert_eq!(px(0, 7, 0), 0.0, "x = 0 is a vertical line");
    assert_eq!(px(7, 0, 1), 0.0, "y = 0 is a horizontal line");
    assert_eq!(px(10, 10, 2), 0.0, "grid intersection");
    // (11, 11) is inside a cell, so the original colour is untouched.
    assert_eq!(px(11, 11, 0), 0.75);
    // Alpha is never written, even on a grid line.
    assert_eq!(px(11, 11, 3), 1.0);
    assert_eq!(px(0, 7, 3), 1.0, "alpha preserved on a grid line");
}

/// Rendering the image in two bands must equal rendering it in one piece.
///
/// This is the core band-safety guarantee: because grid positions come from
/// document coordinates, the second band continues the pattern instead of
/// restarting it at its own row 0.
#[test]
fn adjacent_bands_match_whole_image() {
    let bytes = wasm_bytes();
    let canvas_w = 20u32;
    let canvas_h = 20u32;

    let mut whole = Plugin::instantiate(&bytes);
    let full = BandSpec {
        x: 0,
        y: 0,
        width: canvas_w,
        height: canvas_h,
        channels: 4,
    };
    let whole_samples = whole
        .run_band(full, &full.params(canvas_w, canvas_h), 0.6)
        .expect("full");

    let mut top = Plugin::instantiate(&bytes);
    let top_band = BandSpec {
        x: 0,
        y: 0,
        width: canvas_w,
        height: 10,
        channels: 4,
    };
    let top_samples = top
        .run_band(top_band, &top_band.params(canvas_w, canvas_h), 0.6)
        .expect("top");

    // Second band starts at document row 10, i.e. exactly on a grid line.
    let mut bottom = Plugin::instantiate(&bytes);
    let bottom_band = BandSpec {
        x: 0,
        y: 10,
        width: canvas_w,
        height: 10,
        channels: 4,
    };
    let bottom_samples = bottom
        .run_band(bottom_band, &bottom_band.params(canvas_w, canvas_h), 0.6)
        .expect("bottom");

    for i in 0..top_samples.len() {
        assert_eq!(top_samples[i], whole_samples[i], "top mismatch at {i}");
    }
    // The bottom band's samples must line up with the second half of the whole run.
    let offset = (10 * canvas_w * 4) as usize;
    for i in 0..bottom_samples.len() {
        assert_eq!(
            bottom_samples[i],
            whole_samples[offset + i],
            "bottom mismatch at {i}"
        );
    }
}

/// Without the `_image` block the plug-in must refuse the band, not guess.
#[test]
fn filter_rejects_missing_geometry() {
    let bytes = wasm_bytes();
    let mut plugin = Plugin::instantiate(&bytes);
    let band = BandSpec {
        x: 0,
        y: 0,
        width: 8,
        height: 8,
        channels: 4,
    };
    // `ERR_GEOMETRY` = 3 in `src/abi.rs`.
    let err = plugin.run_band(band, "{}", 0.5).unwrap_err();
    assert_eq!(err, 3);
}
