//! The text arguments of a command, and the drawing a call names.
//!
//! Pattern: Parameter Object - the arguments by path, nothing else taken and nothing twice; an unknown or doubled one is a refusal with
//! its field and reason, never dropped.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_drawing_module::DrawingId;
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Invocation, Refusal, Value};

use crate::forms::refuse;

/// The arguments `drawing.list` takes.
pub(crate) const LIST_ARGS: [&str; 2] = ["cursor", "limit"];
/// The arguments `drawing.create` takes.
pub(crate) const CREATE_ARGS: [&str; 4] = ["name", "width", "height", "shapes"];
/// The arguments `drawing.edit` takes (all but `id` are optional: what is not named stays).
pub(crate) const EDIT_ARGS: [&str; 5] = ["id", "name", "width", "height", "shapes"];
/// The arguments `drawing.shape.add` takes.
pub(crate) const SHAPE_ADD_ARGS: [&str; 2] = ["id", "shapes"];
/// The arguments `drawing.shape.place.set` takes: the drawing, the shape and its whole frame.
pub(crate) const PLACE_ARGS: [&str; 6] = ["id", "shape", "x", "y", "width", "height"];
/// The arguments `drawing.shape.frame` takes: the drawing, the kind, the rule and the two points of the drag.
pub(crate) const FRAME_ARGS: [&str; 7] = ["id", "kind", "rule", "x1", "y1", "x2", "y2"];
/// The arguments `drawing.shape.remove` takes.
pub(crate) const REMOVE_ARGS: [&str; 2] = ["id", "shape"];
/// The arguments `drawing.import` takes.
pub(crate) const IMPORT_ARGS: [&str; 1] = ["svg"];
/// The arguments `drawing.export` takes.
pub(crate) const EXPORT_ARGS: [&str; 1] = ["id"];
/// The arguments `drawing.get` takes.
pub(crate) const GET_ARGS: [&str; 1] = ["id"];

pub(crate) fn bad(field: &str, why: impl std::fmt::Display) -> Refusal {
    refuse(kinds::BAD_ARGUMENTS, format!("{field}: {why}"))
}

/// The text values by path; a path that is not in `allowed` or that comes twice is refused with the reason.
pub(crate) fn collect(
    args: &[Value],
    allowed: &[&str],
) -> Result<BTreeMap<String, String>, Refusal> {
    let mut got = BTreeMap::new();
    for a in args {
        if !allowed.contains(&a.path.as_str()) {
            return Err(bad(
                &a.path,
                format!("unknown argument (allowed: {})", allowed.join(", ")),
            ));
        }
        if got.insert(a.path.clone(), a.text.clone()).is_some() {
            return Err(bad(&a.path, "given twice"));
        }
    }
    Ok(got)
}

/// The id a call names: `record` or the argument `id` (the same one; a `urn:uuid:` in front does not count).
///
/// # Errors
/// Both name different drawings, or none is named.
pub(crate) fn target(c: &Invocation, id: Option<&String>) -> Result<DrawingId, Refusal> {
    let bare = |t: &str| t.strip_prefix("urn:uuid:").unwrap_or(t).to_owned();
    let given = |t: Option<&str>| t.filter(|t| !t.is_empty()).map(bare);
    match (given(c.record.as_deref()), given(id.map(String::as_str))) {
        (Some(r), Some(a)) if r != a => Err(bad("id", "`record` and `id` name different drawings")),
        (Some(t), _) | (None, Some(t)) => Ok(DrawingId::read(&t)),
        (None, None) => Err(bad("id", "is missing (or the record)")),
    }
}
