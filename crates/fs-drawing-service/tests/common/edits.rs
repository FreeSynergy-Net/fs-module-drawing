//! Shared by the shape-editing tests: the lines of the shapes of a drawing, and the two commands as one call.
#![allow(dead_code)]

use super::{Answer, all, invoke, page_with};
use fs_kernel_interfaces::formsource_capnp::form_source;

pub const RECORD: &str = "single-record@1.2.0";

/// The lines of the shapes of a drawing, and its revision.
pub async fn shapes(s: &form_source::Client, id: &str) -> (Vec<String>, String) {
    let page = page_with(s, RECORD, id, "", 0).await.unwrap();
    let lines = all(&page.rows[0], "shape")
        .into_iter()
        .map(str::to_owned)
        .collect();
    (lines, page.rows[0].3.clone())
}

pub async fn line_of(s: &form_source::Client, id: &str, shape: &str) -> String {
    let (lines, _) = shapes(s, id).await;
    lines
        .into_iter()
        .find(|l| l.split(' ').nth(1) == Some(shape))
        .unwrap_or_default()
}

pub async fn place(
    s: &form_source::Client,
    id: &str,
    shape: &str,
    frame: [&str; 4],
    expect: &str,
) -> Answer {
    let [left, top, wide, high] = frame;
    let pairs = [
        ("shape", shape),
        ("x", left),
        ("y", top),
        ("width", wide),
        ("height", high),
    ];
    invoke(s, "drawing.shape.place.set", id, &pairs, expect).await
}

pub async fn remove(s: &form_source::Client, id: &str, shape: &str, expect: &str) -> Answer {
    invoke(s, "drawing.shape.remove", id, &[("shape", shape)], expect).await
}

pub fn rejected(said: &Answer) -> bool {
    said.failed && said.kind == "form-source-rejected"
}

/// `drawing.shape.frame`: kind, rule and the two points of the drag.
pub async fn frame(s: &form_source::Client, id: &str, drag: [&str; 6], expect: &str) -> Answer {
    let [kind, rule, x1, y1, x2, y2] = drag;
    let pairs = [
        ("kind", kind),
        ("rule", rule),
        ("x1", x1),
        ("y1", y1),
        ("x2", x2),
        ("y2", y2),
    ];
    invoke(s, "drawing.shape.frame", id, &pairs, expect).await
}
