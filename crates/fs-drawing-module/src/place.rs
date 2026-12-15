//! A frame on the canvas, and the map that carries a shape from the box it has to the frame it is given.
//!
//! Pattern: Value Object (`Frame`) and Strategy input (`Remap`, the one affine map every kind of shape applies to its own numbers) -
//! a move is the map with the same size, a resize the map with another size; both are the same command. All numbers stay exact: a scale
//! that would have to round (one third) is refused, never rounded.

use fs_kernel_types::Decimal;

use crate::{Bounds, DrawingProblem, Point, exact};

/// The place and size a shape is put at: upper left corner, width and height (never negative; a straight horizontal or vertical
/// line has a flat box, so zero is allowed here and a kind that needs more refuses it itself).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    origin: Point,
    width: Decimal,
    height: Decimal,
}

impl Frame {
    /// A frame from four numbers as text.
    ///
    /// # Errors
    /// [`DrawingProblem::NotANumber`], or [`DrawingProblem::ExtentNotPositive`] when the width or the height is negative.
    pub fn read(x: &str, y: &str, width: &str, height: &str) -> Result<Self, DrawingProblem> {
        let number = |t: &str| {
            Decimal::parse(t.trim()).map_err(|_| DrawingProblem::NotANumber(t.to_owned()))
        };
        let (width, height) = (number(width)?, number(height)?);
        if width.is_negative() || height.is_negative() {
            return Err(DrawingProblem::ExtentNotPositive);
        }
        Ok(Self {
            origin: Point::read(x, y)?,
            width,
            height,
        })
    }
}

/// One side of a map: where the old box starts and is long, where the new frame starts and is long.
#[derive(Clone, Debug)]
struct Axis {
    from: Decimal,
    to: Decimal,
    old: Decimal,
    new: Decimal,
}

impl Axis {
    fn length(&self, value: &Decimal) -> Result<Decimal, DrawingProblem> {
        if self.old == self.new {
            Ok(*value)
        } else if self.old.is_zero() {
            Err(DrawingProblem::FrameFlat)
        } else {
            exact::scaled(value, &self.new, &self.old)
        }
    }

    fn place(&self, value: &Decimal) -> Result<Decimal, DrawingProblem> {
        exact::sum(
            &self.to,
            &self.length(&exact::difference(value, &self.from)?)?,
        )
    }
}

/// The map from the box a shape lies in to the frame it is put at: every place and every length of the shape goes through it.
#[derive(Clone, Debug)]
pub struct Remap {
    across: Axis,
    down: Axis,
}

impl Remap {
    /// The map from `from` (the box the shape has) to `to`.
    ///
    /// # Errors
    /// [`DrawingProblem::NotANumber`] when a number does not fit.
    pub fn between(from: &Bounds, to: &Frame) -> Result<Self, DrawingProblem> {
        Ok(Self {
            across: Axis {
                from: *from.min().x(),
                to: *to.origin.x(),
                old: exact::difference(from.max().x(), from.min().x())?,
                new: to.width,
            },
            down: Axis {
                from: *from.min().y(),
                to: *to.origin.y(),
                old: exact::difference(from.max().y(), from.min().y())?,
                new: to.height,
            },
        })
    }

    /// Where a place goes.
    ///
    /// # Errors
    /// [`DrawingProblem::NotExact`] or [`DrawingProblem::FrameFlat`].
    pub fn point(&self, at: &Point) -> Result<Point, DrawingProblem> {
        Ok(Point::exact(self.x(at.x())?, self.y(at.y())?))
    }

    /// Where a horizontal place goes.
    ///
    /// # Errors
    /// As [`Remap::point`].
    pub fn x(&self, value: &Decimal) -> Result<Decimal, DrawingProblem> {
        self.across.place(value)
    }

    /// Where a vertical place goes.
    ///
    /// # Errors
    /// As [`Remap::point`].
    pub fn y(&self, value: &Decimal) -> Result<Decimal, DrawingProblem> {
        self.down.place(value)
    }

    /// A length along the width.
    ///
    /// # Errors
    /// As [`Remap::point`].
    pub fn across(&self, value: &Decimal) -> Result<Decimal, DrawingProblem> {
        self.across.length(value)
    }

    /// A length along the height.
    ///
    /// # Errors
    /// As [`Remap::point`].
    pub fn down(&self, value: &Decimal) -> Result<Decimal, DrawingProblem> {
        self.down.length(value)
    }

    /// Whether both sides scale the same (an arc that is turned only keeps its shape then).
    #[must_use]
    pub fn is_uniform(&self) -> bool {
        let cross = |a: &Decimal, b: &Decimal| a.to_rust_decimal().checked_mul(b.to_rust_decimal());
        let left = cross(&self.across.old, &self.down.new);
        left.is_some() && left == cross(&self.down.old, &self.across.new)
    }
}
