//! Groups and their frames.
//!
//! A vertex with child vertices or connectors is a group whose members are its children in file order, to the model's depth. **A member is measured in its group's frame**:
//! its `PinX` is the distance from the group's left side to the member's centre, and its `PinY` the distance from the member's centre up to the group's bottom, in inches.
//!
//! **A turned group**: in draw.io a group's `rotation` does not turn its children, which are saved already turned, where the model's group transform does reach its
//! members. So a member is put where it was before the group's turn: its centre, as an offset from the group's centre on the page, is turned back by the group's `rotation`, and its own
//! `Angle` is −(its `rotation` − the group's). Both come from the group's own page rotation and not from a chain of them (the offset of a grandchild from its parent, turned back by the
//! parent's rotation, is where the parent's own frame holds it), so a group inside a turned group is measured the same way. A group's `flipH` and `flipV` give it no flip cell: its own
//! outline is mirrored instead, and its members are measured unflipped.
//!
//! **A collapsed container opens expanded**: its box is its `alternateBounds` and its children are shown, though draw.io hid them when it folded the container. The box moves
//! with the alternate bounds' corner, and the children with it.

use crate::geom::{PX_PER_IN, Pt, Rect};

/// What a member's frame needs of its group: its box on the page and its `rotation` in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Frame {
    pub(super) rect: Rect,
    pub(super) rotation: f64,
}

/// A point turned about the origin by `degrees` clockwise on the page (y down): the turn draw.io's `rotation` makes.
pub(super) fn turn(p: Pt, degrees: f64) -> Pt {
    if !degrees.is_finite() {
        return p;
    }
    // Exact for the quarter turns that real drawings make, where a sine of 10^-16 would put noise in every pin.
    let (sin, cos) = match degrees.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        d => d.to_radians().sin_cos(),
    };
    Pt { x: p.x * cos - p.y * sin, y: p.x * sin + p.y * cos }
}

/// The pin of a member in its group's frame, in inches: from the group's left side across, and from the group's bottom up, of the member's centre turned back by the
/// group's rotation about the group's centre. With a group that is not turned this is the centre's distance from the left side and the bottom's from the centre's y.
pub(super) fn member_pin(group: &Frame, member: &Rect) -> (f64, f64) {
    frame_point(group, member.centre())
}

/// A place of the page (px) in the frame of a group, in inches: from the group's left side across, and from its bottom up, the place turned back by the group's rotation about the
/// group's centre. A connector's ends and the places of its label are measured so.
pub(super) fn frame_point(group: &Frame, p: Pt) -> (f64, f64) {
    let gc = group.rect.centre();
    let back = turn(Pt { x: p.x - gc.x, y: p.y - gc.y }, -group.rotation);
    ((group.rect.width * 0.5 + back.x) / PX_PER_IN, (group.rect.height * 0.5 - back.y) / PX_PER_IN)
}

/// The pin of a shape that is on the page's own layer, in inches: the model's y grows up from the bottom of the page of height `page_height` inches, whose corner (the
/// first tile's) is `origin` in px.
pub(super) fn page_pin(origin: Pt, page_height: f64, member: &Rect) -> (f64, f64) {
    page_point(origin, page_height, member.centre())
}

/// A place of the page (px) as the model has it, in inches: the pin of a shape's centre, for any place.
pub(super) fn page_point(origin: Pt, page_height: f64, p: Pt) -> (f64, f64) {
    ((p.x - origin.x) / PX_PER_IN, page_height - (p.y - origin.y) / PX_PER_IN)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect { x, y, width, height }
    }

    #[test]
    fn a_member_is_measured_from_its_groups_left_side_and_bottom() {
        let group = Frame { rect: rect(100.0, 100.0, 200.0, 100.0), rotation: 0.0 };
        let (x, y) = member_pin(&group, &rect(120.0, 110.0, 40.0, 30.0));
        assert!((x - 0.4).abs() < 1e-9 && (y - 0.75).abs() < 1e-9, "{x} {y}");
    }

    #[test]
    fn a_member_of_a_turned_group_is_turned_back_about_the_groups_centre() {
        let group = Frame { rect: rect(100.0, 100.0, 200.0, 100.0), rotation: 90.0 };
        // A member 30 px right of and 5 px above the centre (200, 150) on the page: turned back a quarter anticlockwise it is 5 px left of and 30 px above the centre.
        let (x, y) = member_pin(&group, &rect(220.0, 135.0, 20.0, 20.0));
        assert!((x - 0.95).abs() < 1e-9 && (y - 0.8).abs() < 1e-9, "{x} {y}");
    }

    #[test]
    fn a_turn_and_the_turn_back_are_the_identity_and_the_quarters_are_exact() {
        let p = Pt { x: 13.0, y: -7.0 };
        for degrees in [0.0, 30.0, 90.0, 180.0, 270.0, 450.0, -90.0, 1234.5] {
            let there = turn(p, degrees);
            let back = turn(there, -degrees);
            assert!((back.x - p.x).abs() < 1e-9 && (back.y - p.y).abs() < 1e-9, "{degrees}");
        }
        assert_eq!(turn(Pt { x: 30.0, y: -5.0 }, -90.0), Pt { x: -5.0, y: -30.0 });
        assert_eq!(turn(p, f64::NAN), p);
    }

    #[test]
    fn a_page_pin_flips_y_against_the_pages_height() {
        let (x, y) = page_pin(Pt { x: -850.0, y: 0.0 }, 22.0, &rect(100.0, 200.0, 120.0, 60.0));
        assert!((x - 10.1).abs() < 1e-9 && (y - 19.7).abs() < 1e-9);
    }
}
