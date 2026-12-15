//! Tests of path data: arc flags, the three bounds and the floors.
//!
//! Pattern: Table-driven tests - one case per bound, hostile input at the limit.

use super::*;
use crate::path_data::bounds::{FLOOR_PATH_COMMANDS, FLOOR_PATH_LENGTH, FLOOR_PATH_POINTS};

fn bounds(longest: usize, commands: usize, points: usize) -> PathBounds {
    PathBounds::new(longest, commands, points).expect("within the floors")
}

#[test]
fn compact_arc_flags_are_single_characters() {
    // SVG 2: the two flags of an arc are one character each and need no separator: `a1 1 0 00.5.5` is rx ry rot 0 0 x y.
    let data =
        PathData::parse("M 0 0 a1 1 0 00.5.5", &PathBounds::floor()).expect("a compact arc reads");
    assert_eq!(data.commands(), 2);
    assert!(
        PathData::parse(
            "M 0 0 a1 1 0 0 0 0.5 0.5 a1 1 0 11 2 2",
            &PathBounds::floor()
        )
        .is_ok()
    );
    assert!(
        PathData::parse("M 0 0 a1 1 0 2 0 1 1", &PathBounds::floor()).is_err(),
        "a flag is 0 or 1"
    );
}

#[test]
fn the_length_is_bounded_and_at_the_limit_is_accepted() {
    let at = "M 1 2 L 3 4"; // 11 characters
    assert!(PathData::parse(at, &bounds(11, 10, 10)).is_ok());
    assert!(PathData::parse(at, &bounds(10, 10, 10)).is_err());
    let huge = format!("M 0 0 {}", "L 1 1 ".repeat(FLOOR_PATH_LENGTH));
    assert!(PathData::parse(&huge, &PathBounds::floor()).is_err());
}

#[test]
fn the_commands_are_bounded() {
    let three = "M 0 0 L 1 1 Z";
    assert!(PathData::parse(three, &bounds(100, 3, 100)).is_ok());
    let refused = PathData::parse(three, &bounds(100, 2, 100));
    assert!(matches!(refused, Err(DrawingProblem::PathBad(why)) if why.contains("commands")));
    let many = format!("M 0 0 {}", "Z ".repeat(FLOOR_PATH_COMMANDS));
    assert!(
        PathData::parse(&many, &PathBounds::floor()).is_err(),
        "a hostile run of Z"
    );
}

#[test]
fn the_points_are_bounded_counting_every_group() {
    // M 1 point, C 3 points, a second group of C 3 more: 7.
    let path = "M 0 0 C 1 1 2 2 3 3 4 4 5 5 6 6";
    assert!(PathData::parse(path, &bounds(100, 10, 7)).is_ok());
    let refused = PathData::parse(path, &bounds(100, 10, 6));
    assert!(matches!(refused, Err(DrawingProblem::PathBad(why)) if why.contains("points")));
    // implicit repeats of one command count too, with few commands.
    let repeats = format!("M 0 0 L {}", "1 1 ".repeat(FLOOR_PATH_POINTS));
    assert!(PathData::parse(&repeats, &PathBounds::floor()).is_err());
}

#[test]
fn a_value_above_a_floor_is_refused_and_the_floor_itself_is_taken() {
    assert!(PathBounds::new(FLOOR_PATH_LENGTH, FLOOR_PATH_COMMANDS, FLOOR_PATH_POINTS).is_ok());
    for (l, c, p) in [
        (FLOOR_PATH_LENGTH + 1, 1, 1),
        (1, FLOOR_PATH_COMMANDS + 1, 1),
        (1, 1, FLOOR_PATH_POINTS + 1),
        (0, 1, 1),
    ] {
        assert!(
            matches!(
                PathBounds::new(l, c, p),
                Err(DrawingProblem::LimitAboveFloor(_))
            ),
            "{l} {c} {p}"
        );
    }
    // Mutant guard: the floors are the agreed ceilings; raising one must be a visible, deliberate change.
    assert_eq!(
        (FLOOR_PATH_LENGTH, FLOOR_PATH_COMMANDS, FLOOR_PATH_POINTS),
        (65_536, 16_384, 32_768)
    );
}
