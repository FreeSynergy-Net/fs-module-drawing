//! The two commands that move a drawing across the edge as SVG: `drawing.import` and `drawing.export`.
//!
//! Pattern: Adapter (command to the `Format` object `fs-format-svg`) - the text of a file is untrusted: it is read under the bounds of
//! data (`Limits::import`, the bounds of the format), the reading is checked as a whole against the declaration of THIS module (only the
//! words `create` and `shape.add`, declared for import) before anything is made, and the drawing is then made in ONE write by the
//! port, under the rules of the module, so a refused file leaves nothing behind. Export writes one drawing; the writer escapes every text.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_drawing_module::{CanvasSize, DrawingName, Drawings, SharedShape};
use fs_kernel_formats::{CheckedName as _, KindKey};
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Applied, Invocation, ModuleRead as _, Refusal};
use fs_kernel_interfaces::object::{Format, FormatProblem, ReadLimits};

use crate::args::{EXPORT_ARGS, IMPORT_ARGS, bad, collect, target};
use crate::commands::{done, no_expect};
use crate::core::DrawingCore;
use crate::errors::refusal_of;
use crate::forms::refuse;
use crate::svg_tree::{imported, tree_of};
use crate::writes::WRITTEN_IN;

/// The kind a reading fills.
const KIND: &str = "drawing";

/// A problem of the format as the refusal of the module.
fn format_refusal(why: &FormatProblem) -> Refusal {
    let kind = match why {
        FormatProblem::TooLarge => kinds::TOO_LARGE,
        FormatProblem::Io(_) => kinds::INTERNAL,
        _ => kinds::REJECTED,
    };
    let detail = match why {
        FormatProblem::Broken(line) | FormatProblem::Io(line) => line.clone(),
        other => other.code().to_owned(),
    };
    refuse(kind, detail)
}

impl<R: Drawings + 'static> DrawingCore<R> {
    pub(crate) async fn import(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &IMPORT_ARGS)?;
        no_expect(c)?;
        if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
            return Err(bad(&c.command, "is about the set: `record` must be empty"));
        }
        let svg = got.get("svg").map_or("", String::as_str);
        let bound = self.limits.import;
        if svg.len() as u64 > bound.max_bytes {
            return Err(refuse(
                kinds::TOO_LARGE,
                "svg: more bytes than an import takes",
            ));
        }
        let kind = KindKey::parse(KIND).expect("a kind key");
        let limits = ReadLimits::new(bound.max_bytes, bound.max_made);
        let reading = self
            .svg
            .read(&mut svg.as_bytes(), &kind, limits)
            .map_err(|e| format_refusal(&e))?;
        let checked = reading
            .checked(&kind, self.declared(), limits)
            .map_err(|b| {
                refuse(
                    kinds::REJECTED,
                    format!("the file asks for what an import may not: {b:?}"),
                )
            })?;
        let mades: Vec<_> = checked.steps().map(|step| step.made().clone()).collect();
        let found = imported(&mades.iter().collect::<Vec<_>>())?;
        let name = DrawingName::in_language(WRITTEN_IN, &found.name).map_err(|e| refusal_of(&e))?;
        let canvas = CanvasSize::read(&found.width, &found.height).map_err(|e| refusal_of(&e))?;
        let shapes = found
            .shapes
            .iter()
            .map(|raw| self.kinds.build(raw))
            .collect::<Result<Vec<SharedShape>, _>>()
            .map_err(|e| refusal_of(&e))?;
        self.admit_outlines(&shapes)?;
        let made = self
            .drawings
            .create(name, canvas, shapes)
            .await
            .map_err(|e| refusal_of(&e))?;
        let left = checked.left_out().len();
        let text = if left == 0 {
            "drawing-imported".to_owned()
        } else {
            format!("drawing-imported:{left}-left-out")
        };
        Ok(done(made.id().as_str(), &text))
    }

    pub(crate) async fn export(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &EXPORT_ARGS)?;
        no_expect(c)?;
        let id = target(c, got.get("id"))?;
        let drawing = self.drawings.get(&id).await.map_err(|e| refusal_of(&e))?;
        let mut out = Vec::new();
        self.svg
            .write(&tree_of(&drawing)?, &mut out)
            .map_err(|e| format_refusal(&e))?;
        let svg = String::from_utf8(out)
            .map_err(|_| refuse(kinds::INTERNAL, "the writer made no UTF-8"))?;
        Ok(done(drawing.id().as_str(), &svg))
    }
}
