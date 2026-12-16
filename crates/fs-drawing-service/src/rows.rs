//! A drawing as a record of the form `rows` or `single-record`.
//!
//! Pattern: Adapter (Projection) - the drawing of the port as a `RecordView` by the field names of `catalog/forms.json`; the module
//! delivers the values as text. The shapes are one read-only `shape` value each (`kind id summary`), in drawing order, groups
//! followed by their children. Nothing is drawn here: the canvas component draws later.

use fs_drawing_module::{Drawable, Drawing, walk};

use crate::forms::COMMAND_EDIT;
use crate::revision::token_of;
use fs_kernel_interfaces::module::{RecordView, Value};
use fs_kernel_types::{BasicValue as _, Language, LanguageChain};

/// The language the texts of a record are shown in until the connection says its reader's (a card: the reader's language chain).
const SHOWN_IN: &str = "en";

fn chain() -> LanguageChain {
    LanguageChain::new(vec![Language::parse(SHOWN_IN).expect("a language tag")])
}

fn value(path: &str, text: &str) -> Value {
    Value::new(path, text)
}

fn shell(drawing: &Drawing, mut values: Vec<Value>) -> RecordView {
    let mut view = RecordView::default();
    drawing.id().as_str().clone_into(&mut view.id);
    values.insert(
        0,
        value("name", &drawing.name().shown(&chain()).unwrap_or_default()),
    );
    view.values = values;
    view.revision = token_of(drawing.revision());
    view.may = vec![COMMAND_EDIT.to_owned()];
    view
}

/// One kind a frame tool can draw: its word (the id), the rule it is drawn by and, when the data has one, the name of its icon.
#[must_use]
pub(crate) fn frame_kind(kind: &Drawable) -> RecordView {
    let mut view = RecordView::default();
    kind.kind.word().clone_into(&mut view.id);
    view.values = vec![
        value("kind", kind.kind.word()),
        value("frame-kind-rule", kind.rule.word()),
    ];
    if let Some(icon) = &kind.icon {
        view.values.push(value("frame-kind-icon", icon.as_str()));
    }
    view
}

/// The line of a drawing in the list: name and how many shapes it has.
#[must_use]
pub(crate) fn row(drawing: &Drawing) -> RecordView {
    shell(
        drawing,
        vec![value("shapes", &drawing.shape_count().to_string())],
    )
}

/// The whole drawing: name, canvas size, the number of shapes and one `shape` value per shape.
#[must_use]
pub(crate) fn whole(drawing: &Drawing) -> RecordView {
    let mut values = vec![
        value("size", &drawing.canvas().to_string()),
        value("shapes", &drawing.shape_count().to_string()),
    ];
    for top in drawing.shapes() {
        walk(top.as_ref(), &mut |s| {
            values.push(value(
                "shape",
                &format!("{} {} {}", s.kind(), s.id(), s.summary()),
            ));
        });
    }
    shell(drawing, values)
}
