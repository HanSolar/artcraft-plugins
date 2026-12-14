//! Loads the release `.wasm` the way PhotoCraft does (wasmi, no imports).

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use wasmi::{Engine, Instance, Linker, Memory, Module, Store};

fn ensure_wasm() -> PathBuf {
    static WASM: OnceLock<PathBuf> = OnceLock::new();
    WASM.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = root.join("target/wasm32-unknown-unknown/release/noise_generator.wasm");

        let status = Command::new("cargo")
            .args([
                "build",
                "--release",
                "--target",
                "wasm32-unknown-unknown",
            ])
            .current_dir(&root)
            .status()
            .expect("spawn cargo build for wasm plugin");
        assert!(status.success(), "failed to build wasm artifact");
        path
    })
    .clone()
}

fn wasm_bytes() -> Vec<u8> {
    let path = ensure_wasm();
    std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

struct Plugin {
    store: Store<()>,
    instance: Instance,
}

impl Plugin {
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

    fn memory(&mut self) -> Memory {
        self.instance
            .get_memory(&self.store, "memory")
            .expect("memory export")
    }

    fn manifest(&mut self) -> String {
        let f = self
            .instance
            .get_typed_func::<(), i64>(&self.store, "pc_manifest")
            .expect("pc_manifest");
        let packed = f.call(&mut self.store, ()).expect("pc_manifest call");
        let len = (packed >> 32) as u32 as usize;
        let ptr = (packed & 0xFFFF_FFFF) as u32;
        let memory = self.memory();
        let mut buf = vec![0u8; len];
        memory
            .read(&self.store, ptr as usize, &mut buf)
            .expect("read manifest");
        String::from_utf8(buf).expect("manifest UTF-8")
    }

    fn alloc(&mut self, len: i32) -> u32 {
        let len = len.max(16);
        let f = self
            .instance
            .get_typed_func::<i32, i32>(&self.store, "pc_alloc")
            .expect("pc_alloc");
        let ptr = f.call(&mut self.store, len).expect("pc_alloc call");
        assert!(ptr != 0, "pc_alloc returned 0");
        ptr as u32
    }

    fn run_band(&mut self, band: BandSpec, params: &str) -> Result<Vec<f32>, i32> {
        let pixel_bytes = (band.width * band.height * band.channels * 4) as i32;
        let params_bytes = params.as_bytes();
        let buf_ptr = self.alloc(pixel_bytes);
        let params_ptr = self.alloc(params_bytes.len() as i32);
        let memory = self.memory();

        (0..band.width * band.height)
            .flat_map(|_| (0..band.channels).map(|c| if c == 3 { 1.0f32 } else { 0.25f32 }))
            .enumerate()
            .try_for_each(|(i, v)| {
                memory.write(&mut self.store, buf_ptr as usize + i * 4, &v.to_le_bytes())
            })
            .expect("write pixels");
        memory
            .write(&mut self.store, params_ptr as usize, params_bytes)
            .expect("write params");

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

#[derive(Clone, Copy)]
struct BandSpec {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    channels: u32,
}

impl BandSpec {
    fn params(self, canvas_w: u32, canvas_h: u32) -> String {
        format!(
            r#"{{"seed":42,"scale":16,"octaves":3,"amount":100,"mono":true,
                "_image":{{"x":{},"y":{},"width":{},"height":{},"overlap":0,
                          "canvasWidth":{canvas_w},"canvasHeight":{canvas_h},
                          "mode":"rgb","depth":8,"alpha":true,"channels":{}}}}}"#,
            self.x, self.y, self.width, self.height, self.channels
        )
    }
}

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

#[test]
fn manifest_is_readable_through_the_abi() {
    let bytes = wasm_bytes();
    let mut plugin = Plugin::instantiate(&bytes);
    let manifest = plugin.manifest();
    let parsed: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    assert_eq!(parsed["id"], "org.artcraft.noise_generator");
    assert_eq!(parsed["kind"], "filter");
    assert_eq!(parsed["area"], "canvas");
}

#[test]
fn filter_paints_a_band() {
    let bytes = wasm_bytes();
    let mut plugin = Plugin::instantiate(&bytes);
    let band = BandSpec {
        x: 0,
        y: 0,
        width: 32,
        height: 32,
        channels: 4,
    };
    let samples = plugin
        .run_band(band, &band.params(32, 32))
        .expect("filter ok");

    assert_eq!(samples.len(), 32 * 32 * 4);
    for px in 0..32 * 32 {
        assert_eq!(samples[px * 4 + 3], 1.0, "alpha changed at pixel {px}");
    }

    let distinct: std::collections::BTreeSet<u32> =
        (0..32 * 32).map(|p| samples[p * 4].to_bits()).collect();
    assert!(
        distinct.len() > 2,
        "expected varied noise, got {} values",
        distinct.len()
    );
}

#[test]
fn adjacent_bands_match_whole_image() {
    let bytes = wasm_bytes();
    let canvas_w = 16u32;
    let canvas_h = 16u32;

    let mut whole = Plugin::instantiate(&bytes);
    let full = BandSpec {
        x: 0,
        y: 0,
        width: canvas_w,
        height: canvas_h,
        channels: 4,
    };
    let whole_samples = whole
        .run_band(full, &full.params(canvas_w, canvas_h))
        .expect("full");

    let mut top = Plugin::instantiate(&bytes);
    let top_band = BandSpec {
        x: 0,
        y: 0,
        width: canvas_w,
        height: 8,
        channels: 4,
    };
    let top_samples = top
        .run_band(top_band, &top_band.params(canvas_w, canvas_h))
        .expect("top");

    let mut bottom = Plugin::instantiate(&bytes);
    let bottom_band = BandSpec {
        x: 0,
        y: 8,
        width: canvas_w,
        height: 8,
        channels: 4,
    };
    let bottom_samples = bottom
        .run_band(bottom_band, &bottom_band.params(canvas_w, canvas_h))
        .expect("bottom");

    for i in 0..top_samples.len() {
        assert_eq!(top_samples[i], whole_samples[i], "top mismatch at {i}");
    }
    let offset = (8 * canvas_w * 4) as usize;
    for i in 0..bottom_samples.len() {
        assert_eq!(
            bottom_samples[i],
            whole_samples[offset + i],
            "bottom mismatch at {i}"
        );
    }
}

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
    let err = plugin.run_band(band, r#"{"seed":1}"#).unwrap_err();
    assert_eq!(err, 3);
}
