//! The outlines of the plain shapes, as exact path data.
//!
//! Pattern: Builder (path data from exact numbers) - every shape that has a line of its own writes it here in the same words
//! (`M`, `L`, `H`, `V`, `A`, `Z`), so one reader (the geometry adapter) serves every kind and no kind is matched over. Numbers
//! are summed exactly; a number that does not fit gives no outline (the drawing refuses it where it is made).

use fs_kernel_types::Decimal;

use crate::{Extent, PathBounds, PathData, Point, exact};

/// A path made from text we wrote ourselves: only the floors apply, the syntax is checked all the same.
fn data(text: &str) -> Option<PathData> {
    PathData::parse(text, &PathBounds::floor()).ok()
}

/// The frame as a rectangle, or (with `rhombus`) as the diamond that touches the middle of each side.
pub(crate) fn of_frame(origin: &Point, extent: &Extent, rhombus: bool) -> Option<PathData> {
    let (x, y) = (origin.x(), origin.y());
    let right = exact::sum(x, extent.width()).ok()?;
    let bottom = exact::sum(y, extent.height()).ok()?;
    if rhombus {
        let mid_x = exact::sum(x, &exact::half(extent.width()).ok()?).ok()?;
        let mid_y = exact::sum(y, &exact::half(extent.height()).ok()?).ok()?;
        return data(&format!(
            "M {mid_x} {y} L {right} {mid_y} L {mid_x} {bottom} L {x} {mid_y} Z"
        ));
    }
    data(&format!("M {x} {y} H {right} V {bottom} H {x} Z"))
}

/// An ellipse by its centre and radii: two half turns.
pub(crate) fn of_ellipse(center: &Point, radii: &Extent) -> Option<PathData> {
    let (cx, cy) = (center.x(), center.y());
    let (rx, ry) = (radii.width(), radii.height());
    let left = exact::difference(cx, rx).ok()?;
    let right = exact::sum(cx, rx).ok()?;
    data(&format!(
        "M {left} {cy} A {rx} {ry} 0 1 0 {right} {cy} A {rx} {ry} 0 1 0 {left} {cy} Z"
    ))
}

/// A straight line.
pub(crate) fn of_segment(from: &Point, to: &Point) -> Option<PathData> {
    data(&format!(
        "M {from_x} {from_y} L {to_x} {to_y}",
        from_x = from.x(),
        from_y = from.y(),
        to_x = to.x(),
        to_y = to.y()
    ))
}

/// The four numbers of a place and an extent.
pub(crate) fn frame_numbers(at: &Point, extent: &Extent) -> Vec<Decimal> {
    vec![*at.x(), *at.y(), *extent.width(), *extent.height()]
}
