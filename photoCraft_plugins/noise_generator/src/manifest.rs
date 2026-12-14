//! PhotoCraft plug-in manifest (ABI v1).
//!
//! Agent: Auto — `area: canvas` so transparent pixels are filled like a generator.

/// Reverse-DNS plug-in id.
pub const PLUGIN_ID: &str = "org.artcraft.noise_generator";

/// Menu label.
pub const PLUGIN_NAME: &str = "Noise Generator";

/// Version reported in the manifest.
pub const PLUGIN_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Manifest JSON the host parses at install.
pub const MANIFEST: &str = r#"{
  "id": "org.artcraft.noise_generator",
  "name": "Noise Generator",
  "version": "0.1.0",
  "kind": "filter",
  "author": "ArtCraft Plugins",
  "description": "Seeded value-noise / fBm fill. Simple, band-safe, deterministic.",
  "params": {
    "seed":    {"type": "int",    "min": 0, "max": 2147483647, "default": 42},
    "scale":   {"type": "number", "min": 1, "max": 256, "default": 32, "unit": "px"},
    "octaves": {"type": "int",    "min": 1, "max": 8,   "default": 4},
    "amount":  {"type": "number", "min": 0, "max": 100, "default": 100},
    "mono":    {"type": "bool",   "default": true}
  },
  "overlap": 0,
  "area": "canvas"
}"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_is_valid_json() {
        let v: serde_json::Value = serde_json::from_str(MANIFEST).expect("json");
        assert_eq!(v["id"], PLUGIN_ID);
        assert_eq!(v["name"], PLUGIN_NAME);
        assert_eq!(v["kind"], "filter");
        assert_eq!(v["area"], "canvas");
        assert_eq!(v["params"]["scale"]["unit"], "px");
    }
}
