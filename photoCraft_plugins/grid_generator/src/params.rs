//! Band geometry extraction from the host params payload.
//!
//! Agent: Auto — minimal, allocation-free JSON scanning. The host validates and
//! types the parameter object before calling us, so this layer only has to pull
//! four integers out of the `_image` block and fill in sane defaults.
//!
//! # Why hand-rolled instead of `serde_json`?
//!
//! The plug-in is compiled to `wasm32-unknown-unknown` with `opt-level = "s"` and
//! `panic = "abort"`. Pulling in a full JSON deserializer would grow the artefact
//! substantially for four integer lookups. These helpers therefore scan the text
//! directly and return `None` on anything unexpected — no panics, no allocation
//! beyond the small temporary `"key"` needles.
//!
//! # What the host sends
//!
//! The host appends an `_image` object describing which slice of the canvas this
//! call covers:
//!
//! ```json
//! {
//!   "gridSize": 10,
//!   "_image": {
//!     "x": 0, "y": 120, "width": 512, "height": 40, "overlap": 0,
//!     "canvasWidth": 512, "canvasHeight": 800,
//!     "mode": "rgb", "depth": 8, "alpha": true, "channels": 4
//!   }
//! }
//! ```
//!
//! Only `x`, `y`, `canvasWidth` and `canvasHeight` are read here; the rest is
//! validated by the host and passed to `pc_filter` as separate arguments.

/// The slice of the canvas the host wants rendered on this call.
///
/// All values are in document pixels. `x`/`y` are the top-left corner of the
/// band inside the full image, which is what makes the grid continuous across
/// band boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BandGeometry {
    /// Left edge of this band in document coordinates.
    pub x: u32,
    /// Top edge of this band in document coordinates.
    pub y: u32,
    /// Full image width, used for future canvas-aware modes (e.g. margin grids).
    pub canvas_width: u32,
    /// Full image height, same purpose as `canvas_width`.
    pub canvas_height: u32,
}

impl BandGeometry {
    /// Parses the `_image` block out of the raw params JSON.
    ///
    /// Returns `None` when the block or any required key is missing, which the
    /// ABI maps to `ERR_GEOMETRY`. Negative values are clamped to 0 (a band can
    /// never start left of / above the canvas) and canvas dimensions to at least
    /// 1 so downstream divisions stay safe.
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

/// Returns the flat text inside the first `{ ... }` that follows `"key"`.
///
/// This is deliberately shallow: it finds the first `{` after the key and the
/// next `}` after that. It is sufficient for the host's flat `_image` object and
/// avoids a nesting-aware parser.
fn extract_object<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)?;
    let after = &json[start + needle.len()..];
    let open = after.find('{')?;
    let body = &after[open + 1..];
    let close = body.find('}')?;
    Some(&body[..close])
}

/// Reads an integer value for `key`, accepting an optional leading sign.
///
/// Returns `None` when the key is absent or the value does not start with digits,
/// so a malformed payload is reported rather than silently defaulted.
fn extract_int(json: &str, key: &str) -> Option<i64> {
    let rest = value_after_key(json, key)?;
    let mut end = 0;
    let bytes = rest.as_bytes();
    // Optional sign, then one or more ASCII digits.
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

/// Returns the text immediately after `"key":`, with leading whitespace removed.
///
/// This is the shared scanning primitive used by every extractor: find the quoted
/// key, find the following colon, and hand back whatever comes next.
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

    /// A realistic host payload yields the band origin and canvas size.
    #[test]
    fn geometry_from_host_payload() {
        let json = r#"{"_image": {"x": 4, "y": 12, "width": 8, "height": 8, "overlap": 0,
                       "canvasWidth": 512, "canvasHeight": 256,
                       "mode": "rgb", "depth": 8, "alpha": true, "channels": 4}}"#;
        let g = BandGeometry::parse(json).expect("geometry");
        assert_eq!(g.x, 4);
        assert_eq!(g.y, 12);
        assert_eq!(g.canvas_width, 512);
        assert_eq!(g.canvas_height, 256);
    }

    /// Without the `_image` block the ABI must report a geometry error instead of
    /// guessing, so the host can fail the band loudly.
    #[test]
    fn missing_image_block_is_none() {
        assert!(BandGeometry::parse(r#"{"gridSize": 10}"#).is_none());
    }

    /// Negative origins are clamped and zero canvas sizes are lifted to 1, which
    /// keeps later maths safe without rejecting the band outright.
    #[test]
    fn out_of_range_values_are_clamped() {
        let json = r#"{"_image": {"x": -5, "y": -1, "canvasWidth": 0, "canvasHeight": 0}}"#;
        let g = BandGeometry::parse(json).expect("geometry");
        assert_eq!(g.x, 0);
        assert_eq!(g.y, 0);
        assert_eq!(g.canvas_width, 1);
        assert_eq!(g.canvas_height, 1);
    }
}
