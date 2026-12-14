//! Hostile files against the whole import path: each ends in a bounded refusal or in `left_out`, never a hang, a panic or a resolution.
//!
//! Pattern: Conformance test (a table of hostile inputs) - the fixtures are files under `tests/fixtures/`; the big ones are generated here.

mod common;

use common::{fixture, left_out_names, made_text, read, read_under, refused, shapes};
use fs_kernel_interfaces::object::{FormatProblem, ReadLimits};

#[test]
fn every_entity_attack_is_refused_because_no_document_type_is_taken() {
    for name in [
        "billion_laughs.svg",
        "quadratic_blowup.svg",
        "xxe_file.svg",
        "xxe_http.svg",
        "entity_in_attribute.svg",
    ] {
        let result = read(fixture(name));
        assert!(refused(&result), "{name}: {result:?}");
    }
}

#[test]
fn a_huge_path_is_left_out_or_refused() {
    let numbers = (0..200_000).fold(String::new(), |mut all, n| {
        all.push_str("L ");
        all.push_str(&n.to_string());
        all.push(' ');
        all.push_str(&n.to_string());
        all.push(' ');
        all
    });
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\"><path d=\"M 0 0 {numbers}\"/><rect x=\"1\" y=\"1\" width=\"2\" height=\"2\"/></svg>"
    );
    let result = read(svg.into_bytes());
    match result {
        Ok(reading) => {
            assert_eq!(shapes(&reading), 1, "only the rect is carried");
            assert!(left_out_names(&reading).contains(&"path".to_owned()));
        }
        Err(problem) => assert!(matches!(
            problem,
            FormatProblem::TooLarge | FormatProblem::Broken(_)
        )),
    }
}

#[test]
fn huge_numbers_nan_exponents_and_overflow_are_left_out_never_carried() {
    let reading =
        read(fixture("huge_numbers.svg")).expect("the file reads, its bad parts are left out");
    assert_eq!(
        shapes(&reading),
        0,
        "nothing of it is carried: {}",
        made_text(&reading)
    );
    assert_eq!(reading.left_out.len(), 10, "{:?}", reading.left_out);
}

#[test]
fn a_hundred_thousand_nested_groups_are_refused() {
    let deep = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\">{}{}</svg>",
        "<g>".repeat(100_000),
        "</g>".repeat(100_000)
    );
    assert!(refused(&read(deep.into_bytes())));
}

#[test]
fn groups_nested_past_the_drawing_limit_are_left_out() {
    let deep = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\">{}<rect x=\"1\" y=\"1\" width=\"2\" height=\"2\"/>{}</svg>",
        "<g>".repeat(30),
        "</g>".repeat(30)
    );
    let reading = read(deep.into_bytes()).expect("reads");
    assert!(left_out_names(&reading).contains(&"g".to_owned()));
    assert!(shapes(&reading) <= 8);
}

#[test]
fn ten_million_elements_are_stopped_at_the_byte_bound_and_at_the_element_bound() {
    let body = "<g/>".repeat(10_000_000);
    let svg =
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\">{body}</svg>");
    assert_eq!(read(svg.into_bytes()).unwrap_err(), FormatProblem::TooLarge);
    // Under the byte bound, but past the element bound.
    let body = "<g/>".repeat(150_000);
    let svg =
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\">{body}</svg>");
    assert_eq!(read(svg.into_bytes()).unwrap_err(), FormatProblem::TooLarge);
}

#[test]
fn the_host_bound_of_bytes_and_of_things_made_holds() {
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\"><rect x=\"1\" y=\"1\" width=\"2\" height=\"2\"/><rect x=\"1\" y=\"1\" width=\"2\" height=\"2\"/></svg>";
    assert_eq!(
        read_under(svg.as_bytes().to_vec(), ReadLimits::new(20, 100)).unwrap_err(),
        FormatProblem::TooLarge
    );
    assert_eq!(
        read_under(svg.as_bytes().to_vec(), ReadLimits::new(u64::MAX, 2)).unwrap_err(),
        FormatProblem::TooLarge
    );
    assert!(read_under(svg.as_bytes().to_vec(), ReadLimits::new(u64::MAX, 3)).is_ok());
}

#[test]
fn script_event_attributes_and_foreign_content_are_left_out_and_never_run() {
    let reading = read(fixture("script_onload.svg")).unwrap();
    let left = left_out_names(&reading);
    assert!(left.contains(&"script".to_owned()), "{left:?}");
    assert!(left.contains(&"foreignObject".to_owned()), "{left:?}");
    assert!(
        left.contains(&"rect".to_owned()) && left.contains(&"g".to_owned()),
        "{left:?}"
    );
    assert!(
        left.contains(&"svg".to_owned()),
        "the onload of the root is named: {left:?}"
    );
    assert_eq!(
        shapes(&reading),
        1,
        "only the plain rect: {}",
        made_text(&reading)
    );
    assert!(!made_text(&reading).contains("alert"));
}

#[test]
fn a_use_loop_ends_in_left_out() {
    let reading = read(fixture("use_loop.svg")).unwrap();
    assert_eq!(shapes(&reading), 0);
    assert!(
        left_out_names(&reading)
            .iter()
            .filter(|n| *n == "use")
            .count()
            >= 2
    );
}

#[test]
fn truncated_and_wrong_encoding_are_refused() {
    assert!(refused(&read(fixture("truncated.svg"))));
    assert!(refused(&read(fixture("wrong_encoding.svg"))));
    assert!(
        refused(&read(Vec::from(&b"\x1f\x8b\x08\x00 not really gzip"[..]))),
        "SVGZ is not read in version 1"
    );
    assert!(refused(&read(b"%PDF-1.7 not an svg".to_vec())));
    assert!(refused(&read(b"<html><body/></html>".to_vec())));
}

#[test]
fn a_byte_order_mark_is_not_part_of_the_text() {
    let reading = read(fixture("bom.svg")).unwrap();
    assert_eq!(shapes(&reading), 1);
}

#[test]
fn every_link_scheme_is_left_out_and_never_resolved() {
    let reading = read(fixture("hrefs.svg")).unwrap();
    let made = made_text(&reading);
    assert_eq!(shapes(&reading), 1, "only the plain rect: {made}");
    for never in ["javascript", "data:", "http", "example.invalid"] {
        assert!(!made.contains(never), "{never} reached the proposal");
    }
    assert_eq!(reading.left_out.len(), 5, "{:?}", reading.left_out);
}

#[test]
fn css_url_in_any_form_is_left_out() {
    let reading = read(fixture("css_url.svg")).unwrap();
    assert_eq!(shapes(&reading), 1, "{}", made_text(&reading));
    assert!(left_out_names(&reading).contains(&"style".to_owned()));
    assert!(!made_text(&reading).contains("url("));
}

#[test]
fn xml_base_is_left_out_and_never_resolved() {
    let reading = read(fixture("xml_base.svg")).unwrap();
    assert_eq!(shapes(&reading), 1, "{}", made_text(&reading));
    assert!(left_out_names(&reading).contains(&"g".to_owned()));
    assert!(left_out_names(&reading).contains(&"svg".to_owned()));
}

#[test]
fn a_shape_count_past_the_drawing_limit_is_refused() {
    let body = "<rect x=\"1\" y=\"1\" width=\"2\" height=\"2\"/>".repeat(501);
    let svg =
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"9\" height=\"9\">{body}</svg>");
    assert_eq!(read(svg.into_bytes()).unwrap_err(), FormatProblem::TooLarge);
}
