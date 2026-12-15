//! Points and extents as exact decimals.
//!
//! Pattern: Value Object - a coordinate is a `Decimal` (never a float); an extent is checked to be above zero where it is made.

use std::fmt;

use fs_kernel_types::Decimal;

use crate::DrawingProblem;

fn number(text: &str) -> Result<Decimal, DrawingProblem> {
    Decimal::parse(text.trim()).map_err(|_| DrawingProblem::NotANumber(text.to_owned()))
}

/// A place on the canvas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    x: Decimal,
    y: Decimal,
}

impl Point {
    /// A point from two numbers as text (exact, any sign).
    ///
    /// # Errors
    /// [`DrawingProblem::NotANumber`].
    pub fn read(x: &str, y: &str) -> Result<Self, DrawingProblem> {
        Ok(Self {
            x: number(x)?,
            y: number(y)?,
        })
    }

    /// A point from two numbers that are exact already (the geometry of the module makes them).
    #[must_use]
    pub fn exact(x: Decimal, y: Decimal) -> Self {
        Self { x, y }
    }

    /// The horizontal place.
    #[must_use]
    pub fn x(&self) -> &Decimal {
        &self.x
    }

    /// The vertical place.
    #[must_use]
    pub fn y(&self) -> &Decimal {
        &self.y
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

/// A width and a height, both above zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extent {
    width: Decimal,
    height: Decimal,
}

impl Extent {
    /// An extent from two numbers as text.
    ///
    /// # Errors
    /// [`DrawingProblem::NotANumber`], or [`DrawingProblem::ExtentNotPositive`] when one is zero or negative.
    pub fn read(width: &str, height: &str) -> Result<Self, DrawingProblem> {
        let (width, height) = (number(width)?, number(height)?);
        if width.is_zero() || width.is_negative() || height.is_zero() || height.is_negative() {
            return Err(DrawingProblem::ExtentNotPositive);
        }
        Ok(Self { width, height })
    }

    /// An extent from two numbers that are exact already.
    ///
    /// # Errors
    /// [`DrawingProblem::ExtentNotPositive`] when one is zero or negative.
    pub fn exact(width: Decimal, height: Decimal) -> Result<Self, DrawingProblem> {
        if width.is_zero() || width.is_negative() || height.is_zero() || height.is_negative() {
            return Err(DrawingProblem::ExtentNotPositive);
        }
        Ok(Self { width, height })
    }

    /// The width.
    #[must_use]
    pub fn width(&self) -> &Decimal {
        &self.width
    }

    /// The height.
    #[must_use]
    pub fn height(&self) -> &Decimal {
        &self.height
    }
}

impl fmt::Display for Extent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

/// The size of the canvas a drawing lives on (units of the canvas, exact).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanvasSize(Extent);

impl CanvasSize {
    /// A canvas of `width` by `height`, as text.
    ///
    /// # Errors
    /// What [`Extent::read`] refuses.
    pub fn read(width: &str, height: &str) -> Result<Self, DrawingProblem> {
        Extent::read(width, height).map(Self)
    }

    /// The extent of the canvas.
    #[must_use]
    pub fn extent(&self) -> &Extent {
        &self.0
    }
}

impl fmt::Display for CanvasSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
