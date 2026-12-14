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

#[test]
fn a_diamond_is_a_shape_of_its_own_kind() {
    let kinds =
        fs_drawing_module::ShapeKinds::standard(fs_drawing_module::DrawingLimits::standard());
    let raw: fs_drawing_module::RawShape = toml::from_str(
        r#"kind = "diamond"
id = "d1"
style = "stroke.default"
x = "0"
y = "0"
width = "10"
height = "20""#,
    )
    .unwrap();
    let shape = kinds.build(&raw).unwrap();
    assert_eq!(shape.kind().word(), "diamond");
    assert!(shape.outline().is_some());
}

// Moved from fs-draw c4ec0c13 (tag v0.0.2), tests/coord_limits.rs and src/validate.rs `coord`: a coordinate or size within +-1e15
// at every entry. Adapted: exact decimals, so "finite" cannot fail any more and the limit is data (`max_coordinate`).
#[test]
fn a_number_beyond_the_farthest_coordinate_is_refused_either_side() {
    use fs_drawing_module::DrawingLimits;
    use fs_kernel_types::Decimal;
    let limits = DrawingLimits::standard();
    for fine in ["0", "1000000000000000", "-1000000000000000", "0.000000001"] {
        limits.admit_number(&Decimal::parse(fine).unwrap()).unwrap();
    }
    for far in ["1000000000000001", "-1000000000000001", "99999999999999999"] {
        assert!(
            matches!(
                limits.admit_number(&Decimal::parse(far).unwrap()),
                Err(DrawingProblem::CoordinateTooFar(_))
            ),
            "{far}"
        );
    }
}

#[test]
fn a_shape_with_a_far_number_keeps_the_drawing_from_being_made() {
    use fs_drawing_module::{Drawing, DrawingId, DrawingLimits, DrawingName, Rect};
    let far = Rect::new(
        ShapeId::parse("r").unwrap(),
        StyleName::parse("stroke.default").unwrap(),
        Point::read("2000000000000000", "0").unwrap(),
        Extent::read("1", "1").unwrap(),
    );
    let made = Drawing::kept(
        DrawingId::read("d"),
        DrawingName::in_language("en", "x").unwrap(),
        CanvasSize::read("10", "10").unwrap(),
        vec![std::sync::Arc::new(far)],
        &DrawingLimits::standard(),
    );
    assert!(matches!(made, Err(DrawingProblem::CoordinateTooFar(_))));
}

// Moved from fs-draw c4ec0c13, src/validate.rs `text` (MAX_TEXT_BYTES), as a rule of the text shape.
#[test]
fn a_text_over_the_limit_is_refused() {
    use fs_drawing_module::{DrawingLimits, ShapeKinds};
    let kinds = ShapeKinds::standard(DrawingLimits::standard());
    let long = "a".repeat(DrawingLimits::standard().max_text_bytes() + 1);
    let raw: fs_drawing_module::RawShape = toml::from_str(&format!(
        "kind = \"text\"\nid = \"t\"\nstyle = \"stroke.default\"\nfont = \"font.body\"\nx = \"0\"\ny = \"0\"\ntext = {{ en = \"{long}\" }}"
    ))
    .unwrap();
    assert_eq!(kinds.build(&raw).err(), Some(DrawingProblem::TextTooLong));
}
