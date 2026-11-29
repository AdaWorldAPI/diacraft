//! The Shapes window's measures, in points.
//!
//! **Two columns.** At 125% display scaling (1.25 pixels to a point) the pane is not the 100% pane scaled by 1.25: its width is 328 px and not
//! 322.5, and the stack of stencil titles stays about 120 physical pixels tall, so it is 96 points there and not 120. At 100% and at every other
//! scale the 100% numbers are used, in points (only the two scales were seen).

/// The measures of the pane at one scale, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    /// From the window's left edge to the pane's.
    pub left: f32,
    /// The pane's starting width.
    pub width: f32,
    /// The search box; its width follows the pane's, with the same gap at each side.
    pub search: (f32, f32),
    /// From one stencil title row to the next.
    pub title_pitch: f32,
    /// The height the title list starts with.
    pub titles: f32,
    /// The minimised strip's width, from the window's left edge.
    pub strip: f32,
    /// The size of the heading's type, whose ink is about 21 px at 100% and 26 px at 125%.
    pub heading: f32,
}

/// The scale the second column is for.
const SCALE_125: f32 = 1.25;

const AT_100: Metrics = Metrics { left: 3.0, width: 258.0, search: (245.0, 26.0), title_pitch: 24.0, titles: 120.0, strip: 55.0, heading: 22.0 };

const AT_125: Metrics = Metrics { left: 3.2, width: 262.4, search: (252.0, 25.6), title_pitch: 24.0, titles: 96.0, strip: 53.6, heading: 22.0 };

/// The measures for a window of `ppp` pixels to a point.
pub fn at(ppp: f32) -> Metrics {
    if (ppp - SCALE_125).abs() < 0.01 { AT_125 } else { AT_100 }
}

/// The narrowest the pane is made: one column of tiles.
pub const MIN_WIDTH: f32 = 120.0;
/// The widest the pane is made, at least the 554 points the reference's pane was seen to reach.
pub const MAX_WIDTH: f32 = 560.0;

impl Metrics {
    /// The pane's starting width in a window `screen` points wide: the measured width, and less only where it would take more than a third of a
    /// narrow window.
    pub fn starting_width(&self, screen: f32) -> f32 {
        self.width.min(screen * 0.34).max(MIN_WIDTH)
    }

    /// The widest the pane is made in a window `screen` points wide: a third of it, or what leaves 600 points beside it where that is more, and
    /// never more than [`MAX_WIDTH`]. A window 1,160 points wide or more lets it reach that; a narrow window keeps most of itself for the drawing.
    pub fn widest(screen: f32) -> f32 {
        (screen * 0.34).max(screen - 600.0).clamp(MIN_WIDTH, MAX_WIDTH)
    }

    /// The gap at each side of the search box.
    pub fn search_inset(&self) -> f32 {
        ((self.width - self.search.0) / 2.0).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn the_pane_has_the_spec_numbers_at_each_scale() {
        let (one, quarter) = (at(1.0), at(1.25));
        assert_eq!((one.left, one.width, one.titles, one.strip), (3.0, 258.0, 120.0, 55.0));
        // 4, 328 and 67 pixels, and the title area still 120 pixels.
        assert!((quarter.left * 1.25 - 4.0).abs() < 1.0e-4 && (quarter.width * 1.25 - 328.0).abs() < 1.0e-4);
        assert!((quarter.strip * 1.25 - 67.0).abs() < 1.0e-4 && (quarter.titles * 1.25 - 120.0).abs() < 1.0e-4);
        assert!((quarter.search.0 * 1.25 - 315.0).abs() < 1.0e-4 && (quarter.search.1 * 1.25 - 32.0).abs() < 1.0e-4);
        // Every other scale keeps the 100% numbers.
        for ppp in [0.75, 1.5, 1.75, 2.0] {
            assert_eq!(at(ppp), one, "{ppp}");
        }
    }

    #[test]
    fn a_narrow_window_narrows_the_pane_and_a_wide_one_lets_it_reach_554_points() {
        let one = at(1.0);
        assert_eq!(one.starting_width(1280.0), 258.0);
        assert_eq!(one.starting_width(900.0), 258.0);
        assert!(one.starting_width(480.0) < 258.0);
        assert_eq!(one.starting_width(200.0), MIN_WIDTH);
        assert!(Metrics::widest(1280.0) >= 554.0 && Metrics::widest(1160.0) == MAX_WIDTH);
        assert!((Metrics::widest(480.0) - 163.2).abs() < 1.0e-3);
        assert!((Metrics::widest(900.0) - 306.0).abs() < 1.0e-3);
        assert_eq!(Metrics::widest(100.0), MIN_WIDTH);
        assert_eq!(Metrics::widest(4000.0), MAX_WIDTH);
        assert!(one.search_inset() > 6.0 && at(1.25).search_inset() > 5.0);
    }
}
