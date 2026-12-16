//! What the module says about itself, and the refusals it speaks.
//!
//! Pattern: Adapter - the names of `catalog/forms.json` and `catalog/commands.json` as constants, and the `Refusal` of the module
//! contract (`fs_kernel_interfaces::module`) as one function; the wrapper adds the prefix `form-source-`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_kernel_interfaces::forms::parse_key;
use fs_kernel_interfaces::module::{NamedKind, Refusal};

/// Who the service says it is in `hello`: the module name and the contract.
pub const PROVIDER: &str = "drawing";
/// The module name of the socket and the data folder (`drawing.sock`).
pub const PROGRAM: &str = "drawing";
/// The level of `FormSource` this core says: 1 = page and invoke (nothing is logged for taking back yet).
pub const LEVEL: u32 = 1;
/// The list of drawings; `catalog/forms.json` declares it as `1.0.0`.
pub const FORM_ROWS: &str = "rows@1.0.0";
/// One drawing as a whole (scope = its id); declared as `1.2.0`.
pub const FORM_RECORD: &str = "single-record@1.2.0";
/// `drawing.list`: the drawings, paged.
pub const COMMAND_LIST: &str = "drawing.list";
/// `drawing.get`: one drawing by id (read).
pub const COMMAND_GET: &str = "drawing.get";

/// `drawing.create`: a new drawing (name, canvas, shapes).
pub const COMMAND_CREATE: &str = "drawing.create";
/// `drawing.edit`: changes a drawing at the revision the caller saw.
pub const COMMAND_EDIT: &str = "drawing.edit";

/// `drawing.shape.add`: shapes added to the end of a drawing at the revision the caller saw.
pub const COMMAND_SHAPE_ADD: &str = "drawing.shape.add";
/// `drawing.shape.place.set`: one shape put at a frame (move and resize in one), at the revision the caller saw.
pub const COMMAND_SHAPE_PLACE: &str = "drawing.shape.place.set";
/// `drawing.shape.frame`: a new shape drawn by a drag (two world points and a rule), at the revision the caller saw.
pub const COMMAND_SHAPE_FRAME: &str = "drawing.shape.frame";
/// `drawing.shape.remove`: one shape (a group with everything in it) taken away, at the revision the caller saw.
pub const COMMAND_SHAPE_REMOVE: &str = "drawing.shape.remove";
/// `drawing.import`: a new drawing from the text of an SVG file.
pub const COMMAND_IMPORT: &str = "drawing.import";
/// `drawing.export`: one drawing as SVG text.
pub const COMMAND_EXPORT: &str = "drawing.export";

/// Which of its forms a key names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Served {
    /// `rows@1.0`: the list.
    Rows,
    /// `single-record@1.2`: one drawing.
    Record,
    /// `frame-kinds@1.0`: the kinds a canvas frame tool can draw.
    FrameKinds,
}

/// The form a key `name@x.y` or `name@x.y.z` names (the patch does not count), if this module draws it.
pub(crate) fn served(form: &str) -> Option<Served> {
    let (name, v) = parse_key(form)?;
    match (name, v.major, v.minor) {
        ("rows", 1, 0) => Some(Served::Rows),
        ("single-record", 1, 2) => Some(Served::Record),
        ("frame-kinds", 1, 0) => Some(Served::FrameKinds),
        _ => None,
    }
}

/// A refusal of `kind` with a reason for people (the status is the kind's).
pub(crate) fn refuse(kind: &'static NamedKind, detail: impl AsRef<str>) -> Refusal {
    Refusal::saying(&kind, detail.as_ref())
}
