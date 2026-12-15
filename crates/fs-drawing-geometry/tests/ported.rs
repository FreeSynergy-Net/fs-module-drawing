//! Behaviour cases of the legacy geometry tests, as cases of the engine over exact shapes.
//!
//! Moved from fs-draw c4ec0c13 (tag v0.0.2), as adapted cases: ``tests/coord_limits.rs``
//! `nothing_near_the_limits_freezes_vanishes_or_breaks_export` and `coordinates_beyond_1e15_are_refused_everywhere` (the box of a
//! path against the farthest coordinate), tests/floats.rs `floats_come_back_bit_for_bit_after_a_reload` (the digits of a box),
//! tests/limits.rs `arithmetic_that_leaves_float64_is_refused_not_stored` (a number the engine cannot hold is refused, never
//! stored) and tests/spatial.rs `bounds_of_a_rotated_element_cover_its_corners` (the box of the curved and slanted kinds covers
//! them; a shape has no angle here). Each dropped legacy test is named with its reason in the report of the move.
//!
//! Pattern: Specification (tests).

use fs_drawing_geometry::CraftGeometry;
use fs_drawing_module::{
    Diamond, DrawingLimits, DrawingProblem, Ellipse, Extent, Group, PathBounds, PathData, Point,
    Reach, Rect, ShapeGeometry, ShapeId, SharedShape, StyleName,
};
use proptest::prelude::*;
use std::sync::Arc;

fn id(n: &str) -> ShapeId {
    ShapeId::parse(n).unwrap()
}

fn style() -> StyleName {
    StyleName::parse("stroke.default").unwrap()
}

fn path(data: &str) -> SharedShape {
    Arc::new(fs_drawing_module::Path::new(
        id("p"),
        style(),
        PathData::parse(data, &PathBounds::floor()).unwrap(),
    ))
}

fn text(b: &fs_drawing_module::Bounds) -> String {
    format!("{b}")
}

#[test]
fn the_box_of_a_path_is_read_by_the_engine_and_checked_against_the_limit() {
    let limits = DrawingLimits::standard();
    let near = path("M 0 0 L 1000000000000000 -1000000000000000");
    limits.admit_geometry(&CraftGeometry, &[near]).unwrap();
    let far = path("M 0 0 C 10 10 20 20 1000000000000001 5");
    assert!(matches!(
        limits.admit_geometry(&CraftGeometry, &[far]),
        Err(DrawingProblem::CoordinateTooFar(_))
    ));
    let inside_a_group: SharedShape = Arc::new(Group::new(
        id("g"),
        None,
        vec![path("M 0 0 L -2000000000000000 1")],
    ));
    assert!(matches!(
        limits.admit_geometry(&CraftGeometry, &[inside_a_group]),
        Err(DrawingProblem::CoordinateTooFar(_))
    ));
}

proptest! {
    #[test]
    fn a_path_is_admitted_exactly_when_its_box_is_within_the_limit(
        x in -2_000_000_000_000_000i64..2_000_000_000_000_000,
        y in -2_000_000_000_000_000i64..2_000_000_000_000_000,
    ) {
        let shape = path(&format!("M 0 0 L {x} {y}"));
        let admitted = DrawingLimits::standard().admit_geometry(&CraftGeometry, &[shape]).is_ok();
        let limit = 1_000_000_000_000_000i64;
        prop_assert_eq!(admitted, x.abs() <= limit && y.abs() <= limit);
    }
}

#[test]
fn a_box_keeps_the_digits_of_the_numbers() {
    let rect = Rect::new(
        id("r"),
        style(),
        Point::read("0.1", "88.5").unwrap(),
        Extent::read("123456.789", "0.25").unwrap(),
    );
    let got = CraftGeometry.bounds(&rect).unwrap().unwrap();
    assert_eq!(text(&got), "0.1,88.5..123456.889,88.75");
}

#[test]
fn the_curved_and_slanted_kinds_have_boxes_that_cover_them() {
    let ellipse = Ellipse::new(
        id("e"),
        style(),
        Point::read("50", "40").unwrap(),
        Extent::read("20", "10").unwrap(),
    );
    let got = CraftGeometry.bounds(&ellipse).unwrap().unwrap();
    assert_eq!(text(&got), "30,30..70,50");
    let diamond = Diamond::new(
        id("d"),
        style(),
        Point::read("0", "0").unwrap(),
        Extent::read("100", "20").unwrap(),
    );
    assert_eq!(
        text(&CraftGeometry.bounds(&diamond).unwrap().unwrap()),
        "0,0..100,20"
    );
    // an empty group has no box and is never hit
    let empty = Group::new(id("g"), None, Vec::new());
    assert_eq!(CraftGeometry.bounds(&empty).unwrap(), None);
    let at = Point::read("1", "1").unwrap();
    assert!(
        !CraftGeometry
            .hits(&empty, &at, &Reach::read("5").unwrap())
            .unwrap()
    );
}

#[test]
fn the_largest_numbers_of_a_decimal_give_a_plain_answer_never_a_silent_zero() {
    let rect = Rect::new(
        id("r"),
        style(),
        Point::read("0", "0").unwrap(),
        Extent::read("10", "10").unwrap(),
    );
    // the farthest numbers a decimal holds still fit the engine; the answer is a plain yes or no, not a silent zero
    let far = Point::read("9223372036854775807", "0").unwrap();
    assert!(
        !CraftGeometry
            .hits(&rect, &far, &Reach::read("0").unwrap())
            .unwrap()
    );
    let near_zero = Point::read("0.000000001", "0.000000001").unwrap();
    assert!(
        CraftGeometry
            .hits(&rect, &near_zero, &Reach::read("0").unwrap())
            .unwrap()
    );
}
