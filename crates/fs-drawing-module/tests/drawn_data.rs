//! `data/drawn.toml`: every drawable kind has a rule, a style and an icon name that parses, and the file names no other kind.
//!
//! Pattern: Data test - the file is read the way the module reads it, and held against the registry of shape kinds.

use std::collections::BTreeSet;

use fs_drawing_module::{DrawingLimits, FrameRule, ShapeKinds};
use fs_kernel_types::IconName;

const DATA: &str = include_str!("../data/drawn.toml");

fn table(root: &toml::Table, name: &str) -> BTreeSet<String> {
    root.get(name)
        .and_then(toml::Value::as_table)
        .map(|t| t.keys().cloned().collect())
        .unwrap_or_default()
}

#[test]
fn every_drawable_kind_has_a_rule_a_style_and_an_icon_and_no_other_kind_is_named() {
    let root: toml::Table = toml::from_str(DATA).unwrap();
    let drawable = ShapeKinds::standard(DrawingLimits::standard()).drawable();
    let kinds: BTreeSet<String> = drawable.iter().map(|d| d.kind.word().to_owned()).collect();
    assert_eq!(
        table(&root, "style"),
        kinds,
        "a style line for each drawable kind"
    );
    assert_eq!(
        table(&root, "icon"),
        kinds,
        "an icon line for each drawable kind"
    );
    for d in &drawable {
        assert!(d.icon.is_some(), "{} has an icon", d.kind);
    }
    for (kind, name) in root["icon"].as_table().unwrap() {
        IconName::parse(name.as_str().unwrap()).unwrap_or_else(|e| panic!("{kind}: {e}"));
    }
    let rules: BTreeSet<FrameRule> = drawable.iter().map(|d| d.rule).collect();
    assert_eq!(rules, BTreeSet::from([FrameRule::Box, FrameRule::Segment]));
}

#[test]
fn bad_icon_names_and_rule_words_are_refused() {
    for bad in [
        "",
        "Draw-Line",
        "a/b",
        "../x",
        "draw line",
        "1x",
        "a..b",
        ".a",
        "a.",
        "-x",
    ] {
        assert!(IconName::parse(bad).is_err(), "{bad:?}");
    }
    assert!(IconName::parse("draw-line").is_ok());
    assert!(FrameRule::parse("circle").is_err());
    assert_eq!(FrameRule::parse(" box ").unwrap(), FrameRule::Box);
}
