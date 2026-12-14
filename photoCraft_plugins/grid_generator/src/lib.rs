//! Grid Generator — PhotoCraft WebAssembly filter (ABI v1).
//!
//! Agent: Auto — crate root: declares the algorithm, parameter, manifest and ABI
//! modules, and re-exports the four functions the PhotoCraft host looks up by name.
//!
//! # What this plug-in does
//!
//! Step 1 of the Grid plug-in: paint a **fixed 10 px × 10 px** black grid over
//! the image. Every pixel whose *document* coordinate is an exact multiple of 10
//! on either axis is treated as a grid line and has its RGB channels set to 0.
//! Non-grid pixels and the alpha channel are left untouched, so the grid behaves
//! like an overlay rather than a destructive fill.
//!
//! # Module layout
//!
//! | Module | Responsibility |
//! |---|---|
//! | [`grid`] | Pure grid math — "is this document pixel on a grid line?" |
//! | [`params`] | Reads the `_image` geometry block the host appends to params |
//! | [`manifest`] | Static JSON the host reads at install time (id, name, params) |
//! | [`abi`] | The `pc_*` C-ABI boundary: allocation, manifest packing, filtering |
//!
//! # Build
//!
//! ```text
//! rustup target add wasm32-unknown-unknown
//! cargo build --release --target wasm32-unknown-unknown
//! ```
//!
//! Artefact: `target/wasm32-unknown-unknown/release/grid_generator.wasm`
//!
//! # Host constraints this crate honours
//!
//! - **No imports.** The module must link with an empty `Linker`, so nothing here
//!   may use `std` I/O, threads, the wall clock, or OS entropy.
//! - **No panics across the boundary.** `panic = "abort"` is set for release, and
//!   every exported function returns an error code instead of unwinding.
//! - **Deterministic.** Output depends only on `(pixel data, band geometry)`, so a
//!   band rendered alone matches the same region rendered as part of a full image.

#![allow(dead_code)]

pub mod abi;
pub mod grid;
pub mod manifest;
pub mod params;

// Re-export the ABI entry points at the crate root. The wasm exports themselves
// come from `#[unsafe(no_mangle)]` in `abi.rs`; these re-exports exist so unit
// tests and the integration host test can call them without a long path.
pub use abi::{ABI_VERSION, pc_abi_version, pc_alloc, pc_filter, pc_manifest};
pub use manifest::{MANIFEST, PLUGIN_ID, PLUGIN_NAME, PLUGIN_VERSION};
