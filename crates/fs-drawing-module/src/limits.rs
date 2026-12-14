//! The rules a drawing must keep.
//!
//! Pattern: Parameter Object (data with a default) - `data/limits.toml` ships the defaults; a settings profile replaces them later and
//! nothing picks its own. A drawing is checked against them where it is made, so a stored drawing always keeps them.

use serde::Deserialize;

use crate::words::unreadable;
use crate::{DrawingProblem, SharedShape, shape::walk};

const STANDARD: &str = include_str!("../data/limits.toml");

/// How many shapes, how deep and how long a path may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct DrawingLimits {
    #[serde(rename = "max_shapes")]
    shapes: usize,
    #[serde(rename = "max_depth")]
    depth: usize,
    #[serde(rename = "max_path_length")]
    path_length: usize,
}

impl DrawingLimits {
    /// The defaults of `data/limits.toml`.
    ///
    /// # Panics
    /// Never: the file is part of the crate and a test reads it.
    #[must_use]
    pub fn standard() -> Self {
        Self::read(STANDARD).expect("data/limits.toml reads")
    }

    /// Limits read from TOML text.
    ///
    /// # Errors
    /// [`DrawingProblem::Data`] when the text does not read.
    pub fn read(text: &str) -> Result<Self, DrawingProblem> {
        toml::from_str(text).map_err(|why| unreadable("limits", why))
    }

    /// The longest path data of one path, in characters.
    #[must_use]
    pub fn max_path_length(&self) -> usize {
        self.path_length
    }

    /// Whether `shapes` (the top level of a drawing) keep the rules: count, nesting and one id per shape.
    ///
    /// # Errors
    /// [`DrawingProblem::TooManyShapes`], [`DrawingProblem::TooDeep`] or [`DrawingProblem::ShapeIdTwice`].
    pub fn admit(&self, shapes: &[SharedShape]) -> Result<(), DrawingProblem> {
        if shapes.iter().map(|s| s.count()).sum::<usize>() > self.shapes {
            return Err(DrawingProblem::TooManyShapes);
        }
        if shapes.iter().any(|s| s.depth() > self.depth) {
            return Err(DrawingProblem::TooDeep);
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut twice = None;
        for shape in shapes {
            walk(shape.as_ref(), &mut |s| {
                if !seen.insert(s.id().clone()) && twice.is_none() {
                    twice = Some(s.id().to_string());
                }
            });
        }
        twice.map_or(Ok(()), |id| Err(DrawingProblem::ShapeIdTwice(id)))
    }
}
