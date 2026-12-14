//! A drawing.
//!
//! Pattern: Composite root (the kind `Drawing` of the module) - it holds its shapes as objects and answers questions about itself
//! (how many shapes, which one); the rules (count, depth, one id per shape) are checked where the drawing is made, so every drawing a
//! store hands out keeps them.

use crate::{
    CanvasSize, DrawingId, DrawingLimits, DrawingName, DrawingProblem, Revision, ShapeId,
    SharedShape,
};

/// A drawing as the store keeps it.
#[derive(Clone, Debug)]
pub struct Drawing {
    id: DrawingId,
    name: DrawingName,
    canvas: CanvasSize,
    shapes: Vec<SharedShape>,
    revision: Revision,
}

impl Drawing {
    /// A drawing. Only a store (or the sample loader) makes one; it must keep the `limits`.
    ///
    /// # Errors
    /// What [`DrawingLimits::admit`] refuses.
    pub fn kept(
        id: DrawingId,
        name: DrawingName,
        canvas: CanvasSize,
        shapes: Vec<SharedShape>,
        limits: &DrawingLimits,
    ) -> Result<Self, DrawingProblem> {
        Self::kept_at(id, name, canvas, shapes, limits, Revision::FIRST)
    }

    /// A drawing a store reads back, at the revision it was stored with.
    ///
    /// # Errors
    /// What [`DrawingLimits::admit`] refuses.
    pub fn kept_at(
        id: DrawingId,
        name: DrawingName,
        canvas: CanvasSize,
        shapes: Vec<SharedShape>,
        limits: &DrawingLimits,
        revision: Revision,
    ) -> Result<Self, DrawingProblem> {
        limits.admit(&shapes)?;
        Ok(Self {
            id,
            name,
            canvas,
            shapes,
            revision,
        })
    }

    /// The revision: 1 when made, one more with every change.
    #[must_use]
    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// The same drawing one revision later.
    #[must_use]
    pub(crate) fn revised(mut self) -> Self {
        self.revision = self.revision.next();
        self
    }

    /// The identity.
    #[must_use]
    pub fn id(&self) -> &DrawingId {
        &self.id
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &DrawingName {
        &self.name
    }

    /// The canvas it lives on.
    #[must_use]
    pub fn canvas(&self) -> &CanvasSize {
        &self.canvas
    }

    /// The shapes on the canvas itself, in drawing order (groups hold their own).
    #[must_use]
    pub fn shapes(&self) -> &[SharedShape] {
        &self.shapes
    }

    /// How many shapes the drawing has, the ones inside groups too.
    #[must_use]
    pub fn shape_count(&self) -> usize {
        self.shapes.iter().map(|s| s.count()).sum()
    }

    /// The shape with this id, wherever it is.
    #[must_use]
    pub fn shape(&self, id: &ShapeId) -> Option<SharedShape> {
        self.shapes.iter().find_map(|top| Self::within(top, id))
    }

    fn within(shape: &SharedShape, id: &ShapeId) -> Option<SharedShape> {
        if shape.id() == id {
            return Some(shape.clone());
        }
        shape.children().iter().find_map(|c| Self::within(c, id))
    }
}

impl PartialEq for Drawing {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name == other.name
            && self.canvas == other.canvas
            && self.shapes.len() == other.shapes.len()
            && self
                .shapes
                .iter()
                .zip(&other.shapes)
                .all(|(a, b)| a.same_as(b.as_ref()))
    }
}
