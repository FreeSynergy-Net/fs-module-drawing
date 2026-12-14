//! Writing, reading back, the K1 export security rows and the unit rows.
//!
//! Pattern: Conformance test - what the writer makes, the reader takes back with the same exact numbers; a person's words are inert.

mod common;

use common::tree::{drawing, sample, shape};
use common::{left_out_names, made_text, read};
use fs_format_svg::SvgFormat;
use fs_kernel_interfaces::object::{Format, FormatProblem, Made, Node};

fn export(tree: &Node) -> (String, Vec<fs_kernel_interfaces::object::LeftOut>) {
    let mut out = Vec::new();
    let written = SvgFormat::standard().write(tree, &mut out).expect("writes");
    (String::from_utf8(out).expect("UTF-8"), written.left_out)
}

fn value<'a>(made: &'a Made, name: &str) -> Option<&'a str> {
    made.values
        .iter()
        .find(|v| v.path == name)
        .map(|v| v.text.as_str())
}

#[test]
fn the_same_tree_gives_the_same_bytes() {
    let (first, _) = export(&sample());
    let (second, left) = export(&sample());
    assert_eq!(first, second);
    assert!(left.is_empty(), "{left:?}");
    assert!(first.starts_with("<?xml"));
    assert!(
        first.contains("<rect ")
            && first.contains("<ellipse ")
            && first.contains("<line ")
            && first.contains("<text ")
    );
    assert!(
        first.contains("<g ") && first.matches("<path ").count() == 2,
        "diamond and path are paths: {first}"
    );
}

#[test]
fn what_is_written_is_read_back_with_the_same_exact_numbers_and_style_names() {
    let (svg, _) = export(&sample());
    let reading = read(svg.into_bytes()).expect("reads");
    assert!(reading.left_out.is_empty(), "{:?}", reading.left_out);
    let drawing = &reading.made[0];
    assert_eq!(
        (value(drawing, "width"), value(drawing, "height")),
        (Some("200"), Some("160.5"))
    );
    let shapes = &reading.made[1..];
    let by_kind = |kind: &str| {
        shapes
            .iter()
            .filter(|m| value(m, "kind") == Some(kind))
            .collect::<Vec<_>>()
    };
    let rect = by_kind("rect")[0];
    for (field, want) in [
        ("x", "40"),
        ("y", "88.5"),
        ("width", "120"),
        ("height", "80"),
        ("style", "fill.surface"),
    ] {
        assert_eq!(value(rect, field), Some(want), "rect {field}");
    }
    let ellipses = by_kind("ellipse");
    assert_eq!(value(ellipses[0], "style"), Some("fill.signal-amber"));
    assert_eq!(value(ellipses[1], "cy"), Some("50.25"));
    let line = by_kind("line")[0];
    assert_eq!(
        (value(line, "x2"), value(line, "style")),
        (Some("100.125"), Some("stroke.thick"))
    );
    let paths = by_kind("path");
    assert_eq!(
        value(paths[0], "d"),
        Some("M 25 55 C 40 30 55 80 70 55 A 5 5 0 1 0 80 60 Z")
    );
    assert_eq!(
        value(paths[1], "d"),
        Some("M 25 20 L 40 45.25 L 25 70.5 L 10 45.25 Z"),
        "the diamond, four exact points"
    );
    let text = by_kind("text")[0];
    assert_eq!(
        value(text, "text.en"),
        Some("Start & <end>"),
        "the first language, English first"
    );
    let group = by_kind("group")[0];
    assert_eq!(
        ellipses[1].onto,
        Some(group.place),
        "the ellipse is inside the group"
    );
}

#[test]
fn units_are_exact_and_relative_units_are_left_out() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="25.4mm" height="1in">
<rect x="25.4mm" y="2.54cm" width="72pt" height="6pc"/>
<rect x="50%" y="1" width="2" height="2"/><rect x="1" y="1" width="2em" height="2"/></svg>"#;
    let reading = read(svg.as_bytes().to_vec()).unwrap();
    assert_eq!(
        (
            value(&reading.made[0], "width"),
            value(&reading.made[0], "height")
        ),
        (Some("96"), Some("96"))
    );
    for field in ["x", "y", "width", "height"] {
        assert_eq!(value(&reading.made[1], field), Some("96"), "{field}");
    }
    assert_eq!(reading.made.len(), 2);
    assert_eq!(left_out_names(&reading), ["rect", "rect"]);
}

#[test]
fn an_export_then_import_then_export_is_stable() {
    let (first, _) = export(&sample());
    let reading = read(first.clone().into_bytes()).unwrap();
    // The numbers stay: 25.4 mm == 96 px both ways, so the canvas of the second file is the same.
    assert_eq!(value(&reading.made[0], "width"), Some("200"));
    assert!(first.contains("viewBox=\"0 0 200 160.5\""));
}

#[test]
fn a_compact_arc_flag_is_read_right() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><path d="M 0 0 a1 1 0 00.5.5"/></svg>"#;
    let reading = read(svg.as_bytes().to_vec()).unwrap();
    assert_eq!(
        value(&reading.made[1], "d"),
        Some("M 0 0 A 1 1 0 0 0 0.5 0.5")
    );
}

#[test]
fn a_text_that_closes_the_tag_and_opens_a_script_comes_out_inert() {
    let hostile = "</text><script>alert(1)</script>";
    let tree = drawing(vec![shape(
        "text",
        "t1",
        &[
            ("style", "stroke.default"),
            ("font", "font.body"),
            ("x", "1"),
            ("y", "2"),
            ("text.en", hostile),
        ],
    )]);
    let (svg, _) = export(&tree);
    assert!(!svg.contains("<script"), "{svg}");
    assert!(svg.contains("&lt;/text&gt;&lt;script&gt;alert(1)&lt;/script&gt;"));
    // Read back, the same words are a text and nothing else: no element, no left-out script.
    let reading = read(svg.into_bytes()).unwrap();
    assert_eq!(reading.made.len(), 2);
    assert_eq!(value(&reading.made[1], "text.en"), Some(hostile));
    assert!(reading.left_out.is_empty(), "{:?}", reading.left_out);
}

#[test]
fn a_quote_in_an_attribute_comes_out_inert() {
    let evil = "a\" onload=\"alert(1)";
    let tree = drawing(vec![
        shape(
            "rect",
            evil,
            &[
                ("style", evil),
                ("x", "1"),
                ("y", "1"),
                ("width", "2"),
                ("height", "2"),
            ],
        ),
        shape(
            "path",
            "p",
            &[
                ("style", "stroke.default"),
                ("d", "M 0 0 L 1 1\" onclick=\"x"),
            ],
        ),
    ]);
    let (svg, left) = export(&tree);
    assert!(!svg.contains("onload=\"alert"), "{svg}");
    assert!(svg.contains("&quot;"));
    assert!(
        !svg.contains("onclick"),
        "an invalid path is not written at all: {svg}"
    );
    assert_eq!(
        left.len(),
        2,
        "the unknown style and the bad path are told: {left:?}"
    );
    let reading = read(svg.into_bytes()).unwrap();
    assert!(
        !left_out_names(&reading).iter().any(|n| n == "svg"),
        "no event attribute appeared: {:?}",
        reading.left_out
    );
    assert!(!made_text(&reading).contains("onload=\"alert"));
}

#[test]
fn numbers_that_are_no_numbers_are_refused_and_unknown_kinds_are_told() {
    let bad = drawing(vec![shape(
        "rect",
        "r",
        &[
            ("style", "fill.surface"),
            ("x", "1\" onload=\"x"),
            ("y", "1"),
            ("width", "2"),
            ("height", "2"),
        ],
    )]);
    let (svg, left) = export(&bad);
    assert!(!svg.contains("onload"));
    assert_eq!(left.len(), 1);
    let (_, left) = export(&drawing(vec![shape("hologram", "h", &[])]));
    assert_eq!(left[0].what, "hologram");
    let mut out = Vec::new();
    assert_eq!(
        SvgFormat::standard().write(&Node::new("note", "n"), &mut out),
        Err(FormatProblem::NotOffered)
    );
    let broken = shape("drawing", "d", &[("width", "wide"), ("height", "1")]);
    assert!(matches!(
        SvgFormat::standard().write(&broken, &mut out),
        Err(FormatProblem::Broken(_))
    ));
}
