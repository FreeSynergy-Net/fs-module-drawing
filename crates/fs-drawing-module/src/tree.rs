//! Changing ONE shape of a drawing by its id: put it at a frame, or take it away.
//!
//! Pattern: Composite walk (Tell, don't ask) - the drawing is told what is wanted of one shape and answers the shapes it would then
//! have; nothing is written here, the port `Drawings` takes the whole list at the revision the caller saw (so every rule of the
//! module is checked once more on the whole). A group is rebuilt around its changed member by the group itself (`Shape::holding`).

use crate::{Drawing, DrawingProblem, Frame, Remap, ShapeGeometry, ShapeId, SharedShape};

/// What is done to the shape that was found: a new shape in its place, or none (it is taken away).
type Change<'a> = &'a dyn Fn(&SharedShape) -> Result<Option<SharedShape>, DrawingProblem>;

/// `shapes` with the shape `id` changed by `change`; `None` when no shape has the id.
fn changed(
    shapes: &[SharedShape],
    id: &ShapeId,
    change: Change<'_>,
) -> Result<Option<Vec<SharedShape>>, DrawingProblem> {
    for (at, shape) in shapes.iter().enumerate() {
        if shape.id() == id {
            let mut now = shapes.to_vec();
            match change(shape)? {
                Some(new) => now[at] = new,
                None => {
                    now.remove(at);
                }
            }
            return Ok(Some(now));
        }
        if let Some(inside) = changed(shape.children(), id, change)?
            && let Some(rebuilt) = shape.holding(inside)
        {
            let mut now = shapes.to_vec();
            now[at] = rebuilt;
            return Ok(Some(now));
        }
    }
    Ok(None)
}

impl Drawing {
    /// The shapes of the drawing with the shape `id` put at `frame` (its own exact box, or else the one `engine` finds, goes to the frame; a path or a
    /// line is scaled about its box, a group takes everything in it along).
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeNotFound`], [`DrawingProblem::ShapeUnplaceable`] (no box), or what an exact number refuses.
    pub fn with_shape_placed(
        &self,
        id: &ShapeId,
        frame: &Frame,
        engine: &dyn ShapeGeometry,
    ) -> Result<Vec<SharedShape>, DrawingProblem> {
        let put = |shape: &SharedShape| {
            let from = match shape.frame() {
                Some(own) => Some(own),
                None => engine.bounds(shape.as_ref())?,
            }
            .ok_or_else(|| DrawingProblem::ShapeUnplaceable(id.to_string()))?;
            shape.mapped(&Remap::between(&from, frame)?).map(Some)
        };
        changed(self.shapes(), id, &put)?
            .ok_or_else(|| DrawingProblem::ShapeNotFound(id.to_string()))
    }

    /// The shapes of the drawing without the shape `id` (a group goes with everything in it).
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeNotFound`].
    pub fn without_shape(&self, id: &ShapeId) -> Result<Vec<SharedShape>, DrawingProblem> {
        changed(self.shapes(), id, &|_| Ok(None))?
            .ok_or_else(|| DrawingProblem::ShapeNotFound(id.to_string()))
    }
}
