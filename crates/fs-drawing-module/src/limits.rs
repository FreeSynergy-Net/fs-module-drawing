//! The rules a drawing must keep.
//!
//! Pattern: Parameter Object (data with a default) - `data/limits.toml` ships the defaults; a settings profile replaces them later and
//! nothing picks its own. A drawing is checked against them where it is made, so a stored drawing always keeps them.

use fs_kernel_types::Decimal;
use serde::Deserialize;

use crate::exact;
use crate::words::unreadable;
use crate::{DrawingProblem, PathBounds, ShapeGeometry, SharedShape, shape::walk};

const STANDARD: &str = include_str!("../data/limits.toml");

/// How many shapes, how deep and how long (and how many commands and points) a path may be.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct DrawingLimits {
    #[serde(rename = "max_shapes")]
    shapes: usize,
    #[serde(rename = "max_depth")]
    depth: usize,
    #[serde(rename = "max_path_length")]
    path_length: usize,
    #[serde(rename = "max_path_commands")]
    path_commands: usize,
    #[serde(rename = "max_path_points")]
    path_points: usize,
    #[serde(rename = "max_coordinate")]
    coordinate: String,
    #[serde(rename = "max_text_bytes")]
    text_bytes: usize,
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
        let read: Self = toml::from_str(text).map_err(|why| unreadable("limits", why))?;
        PathBounds::new(read.path_length, read.path_commands, read.path_points)?; // a value above a floor is refused
        Ok(read)
    }

    /// The most shapes of one drawing, counting the shapes inside groups.
    #[must_use]
    pub fn max_shapes(&self) -> usize {
        self.shapes
    }

    /// The deepest nesting of groups (a shape on the drawing itself is depth 1).
    #[must_use]
    pub fn max_depth(&self) -> usize {
        self.depth
    }

    /// The longest path data of one path, in characters.
    #[must_use]
    pub fn max_path_length(&self) -> usize {
        self.path_length
    }

    /// The most commands of one path.
    #[must_use]
    pub fn max_path_commands(&self) -> usize {
        self.path_commands
    }

    /// The most points of one path.
    #[must_use]
    pub fn max_path_points(&self) -> usize {
        self.path_points
    }

    /// The bounds of one path as one object (always within the floors: [`Self::read`] refuses anything else).
    ///
    /// # Panics
    /// Never: the values were checked against the floors when the limits were read.
    #[must_use]
    pub fn path_bounds(&self) -> PathBounds {
        PathBounds::new(self.path_length, self.path_commands, self.path_points)
            .expect("checked when read")
    }

    /// The longest text of one text shape, in bytes (one language).
    #[must_use]
    pub fn max_text_bytes(&self) -> usize {
        self.text_bytes
    }

    /// Whether `number` lies within the farthest coordinate (either side of zero): the rule of fs-draw `coord`, +-1e15, exact.
    ///
    /// # Errors
    /// [`DrawingProblem::CoordinateTooFar`], or [`DrawingProblem::Data`] when the limit itself does not read.
    pub fn admit_number(&self, number: &Decimal) -> Result<(), DrawingProblem> {
        let farthest =
            Decimal::parse(&self.coordinate).map_err(|_| unreadable("limits", "max_coordinate"))?;
        let magnitude = if number.is_negative() {
            exact::difference(&Decimal::from_i64(0), number)?
        } else {
            *number
        };
        if magnitude > farthest {
            return Err(DrawingProblem::CoordinateTooFar(number.to_string()));
        }
        Ok(())
    }

    /// Whether the boxes the engine finds around `shapes` lie within the farthest coordinate. This is the rule for what the
    /// shapes do not list as numbers: a path keeps its numbers inside its text, so the engine reads the outline and the box is
    /// checked (a number the engine cannot read is [`DrawingProblem::PathBad`] or [`DrawingProblem::NotANumber`]).
    ///
    /// # Errors
    /// [`DrawingProblem::CoordinateTooFar`], or what the engine refuses of an outline.
    pub fn admit_geometry(
        &self,
        engine: &dyn ShapeGeometry,
        shapes: &[SharedShape],
    ) -> Result<(), DrawingProblem> {
        for shape in shapes {
            if let Some(found) = engine.bounds(shape.as_ref())? {
                for corner in [found.min(), found.max()] {
                    self.admit_number(corner.x())?;
                    self.admit_number(corner.y())?;
                }
            }
        }
        Ok(())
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
        let mut far = Ok(());
        for shape in shapes {
            walk(shape.as_ref(), &mut |s| {
                for number in s.numbers() {
                    if far.is_ok() {
                        far = self.admit_number(&number);
                    }
                }
                if !seen.insert(s.id().clone()) && twice.is_none() {
                    twice = Some(s.id().to_string());
                }
            });
        }
        far?;
        twice.map_or(Ok(()), |id| Err(DrawingProblem::ShapeIdTwice(id)))
    }
}
