//! The files of `catalog/` agree with the code: the forms with the catalog of forms of the contract, and the words with the labels,
//! in both languages.
//!
//! Pattern: Contract test - the files are the declaration, `fs_kernel_interfaces` the contract.

use std::collections::BTreeSet;

use fs_drawing_service::{COMMANDS, FORMS};
use fs_kernel_interfaces::forms::find_key;
use serde_json::Value;

const EN: &str = include_str!("../../../texts/en.mf2");
const DE: &str = include_str!("../../../texts/de.mf2");

fn commands() -> Vec<Value> {
    let root: Value = serde_json::from_str(COMMANDS).unwrap();
    root["commands"].as_array().unwrap().clone()
}

/// Forms this module serves before the form catalog of the contract has them (a card at the owner of the contract, see CHECKLIST.md);
/// the list may only get shorter.
const AHEAD_OF_THE_CONTRACT: [&str; 1] = ["frame-kinds@1.0.0"];

#[test]
fn the_forms_are_forms_of_the_contract_and_map_their_required_channels() {
    let forms: Value = serde_json::from_str(FORMS).unwrap();
    for f in forms.as_array().unwrap() {
        let key = format!(
            "{}@{}",
            f["name"].as_str().unwrap(),
            f["version"].as_str().unwrap()
        );
        if AHEAD_OF_THE_CONTRACT.contains(&key.as_str()) {
            continue;
        }
        let form = find_key(&key).unwrap_or_else(|| panic!("{key} is no form of the catalog"));
        for name in f["map"].as_object().unwrap().keys() {
            assert!(
                form.channel(name).is_some(),
                "{key}: `{name}` is no channel"
            );
        }
        for c in form.required() {
            assert!(
                f["map"].get(&c.name).is_some(),
                "{key}: `{}` is not mapped",
                c.name
            );
        }
    }
}

fn ids(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| !l.starts_with(['#', ' ', '\t']) && !l.trim().is_empty())
        .filter_map(|l| l.split_once(" = "))
        .inspect(|(id, word)| assert!(!word.trim().is_empty(), "empty text for {id}"))
        .map(|(id, _)| id.to_owned())
        .collect()
}

#[test]
fn the_words_pair_up_and_cover_every_label_of_the_commands_and_the_columns() {
    let mut labels = BTreeSet::from(["drawing".to_owned()]);
    for c in commands() {
        labels.extend(c["label"].as_str().map(str::to_owned));
        for p in c["params"].as_array().unwrap() {
            for key in ["group", "hint", "label"] {
                labels.extend(p[key].as_str().map(str::to_owned));
            }
        }
    }
    // the fields of the forms
    for label in [
        "drawing.name",
        "drawing.size",
        "drawing.shapes",
        "drawing.shape",
    ] {
        labels.insert(label.to_owned());
    }
    for (language, text) in [("en", EN), ("de", DE)] {
        let words = ids(text);
        assert_eq!(
            labels.difference(&words).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: missing"
        );
        assert_eq!(
            words.difference(&labels).collect::<Vec<_>>(),
            Vec::<&String>::new(),
            "{language}: left over"
        );
    }
}

#[test]
fn the_arguments_a_command_takes_are_the_parameters_of_the_file() {
    let names = |k: &str| -> Vec<String> {
        let c = commands()
            .into_iter()
            .find(|c| c["capability"] == k)
            .unwrap();
        c["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["path"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names("drawing.list"), ["cursor", "limit"]);
    assert_eq!(names("drawing.get"), ["id"]);
}

/// The argument names of the canvas slots (fs-components-canvas `data/slots.toml`: move/resize = item, x, y, width, height; create = kind,
/// rule, x1, y1, x2, y2), plus the drawing the call names (`id`). One row per command; a rename on either side turns this red.
const CANVAS_ARGUMENTS: [(&str, &[&str]); 3] = [
    (
        "drawing.shape.place.set",
        &["id", "item", "x", "y", "width", "height"],
    ),
    ("drawing.shape.remove", &["id", "item"]),
    (
        "drawing.shape.frame",
        &["id", "kind", "rule", "x1", "y1", "x2", "y2"],
    ),
];

#[test]
fn the_parameters_of_the_canvas_commands_are_the_argument_names_of_the_canvas_slots() {
    for (command, want) in CANVAS_ARGUMENTS {
        let c = commands()
            .into_iter()
            .find(|c| c["capability"] == command)
            .unwrap();
        let names: Vec<&str> = c["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["path"].as_str().unwrap())
            .collect();
        assert_eq!(names, want, "{command}");
    }
}
