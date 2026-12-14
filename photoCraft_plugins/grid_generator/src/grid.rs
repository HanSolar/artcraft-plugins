//! Grid geometry — the "is this pixel on a grid line?" rule.
//!
//! Agent: Auto — pure functions only; no buffers, no host state. Keeping the rule
//! in its own module means Step 2 (adjustable spacing / line width) can change one
//! constant and one predicate without touching the ABI layer.
//!
//! # Why document coordinates, not band coordinates?
//!
//! PhotoCraft renders an image in horizontal *bands*, handing the plug-in a slice
//! of rows at a time. A band's local `(col, row)` is therefore relative to the band,
//! not to the image. If the grid were computed from band-local coordinates, two
//! adjacent bands would both draw a line at their own local row 0 and the grid
//! would restart every band. [`is_grid_line`] is instead called with the *global*
//! document coordinate (`_image.x + col`, `_image.y + row`), so the pattern is
//! continuous across the whole canvas.

/// Width and height of one grid cell, in document pixels.
///
/// Step 1 uses a fixed 10 px cell. Step 2 replaces this constant with a
/// host-supplied `gridSize` parameter parsed in [`crate::params`].
pub const GRID_STEP_PX: u32 = 10;

/// Returns `true` when the document pixel `(x, y)` sits on a grid line.
///
/// A pixel counts as a grid line when it is a multiple of [`GRID_STEP_PX`] on
/// *either* axis. This single predicate produces both the horizontal and the
/// vertical rules of the grid:
///
/// - `x % 10 == 0` → a vertical line (column of the grid).
/// - `y % 10 == 0` → a horizontal line (row of the grid).
///
/// Coordinates are document-space, so the top-left pixel of the image `(0, 0)`
/// is always a grid intersection and the pattern stays aligned across bands.
///
/// # Examples
///
/// ```
/// # use grid_generator::grid::is_grid_line;
/// assert!(is_grid_line(0, 7));    // x = 0 is a vertical line
/// assert!(is_grid_line(9, 10));   // y = 10 is a horizontal line
/// assert!(!is_grid_line(7, 9));   // off-grid on both axes
/// ```
#[inline]
pub fn is_grid_line(x: u32, y: u32) -> bool {
    x.is_multiple_of(GRID_STEP_PX) || y.is_multiple_of(GRID_STEP_PX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line is produced by a multiple on either axis, including the origin.
    #[test]
    fn grid_lines_match_step() {
        assert!(is_grid_line(0, 7));
        assert!(is_grid_line(9, 10));
        assert!(is_grid_line(30, 99));
        assert!(!is_grid_line(7, 9));
    }

    /// The pattern must repeat exactly every [`GRID_STEP_PX`] pixels so that a
    /// band starting at any multiple of the step reproduces the same lines as the
    /// full image would.
    #[test]
    fn pattern_repeats_every_step() {
        for offset in 0..(GRID_STEP_PX * 3) {
            assert_eq!(
                is_grid_line(offset, 1),
                is_grid_line(offset + GRID_STEP_PX, 1),
                "vertical pattern broke at x = {offset}"
            );
            assert_eq!(
                is_grid_line(1, offset),
                is_grid_line(1, offset + GRID_STEP_PX),
                "horizontal pattern broke at y = {offset}"
            );
        }
    }
}
