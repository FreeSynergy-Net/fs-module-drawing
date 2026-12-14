//! The format meets every row of the conformance kit of the `Format` trait.
//!
//! Pattern: Conformance test - the kit (`run_format`) is the specification, the SVG format is the subject.

mod common;

use common::tree::sample;
use fs_format_svg::SvgFormat;
use fs_kernel_formats::{CheckedName as _, KindKey};
use fs_kernel_interfaces::module::{CommandFacts, Declaration};
use fs_kernel_interfaces::object::{CommandKey, Format, KindName, run_format};

fn declared() -> Declaration {
    let kind = KindKey::parse("drawing").unwrap();
    let facts = ["create", "shape.add"].map(|word| {
        CommandFacts::new(
            CommandKey::of(&kind, word).unwrap(),
            KindName::parse("Drawing").unwrap(),
            "Create",
        )
        .for_import()
    });
    Declaration::of(facts.to_vec()).unwrap()
}

#[test]
fn the_svg_format_keeps_every_rule_of_a_format() {
    let format = SvgFormat::standard();
    let mut sample_bytes = Vec::new();
    format.write(&sample(), &mut sample_bytes).unwrap();
    let report = run_format(
        &format,
        &sample_bytes,
        b"\x00\x01 not a drawing at all",
        &declared(),
    );
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    // Nine rows: the row "a format that does not write writes nothing" does not apply to a format that writes.
    assert_eq!(report.checked(), 9);
}

#[test]
fn the_declaration_reads_and_writes_the_kind_drawing() {
    let spec = SvgFormat::standard().spec().clone();
    assert!(spec.reads && spec.writes && spec.faults().is_empty());
    assert_eq!(spec.media_type.as_str(), "image/svg+xml");
}

#[test]
fn the_shipped_data_reads() {
    let _ = (
        fs_format_svg::SvgLimits::standard(),
        fs_format_svg::ImportDefaults::standard(),
        fs_format_svg::PaintTable::standard(),
    );
}
