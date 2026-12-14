//! The kind Drawing, the shape values and the checks at the edge.
//!
//! Pattern: Specification (tests) - what a value refuses is checked where it is made.

use fs_drawing_module::{
    CanvasSize, DrawingCommands, DrawingKind, DrawingProblem, Extent, PathData, Point, ShapeId,
    StyleName,
};
use fs_kernel_types::KindName;

#[test]
fn the_kind_extends_creative_work_and_resolves() {
    assert_eq!(DrawingKind::parent(), KindName::creative_work());
    let registry = DrawingKind::registry().unwrap();
    let kind = registry.get("Drawing").unwrap();
    kind.validate().unwrap();
    assert_eq!(kind.parents(), [KindName::creative_work()]);
    for field in ["name", "description", "width", "height"] {
        assert!(kind.find_field(field).is_some(), "{field}");
    }
    assert!(kind.find_field("width").unwrap().required);
}

#[test]
fn the_command_keys_are_made_once() {
    let said: Vec<String> = DrawingCommands::new()
        .unwrap()
        .all()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(said, ["drawing.list", "drawing.get"]);
}

#[test]
fn a_style_is_a_name_never_a_colour() {
    assert!(StyleName::parse("stroke.default").is_ok());
    for bad in [
        "#ff0000",
        "rgb(0,0,0)",
        "red",
        "Stroke.Default",
        "stroke.",
        "",
    ] {
        assert!(
            matches!(StyleName::parse(bad), Err(DrawingProblem::StyleNameBad(_))),
            "{bad}"
        );
    }
}

#[test]
fn a_shape_id_is_one_word() {
    assert!(ShapeId::parse("house-door").is_ok());
    assert_eq!(ShapeId::parse("a b"), Err(DrawingProblem::ShapeIdBad));
    assert_eq!(ShapeId::parse(""), Err(DrawingProblem::ShapeIdBad));
}

#[test]
fn numbers_are_exact_and_extents_positive() {
    assert_eq!(Point::read("1.25", "-3").unwrap().to_string(), "1.25,-3");
    assert!(matches!(
        Point::read("1e3", "0"),
        Err(DrawingProblem::NotANumber(_))
    ));
    assert_eq!(
        Extent::read("0", "5"),
        Err(DrawingProblem::ExtentNotPositive)
    );
    assert_eq!(
        CanvasSize::read("10", "-1"),
        Err(DrawingProblem::ExtentNotPositive)
    );
    assert_eq!(
        CanvasSize::read("200", "160").unwrap().to_string(),
        "200x160"
    );
}

#[test]
fn path_data_is_checked_at_the_edge() {
    let ok = PathData::parse("M 10 10 L 20 20.5 H 30 Z", 100).unwrap();
    assert_eq!(ok.commands(), 4);
    assert!(PathData::parse("M10-5L1,2", 100).is_ok());
    for bad in [
        "",
        "L 1 2",
        "M 1",
        "M 1 2 3",
        "M 1 2 X",
        "M 1 2 Z 3",
        "M 1e3 2",
        "1 2",
    ] {
        assert!(
            matches!(PathData::parse(bad, 100), Err(DrawingProblem::PathBad(_))),
            "{bad}"
        );
    }
    assert!(PathData::parse("M 1 2 L 3 4", 5).is_err());
}
