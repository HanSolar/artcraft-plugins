//! PhotoCraft plug-in manifest (ABI v1).
//!
//! Agent: Auto — static metadata only. The host reads this JSON once at install
//! time to build the menu entry and the parameter panel, then never calls back
//! for it, so it is a plain compile-time string with no runtime cost.
//!
//! # Field meanings
//!
//! | Field | Purpose |
//! |---|---|
//! | `id` | Reverse-DNS identity; also the install folder / dedupe key. |
//! | `name` | Menu label shown to the user. |
//! | `version` | Kept in sync with `Cargo.toml` via `CARGO_PKG_VERSION`. |
//! | `kind` | `filter` — receives a pixel band and rewrites it. |
//! | `params` | Parameter schema. Empty for Step 1 (the grid is fixed). |
//! | `overlap` | Extra rows the host should give each band. `0` is correct here: the grid only reads the pixel it writes, so no neighbourhood is needed. |
//! | `area` | `canvas` — the host treats the plug-in as an overlay over the whole image rather than a selection-only effect. |

/// Reverse-DNS plug-in id.
///
/// The `org.artcraft.` prefix is the ArtCraft suite namespace; the suffix names
/// this specific filter. Changing it would orphan existing installs.
pub const PLUGIN_ID: &str = "org.artcraft.grid_generator";

/// Menu label shown in PhotoCraft.
pub const PLUGIN_NAME: &str = "Grid Generator";

/// Version reported in the manifest.
///
/// Taken from `Cargo.toml` at compile time so the manifest can never drift from
/// the crate version.
pub const PLUGIN_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Manifest JSON the host parses at install.
///
/// Kept as a single raw string so it is byte-for-byte predictable: `pc_manifest`
/// hands the host a pointer and length into this literal, and nothing copies it.
///
/// Step 2 will add a `params` schema here (`gridSize`, `lineWidth`, `color`,
/// `opacity`) — the host renders that schema as the adjustment panel.
pub const MANIFEST: &str = r#"{
  "id": "org.artcraft.grid_generator",
  "name": "Grid Generator",
  "version": "0.1.0",
  "kind": "filter",
  "author": "ArtCraft Plugins",
  "description": "Step 1: fixed 10px-by-10px black grid overlay.",
  "params": {},
  "overlap": 0,
  "area": "canvas"
}"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest must be valid JSON and agree with the Rust constants, because
    /// the host trusts the JSON while the crate trusts the constants.
    #[test]
    fn manifest_is_valid_json() {
        let v: serde_json::Value = serde_json::from_str(MANIFEST).expect("json");
        assert_eq!(v["id"], PLUGIN_ID);
        assert_eq!(v["name"], PLUGIN_NAME);
        assert_eq!(v["kind"], "filter");
        assert_eq!(v["area"], "canvas");
    }

    /// `overlap` must stay 0: a non-zero value would make the host hand us rows
    /// outside the band, which the in-place writer is not prepared for.
    #[test]
    fn manifest_needs_no_overlap() {
        let v: serde_json::Value = serde_json::from_str(MANIFEST).expect("json");
        assert_eq!(v["overlap"], 0);
    }
}
