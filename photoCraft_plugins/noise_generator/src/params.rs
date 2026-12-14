//! Plug-in parameter bounds and lightweight JSON extraction.
//!
//! Agent: Auto — host already validates types; this layer clamps and fills defaults
//! so a missing key never traps across the wasm boundary.

/// Seed range and default.
pub const SEED_MIN: i32 = 0;
pub const SEED_MAX: i32 = 2_147_483_647;
pub const SEED_DEFAULT: i32 = 42;

/// Noise wavelength in document pixels (`unit: px`).
pub const SCALE_MIN: i32 = 1;
pub const SCALE_MAX: i32 = 256;
pub const SCALE_DEFAULT: i32 = 32;

pub const OCTAVES_MIN: i32 = 1;
pub const OCTAVES_MAX: i32 = 8;
pub const OCTAVES_DEFAULT: i32 = 4;

/// Blend of noise over the original colour (0 = leave, 100 = replace).
pub const AMOUNT_MIN: i32 = 0;
pub const AMOUNT_MAX: i32 = 100;
pub const AMOUNT_DEFAULT: i32 = 100;

/// Validated run parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseParams {
    pub seed: u32,
    pub scale: f32,
    pub octaves: u32,
    pub amount: f32,
    pub mono: bool,
}

impl NoiseParams {
    /// Defaults used when the host omits keys.
    pub fn defaults() -> Self {
        Self {
            seed: SEED_DEFAULT as u32,
            scale: SCALE_DEFAULT as f32,
            octaves: OCTAVES_DEFAULT as u32,
            amount: AMOUNT_DEFAULT as f32 / 100.0,
            mono: true,
        }
    }

    /// Parses user params from the host JSON (ignores `_image`).
    pub fn from_json(json: &str) -> Self {
        let mut out = Self::defaults();

        if let Some(v) = extract_int(json, "seed") {
            out.seed = v.clamp(SEED_MIN as i64, SEED_MAX as i64) as u32;
        }
        if let Some(v) = extract_number(json, "scale") {
            out.scale = v.clamp(SCALE_MIN as f32, SCALE_MAX as f32);
        }
        if let Some(v) = extract_int(json, "octaves") {
            out.octaves = v.clamp(OCTAVES_MIN as i64, OCTAVES_MAX as i64) as u32;
        }
        if let Some(v) = extract_number(json, "amount") {
            out.amount = v.clamp(AMOUNT_MIN as f32, AMOUNT_MAX as f32) / 100.0;
        }
        if let Some(v) = extract_bool(json, "mono") {
            out.mono = v;
        }

        out
    }
}

/// Band geometry from the host `_image` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BandGeometry {
    pub x: u32,
    pub y: u32,
    pub canvas_width: u32,
    pub canvas_height: u32,
}

impl BandGeometry {
    pub fn parse(params: &str) -> Option<Self> {
        let image = extract_object(params, "_image")?;
        Some(Self {
            x: extract_int(image, "x")?.max(0) as u32,
            y: extract_int(image, "y")?.max(0) as u32,
            canvas_width: extract_int(image, "canvasWidth")?.max(1) as u32,
            canvas_height: extract_int(image, "canvasHeight")?.max(1) as u32,
        })
    }
}

fn extract_object<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)?;
    let after = &json[start + needle.len()..];
    let open = after.find('{')?;
    let body = &after[open + 1..];
    let close = body.find('}')?;
    Some(&body[..close])
}

fn extract_int(json: &str, key: &str) -> Option<i64> {
    let rest = value_after_key(json, key)?;
    let mut end = 0;
    let bytes = rest.as_bytes();
    if end < bytes.len() && (bytes[end] == b'-' || bytes[end] == b'+') {
        end += 1;
    }
    let digits_start = end;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end == digits_start {
        return None;
    }
    rest[..end].parse::<i64>().ok()
}

fn extract_number(json: &str, key: &str) -> Option<f32> {
    let rest = value_after_key(json, key)?;
    let mut end = 0;
    let bytes = rest.as_bytes();
    if end < bytes.len() && (bytes[end] == b'-' || bytes[end] == b'+') {
        end += 1;
    }
    let start = end;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end < bytes.len() && bytes[end] == b'.' {
        end += 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
    }
    if end == start {
        return None;
    }
    rest[..end].parse::<f32>().ok()
}

fn extract_bool(json: &str, key: &str) -> Option<bool> {
    let rest = value_after_key(json, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn value_after_key<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)?;
    let after = &json[start + needle.len()..];
    let colon = after.find(':')?;
    Some(after[colon + 1..].trim_start())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_when_empty() {
        let p = NoiseParams::from_json("{}");
        assert_eq!(p.seed, SEED_DEFAULT as u32);
        assert_eq!(p.octaves, OCTAVES_DEFAULT as u32);
        assert!(p.mono);
    }

    #[test]
    fn parses_and_clamps() {
        let p = NoiseParams::from_json(
            r#"{"seed": 7, "scale": 16.5, "octaves": 99, "amount": 50, "mono": false}"#,
        );
        assert_eq!(p.seed, 7);
        assert_eq!(p.scale, 16.5);
        assert_eq!(p.octaves, 8);
        assert!((p.amount - 0.5).abs() < 1e-5);
        assert!(!p.mono);
    }

    #[test]
    fn geometry_from_host_payload() {
        let json = r#"{"seed": 1,
            "_image": {"x": 0, "y": 128, "width": 8, "height": 8, "overlap": 0,
                       "canvasWidth": 512, "canvasHeight": 256,
                       "mode": "rgb", "depth": 8, "alpha": true, "channels": 4}}"#;
        let g = BandGeometry::parse(json).expect("geometry");
        assert_eq!(g.y, 128);
        assert_eq!(g.canvas_width, 512);
        assert_eq!(g.canvas_height, 256);
    }
}
