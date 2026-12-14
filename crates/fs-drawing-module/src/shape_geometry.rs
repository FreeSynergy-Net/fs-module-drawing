//! The port of the geometry of shapes: where a shape lies, and whether a click hits it.
//!
//! Pattern: Strategy (the engine behind the port) - the module says WHAT it wants known (the box around a shape, a hit) in its own
//! exact types; an engine (`fs-drawing-geometry`, the craft-geom adapter) says how. Nothing of an engine crosses this trait.

use crate::{Bounds, DrawingProblem, Point, Reach, Shape};

/// What a geometry engine tells about shapes. A shape without a line of its own (a text) has no box and is never hit; a group
/// is as large as the shapes in it.
pub trait ShapeGeometry: Send + Sync {
    /// The smallest upright box around `shape` and everything inside it, or `None` when nothing of it has a line.
    ///
    /// # Errors
    /// [`DrawingProblem::PathBad`] when the outline of a shape cannot be read by the engine.
    fn bounds(&self, shape: &dyn Shape) -> Result<Option<Bounds>, DrawingProblem>;

    /// Whether `at` lies inside the shape or at most `reach` from its line (a group is hit when one of its shapes is).
    ///
    /// # Errors
    /// [`DrawingProblem::PathBad`] when the outline of a shape cannot be read by the engine.
    fn hits(&self, shape: &dyn Shape, at: &Point, reach: &Reach) -> Result<bool, DrawingProblem>;
}
