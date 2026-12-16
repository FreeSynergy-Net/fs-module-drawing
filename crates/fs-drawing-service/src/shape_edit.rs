//! The two commands that change ONE shape of a drawing: `drawing.shape.place.set` and `drawing.shape.remove`.
//!
//! Pattern: Command + Tell, don't ask - the drawing is told "put this shape at this frame" or "take this shape away" and answers the
//! shapes it would then have; the rules of a move, a resize and a group stand in the shape objects, never here. The whole list is
//! checked again (outlines, farthest coordinate; count, depth and ids by the store) and written in ONE edit at the revision the
//! caller saw, so a refusal leaves nothing behind. Rights are the door's: both commands are declared write.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_drawing_geometry::CraftGeometry;
use fs_drawing_module::{
    Drag, DrawingEdit, DrawingId, Drawings, Frame, Revision, ShapeId, SharedShape,
};
use fs_kernel_interfaces::module::{Applied, Invocation, Refusal};

use crate::args::{FRAME_ARGS, PLACE_ARGS, REMOVE_ARGS, collect, target};
use crate::commands::done;
use crate::core::DrawingCore;
use crate::errors::refusal_of;
use crate::writes::seen_revision;

impl<R: Drawings + 'static> DrawingCore<R> {
    /// Writes `shapes` as the whole list of the drawing, if the rules take them and the drawing is still at the revision seen.
    async fn write_shapes(
        &self,
        id: &DrawingId,
        seen: Revision,
        shapes: Vec<SharedShape>,
        said: &str,
    ) -> Result<Applied, Refusal> {
        self.admit_outlines(&shapes)?;
        let change = DrawingEdit {
            shapes: Some(shapes),
            ..DrawingEdit::default()
        };
        let edited = self
            .drawings
            .edit(id, seen, change)
            .await
            .map_err(|e| refusal_of(&e))?;
        Ok(done(edited.id().as_str(), said))
    }

    pub(crate) async fn shape_place(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &PLACE_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = seen_revision(c)?;
        let said = |p: &str| got.get(p).map_or("", String::as_str);
        let frame = Frame::read(said("x"), said("y"), said("width"), said("height"))
            .map_err(|e| refusal_of(&e))?;
        let shape = ShapeId::parse(said("shape")).map_err(|e| refusal_of(&e))?;
        let drawing = self.drawings.get(&id).await.map_err(|e| refusal_of(&e))?;
        let shapes = drawing
            .with_shape_placed(&shape, &frame, &CraftGeometry)
            .map_err(|e| refusal_of(&e))?;
        self.write_shapes(&id, seen, shapes, "shape-placed").await
    }

    pub(crate) async fn shape_frame(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &FRAME_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = seen_revision(c)?;
        let said = |p: &str| got.get(p).map_or("", String::as_str);
        let drag = Drag::read(said("x1"), said("y1"), said("x2"), said("y2"))
            .map_err(|e| refusal_of(&e))?;
        let stroke = self
            .kinds
            .stroke(said("kind"), said("rule"), drag)
            .map_err(|e| refusal_of(&e))?;
        let drawing = self.drawings.get(&id).await.map_err(|e| refusal_of(&e))?;
        let (shapes, made) = drawing
            .with_shape_drawn(&self.kinds, &stroke)
            .map_err(|e| refusal_of(&e))?;
        self.write_shapes(&id, seen, shapes, &format!("shape-framed:{made}"))
            .await
    }

    pub(crate) async fn shape_remove(&self, c: &Invocation) -> Result<Applied, Refusal> {
        let got = collect(&c.args, &REMOVE_ARGS)?;
        let id = target(c, got.get("id"))?;
        let seen = seen_revision(c)?;
        let shape = ShapeId::parse(got.get("shape").map_or("", String::as_str))
            .map_err(|e| refusal_of(&e))?;
        let drawing = self.drawings.get(&id).await.map_err(|e| refusal_of(&e))?;
        let shapes = drawing.without_shape(&shape).map_err(|e| refusal_of(&e))?;
        self.write_shapes(&id, seen, shapes, "shape-removed").await
    }
}
