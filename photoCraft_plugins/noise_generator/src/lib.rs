//! Noise Generator — PhotoCraft WebAssembly filter (ABI v1).
//!
//! Agent: Auto — thin module: `noise` algorithm, `params` parsing, `abi` host surface.
//!
//! Build:
//!
//! ```text
//! rustup target add wasm32-unknown-unknown
//! cargo build --release --target wasm32-unknown-unknown
//! ```
//!
//! Artefact: `target/wasm32-unknown-unknown/release/noise_generator.wasm`

#![allow(dead_code)]

pub mod abi;
pub mod manifest;
pub mod noise;
pub mod params;

pub use abi::{ABI_VERSION, pc_abi_version, pc_alloc, pc_filter, pc_manifest};
pub use manifest::{MANIFEST, PLUGIN_ID, PLUGIN_NAME, PLUGIN_VERSION};
