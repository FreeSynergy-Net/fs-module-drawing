//! The two commands that change a drawing: `drawing.create` and `drawing.edit`.
//!
//! Pattern: Command (one method per command over the port `Drawings`) - the text values of the wire checked into the values of the
//! module once (name, canvas, shapes as the TOML of the import form), a failure of the port as a `Refusal`. `edit` needs the revision
//! the caller saw (`expect`) and changes only what it names; the actor is the connection, never an argument.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_drawing_geometry::CraftGeometry;
use fs_drawing_module::{CanvasSize, DrawingEdit, DrawingName, Drawings, Revision, SharedShape};
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};

use crate::args::{CREATE_ARGS, EDIT_ARGS, SHAPE_ADD_ARGS, bad, collect, target};
use crate::commands::{done, no_expect};
use crate::core::DrawingCore;
use crate::errors::refusal_of;
use crate::forms::refuse;
use crate::revision::revision_of;

/// The language the name of a new or renamed drawing is written in until the connection says its writer's (a card, as in `rows`).
pub(crate) const WRITTEN_IN: &str = "en";

/// The revision the caller saw, from `expect`.
pub(crate) fn seen_revision(c: &Invocation) -> Result<Revision, Refusal> {
    c.expected_revision()
        .as_ref()
        .and_then(revision_of)
        .ok_or_else(|| {
            refuse(
                kinds::BAD_ARGUMENTS,
                format!(
                    "{} needs the revision the caller saw in `expect`",
                    c.command
                ),
            )
        })
}

impl<R: Drawings + 'static> DrawingCore<R> {
    /// The outline of every shape (a path above all) must be read by the engine and lie within the farthest coordinate; this
    /// runs before anything is written.
    pub(crate) fn admit_outlines(&self, shapes: &[SharedShape]) -> Result<(), Refusal> {
        self.kinds
            .limits()
            .admit_geometry(&CraftGeometry, shapes)
            .map_err(|e| refusal_of(&e))
    }

    pub(crate) async fn create(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &CREATE_ARGS)?;
        if c.record.as_deref().is_some_and(|r| !r.is_empty()) {
            return Err(bad(&c.command, "is about the set: `record` must be empty"));
        }
        no_expect(c)?;
        let name = DrawingName::in_language(WRITTEN_IN, got.get("name").map_or("", String::as_str))
            .map_err(|e| refusal_of(&e))?;
        let canvas = CanvasSize::read(
            got.get("width").map_or("", String::as_str),
            got.get("height").map_or("", String::as_str),
        )
        .map_err(|e| refusal_of(&e))?;
        let shapes = self
            .kinds
            .read(got.get("shapes").map_or("", String::as_str))
            .map_err(|e| refusal_of(&e))?;
        self.admit_outlines(&shapes)?;
        let made = self
            .drawings
            .create(name, canvas, shapes)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(made.id().as_str(), "drawing-created"))
    }

    pub(crate) async fn edit(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &EDIT_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = seen_revision(c)?;
        let named = |p: &str| got.get(p).filter(|t| !t.trim().is_empty());
        let mut change = DrawingEdit::default();
        if let Some(name) = named("name") {
            change.name =
                Some(DrawingName::in_language(WRITTEN_IN, name).map_err(|e| refusal_of(&e))?);
        }
        match (named("width"), named("height")) {
            (None, None) => {}
            (Some(width), Some(height)) => {
                change.canvas = Some(CanvasSize::read(width, height).map_err(|e| refusal_of(&e))?);
            }
            _ => return Err(bad("width", "and height are given together or not at all")),
        }
        if let Some(shapes) = got.get("shapes") {
            let shapes = self.kinds.read(shapes).map_err(|e| refusal_of(&e))?;
            self.admit_outlines(&shapes)?;
            change.shapes = Some(shapes);
        }
        if change.name.is_none() && change.canvas.is_none() && change.shapes.is_none() {
            return Err(bad(&c.command, "names nothing to change"));
        }
        let edited = self
            .drawings
            .edit(&id, seen, change)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(edited.id().as_str(), "drawing-edited"))
    }

    pub(crate) async fn shape_add(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &SHAPE_ADD_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = seen_revision(c)?;
        let added = self
            .kinds
            .read(got.get("shapes").map_or("", String::as_str))
            .map_err(|e| refusal_of(&e))?;
        if added.is_empty() {
            return Err(bad("shapes", "names no shape to add"));
        }
        let mut all = self
            .drawings
            .get(&id)
            .await
            .map_err(|e| refusal_of(&e))?
            .shapes()
            .to_vec();
        all.extend(added);
        self.admit_outlines(&all)?;
        let change = DrawingEdit {
            shapes: Some(all),
            ..DrawingEdit::default()
        };
        let edited = self
            .drawings
            .edit(&id, seen, change)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(edited.id().as_str(), "shape-added"))
    }
}
