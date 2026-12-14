//! The box around shapes, and how far a click may miss.
//!
//! Pattern: Value Object - a box is two corners (exact decimals, the second never before the first; a flat box is allowed, a line
//! has no height); a reach is a distance that is never negative. Moved with the geometry of fs-draw v0.0.2 (c4ec0c13), `Rect`
//! and `bounds`, as exact decimals.

use std::fmt;

use fs_kernel_types::Decimal;

use crate::{DrawingProblem, Point};

/// The smallest upright box around something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    /// A box from its upper-left and lower-right corner.
    ///
    /// # Errors
    /// [`DrawingProblem::BoundsInverted`] when `max` lies before `min` on either side.
    pub fn between(min: Point, max: Point) -> Result<Self, DrawingProblem> {
        if max.x() < min.x() || max.y() < min.y() {
            return Err(DrawingProblem::BoundsInverted);
        }
        Ok(Self { min, max })
    }

    /// The upper-left corner.
    #[must_use]
    pub fn min(&self) -> &Point {
        &self.min
    }

    /// The lower-right corner.
    #[must_use]
    pub fn max(&self) -> &Point {
        &self.max
    }

    /// The smallest box holding both.
    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        let low = |a: &Decimal, b: &Decimal| *a.min(b);
        let high = |a: &Decimal, b: &Decimal| *a.max(b);
        Self {
            min: Point::exact(
                low(self.min.x(), other.min.x()),
                low(self.min.y(), other.min.y()),
            ),
            max: Point::exact(
                high(self.max.x(), other.max.x()),
                high(self.max.y(), other.max.y()),
            ),
        }
    }

    /// Whether the two boxes share at least a point (touching counts).
    #[must_use]
    pub fn touches(&self, other: &Self) -> bool {
        self.min.x() <= other.max.x()
            && other.min.x() <= self.max.x()
            && self.min.y() <= other.max.y()
            && other.min.y() <= self.max.y()
    }
}

impl fmt::Display for Bounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.min, self.max)
    }
}

/// How far from a shape a point may lie and still hit it (units of the canvas, never negative).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reach(Decimal);

impl Reach {
    /// A reach read from text.
    ///
    /// # Errors
    /// [`DrawingProblem::NotANumber`], or [`DrawingProblem::ExtentNotPositive`] when it is negative.
    pub fn read(text: &str) -> Result<Self, DrawingProblem> {
        let number =
            Decimal::parse(text.trim()).map_err(|_| DrawingProblem::NotANumber(text.to_owned()))?;
        if number.is_negative() {
            return Err(DrawingProblem::ExtentNotPositive);
        }
        Ok(Self(number))
    }

    /// The distance.
    #[must_use]
    pub fn distance(&self) -> &Decimal {
        &self.0
    }
}
