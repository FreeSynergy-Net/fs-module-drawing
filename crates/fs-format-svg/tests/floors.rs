//! The code floors of the SVG limits: data may be stricter, never wider.
//!
//! Pattern: Specification (tests) - one row per floor, then the hostile files against the standard limits.

mod common;

use common::{read, refused, shapes};
use fs_format_svg::SvgLimits;
use fs_kernel_interfaces::object::FormatProblem;

const KEYS: [(&str, u64); 7] = [
    ("max_bytes", 67_108_864),
    ("max_depth", 256),
    ("max_elements", 400_000),
    ("max_nodes", 1_600_000),
    ("max_attributes", 256),
    ("max_attribute_work", 4_000_000),
    ("max_attribute_bytes", 1_048_576),
];

/// The standard file with one value replaced.
fn with(key: &str, value: &str) -> String {
    include_str!("../data/limits.toml")
        .lines()
        .map(|line| {
            if line.starts_with(&format!("{key} =")) {
                format!("{key} = {value}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_standard_lies_at_or_under_every_floor() {
    assert!(SvgLimits::read(include_str!("../data/limits.toml")).is_ok());
}

#[test]
fn each_count_at_its_floor_is_allowed_and_one_above_is_refused() {
    for (key, floor) in KEYS {
        assert!(
            SvgLimits::read(&with(key, &floor.to_string())).is_ok(),
            "{key} at the floor"
        );
        assert!(SvgLimits::read(&with(key, "1")).is_ok(), "{key} stricter");
        let err = SvgLimits::read(&with(key, &(floor + 1).to_string())).unwrap_err();
        assert!(err.contains(key), "{key}: {err}");
        assert!(SvgLimits::read(&with(key, "0")).is_err(), "{key} zero");
    }
}

#[test]
fn entities_and_document_types_can_never_be_allowed() {
    assert!(SvgLimits::read(&with("max_entity_bytes", "1")).is_err());
    assert!(SvgLimits::read(&with("max_entity_bytes", "1000000000")).is_err());
    assert!(SvgLimits::read(&with("allow_dtd", "true")).is_err());
    assert!(SvgLimits::read(&with("allow_dtd", "false")).is_ok());
}

fn svg(body: &str) -> Vec<u8> {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\">{body}</svg>")
        .into_bytes()
}

#[test]
fn a_file_just_over_the_byte_bound_is_refused() {
    let limit = usize::try_from(SvgLimits::standard().max_bytes_value()).unwrap();
    let pad = "a".repeat(limit);
    assert_eq!(
        read(svg(&format!("<title>{pad}</title>"))).unwrap_err(),
        FormatProblem::TooLarge
    );
}

#[test]
fn deep_nesting_is_refused() {
    let deep = format!("{}{}", "<g>".repeat(5_000), "</g>".repeat(5_000));
    assert!(refused(&read(svg(&deep))));
}

#[test]
fn a_huge_number_of_shapes_is_refused() {
    let body = "<rect x=\"1\" y=\"1\" width=\"2\" height=\"2\"/>".repeat(200_000);
    assert_eq!(read(svg(&body)).unwrap_err(), FormatProblem::TooLarge);
}

#[test]
fn an_enormous_coordinate_makes_nothing() {
    let huge = "9".repeat(400);
    for body in [
        format!("<rect x=\"{huge}\" y=\"1\" width=\"2\" height=\"2\"/>"),
        "<rect x=\"1e999\" y=\"1\" width=\"2\" height=\"2\"/>".to_owned(),
        "<rect x=\"1\" y=\"1\" width=\"99999999999999999999\" height=\"2\"/>".to_owned(),
    ] {
        if let Ok(reading) = read(svg(&body)) {
            assert_eq!(shapes(&reading), 0, "{body}");
        }
    }
}

#[test]
fn characters_invalid_in_xml_are_refused() {
    for bad in [
        "<rect x=\"1\" y=\"1\" width=\"2\" height=\"2\"/>\u{1}",
        "<title>a\u{0}b</title>",
        "<title>&#0;</title>",
        "<title>&#x1;</title>",
        "<title>\u{b}</title>",
    ] {
        assert!(refused(&read(svg(bad))), "{bad:?}");
    }
    assert!(refused(&read(
        b"<svg xmlns=\"http://www.w3.org/2000/svg\">\xff\xfe</svg>".to_vec()
    )));
}
