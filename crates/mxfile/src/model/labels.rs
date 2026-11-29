//! Where a label of a connector is (the design's §1.6): a share of the way along the connector's route and a
//! distance to the left of its direction, then an offset in px.
//!
//! `x` runs from -1 at the connector's start to 1 at its end, with 0 at the middle of the way, so the label is at the fraction (`x` + 1) / 2 of the route's length, **rounded to a whole px**
//! (draw.io's own rounding); `y` is the distance from the route in px, along the normal (dy, -dx) over the segment's length where (dx, dy) is the segment's direction on the page, so a
//! positive `y` is to the **left of the way** (above a line drawn left to right, since the page's y is down). The offset is added on the page after.
//!
//! **The route is walked once** for all the labels of a connector: [`Way::new`] sums its lengths, and each label finds its segment by a binary search of those sums, so that a connector of
//! ten thousand points and two thousand labels is twelve thousand steps and a few thousand more, and not twenty million.

use crate::geom::Pt;

/// A route measured: its points and how far along the way each is.
pub(super) struct Way<'a> {
    points: &'a [Pt],
    /// `along[i]` is the length of the way from the first point to point `i`.
    along: Vec<f64>,
    /// The direction (a unit vector) of the first segment that has a length: where a label at the very start looks.
    start: Option<(f64, f64)>,
}

impl<'a> Way<'a> {
    /// Measures a route of `points`: one pass.
    pub(super) fn new(points: &'a [Pt]) -> Way<'a> {
        let mut along = Vec::with_capacity(points.len());
        let mut sum = 0.0f64;
        let mut start = None;
        for (i, p) in points.iter().enumerate() {
            if let Some(prev) = i.checked_sub(1).and_then(|k| points.get(k)) {
                let len = (p.x - prev.x).hypot(p.y - prev.y);
                if start.is_none() && len > 0.0 {
                    start = Some(((p.x - prev.x) / len, (p.y - prev.y) / len));
                }
                sum += len;
            }
            along.push(sum);
        }
        Way { points, along, start }
    }

    /// The length of the whole way.
    pub(super) fn length(&self) -> f64 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// The place of a label with the anchor `x` (-1 to 1; 0.5 for a number that is none), `y` px to the left of the way and `offset` px added on the page. `whole_px` rounds the distance
    /// along to a whole px as draw.io does; a label that is tied to the path by formula is not rounded, since the formula is not (and its cached value is then the evaluator's).
    pub(super) fn place(&self, x: f64, y: f64, offset: Pt, whole_px: bool) -> Pt {
        let t = crate::geom::anchor_t(x);
        let total = self.length();
        let along = t * total;
        let s = if whole_px { along.round() } else { along }.clamp(0.0, total.max(0.0));
        let (at, dir) = self.at(s);
        let y = if y.is_finite() { y } else { 0.0 };
        // The normal (dy, -dx), a unit vector, scaled by y: to the left of the way on a page whose y is down.
        let (nx, ny) = dir.map_or((0.0, 0.0), |(dx, dy)| (dy, -dx));
        Pt { x: at.x + nx * y + offset.x, y: at.y + ny * y + offset.y }
    }

    /// The point `s` along the way and the direction it is going there.
    fn at(&self, s: f64) -> (Pt, Option<(f64, f64)>) {
        let Some(first) = self.points.first() else { return (Pt::default(), None) };
        if self.points.len() < 2 || s <= 0.0 {
            return (*first, self.start);
        }
        // The first point whose sum reaches `s`: the segment before it holds the place, and has a length, since the sum grew to reach `s`.
        let i = self.along.partition_point(|a| *a < s).max(1);
        let (Some(a), Some(b), Some(end), Some(begin)) = (self.points.get(i - 1), self.points.get(i), self.along.get(i), self.along.get(i - 1))
        else {
            return (self.points.last().copied().unwrap_or(*first), None);
        };
        let len = end - begin;
        if len <= 0.0 {
            return (*a, self.start);
        }
        let f = ((s - begin) / len).clamp(0.0, 1.0);
        (Pt { x: a.x + (b.x - a.x) * f, y: a.y + (b.y - a.y) * f }, Some(((b.x - a.x) / len, (b.y - a.y) / len)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: f64, y: f64) -> Pt {
        Pt { x, y }
    }

    fn near(a: Pt, b: Pt) -> bool {
        (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
    }

    #[test]
    fn a_label_is_a_share_along_the_way_and_a_distance_to_the_left_of_it() {
        let line = [pt(0.0, 0.0), pt(200.0, 0.0)];
        let way = Way::new(&line);
        assert!(near(way.place(-0.5, 10.0, pt(0.0, 0.0), true), pt(50.0, -10.0)), "a quarter along, above the line");
        assert!(near(way.place(0.0, 10.0, pt(0.0, 0.0), true), pt(100.0, -10.0)));
        let back = [pt(200.0, 0.0), pt(0.0, 0.0)];
        assert!(near(Way::new(&back).place(-0.5, 10.0, pt(0.0, 0.0), true), pt(150.0, 10.0)), "drawn the other way it is below");
        assert!(near(way.place(1.0, 0.0, pt(3.0, -4.0), true), pt(203.0, -4.0)), "the offset is added on the page");
    }

    #[test]
    fn the_distance_along_is_a_whole_px_for_draw_io_and_not_for_a_label_tied_by_formula() {
        let line = [pt(0.0, 0.0), pt(223.6, 0.0)];
        let way = Way::new(&line);
        assert!(near(way.place(0.0, 0.0, pt(0.0, 0.0), true), pt(112.0, 0.0)), "111.8 is 112");
        assert!(near(way.place(0.0, 0.0, pt(0.0, 0.0), false), pt(111.8, 0.0)));
    }

    #[test]
    fn a_label_on_a_bent_route_is_on_the_segment_that_holds_its_distance() {
        let bent = [pt(0.0, 0.0), pt(100.0, 0.0), pt(100.0, 100.0)];
        let way = Way::new(&bent);
        assert!((way.length() - 200.0).abs() < 1e-9);
        // 150 along: 50 down the second segment, going down (dx 0, dy 1): the normal (dy, -dx) is (1, 0), to the right on the page.
        assert!(near(way.place(0.5, 5.0, pt(0.0, 0.0), true), pt(105.0, 50.0)));
        assert!(near(way.place(0.5, 0.0, pt(0.0, 0.0), true), pt(100.0, 50.0)));
        // 100 along is the corner, which belongs to the segment that ends there, going right: the left of the way is up.
        assert!(near(way.place(0.0, 5.0, pt(0.0, 0.0), true), pt(100.0, -5.0)));
    }

    #[test]
    fn a_route_of_no_length_or_no_points_puts_the_label_at_its_start_and_nothing_is_a_number() {
        let dot = [pt(5.0, 6.0), pt(5.0, 6.0)];
        assert!(near(Way::new(&dot).place(0.3, 9.0, pt(1.0, 1.0), true), pt(6.0, 7.0)));
        assert!(near(Way::new(&[]).place(0.3, 9.0, pt(1.0, 1.0), true), pt(1.0, 1.0)));
        let line = [pt(0.0, 0.0), pt(10.0, 0.0)];
        let way = Way::new(&line);
        assert!(near(way.place(f64::NAN, f64::NAN, pt(0.0, 0.0), true), pt(5.0, 0.0)), "x that is no number is the middle, y no distance");
        assert!(near(way.place(-9.0, 0.0, pt(0.0, 0.0), true), pt(0.0, 0.0)), "past the start");
        assert!(near(way.place(9.0, 0.0, pt(0.0, 0.0), true), pt(10.0, 0.0)), "past the end");
    }
}
