//! Exact decimals at the edge of the engine, and back.
//!
//! Pattern: Adapter (numbers) - the only place where an exact decimal becomes a floating point number and where a floating point
//! result becomes a decimal again (its shortest exact text, never an exponent), so a result carries exactly the digits the engine
//! holds. A number the engine returns that is no number (NaN, infinite) is refused, never passed on.

use craft_geom::Point as EnginePoint;
use fs_drawing_module::{DrawingProblem, Point};
use fs_kernel_types::Decimal;

/// A decimal as the engine's number.
pub(crate) fn float(number: &Decimal) -> f64 {
    // A decimal is written as digits, so it always reads as a float; the farthest values stay far inside the range.
    number.to_string().parse().unwrap_or(0.0)
}

/// A number of the engine as a decimal.
pub(crate) fn decimal(number: f64) -> Result<Decimal, DrawingProblem> {
    if !number.is_finite() {
        return Err(DrawingProblem::NotANumber(number.to_string()));
    }
    // `-0` has the text "-0": the decimal of it is zero.
    let text = if number == 0.0 {
        "0".to_owned()
    } else {
        number.to_string()
    };
    Decimal::parse(&text).map_err(|_| DrawingProblem::NotANumber(text))
}

/// A point of the module as the engine's point.
pub(crate) fn engine_point(at: &Point) -> EnginePoint {
    EnginePoint::new(float(at.x()), float(at.y()))
}

/// A point of the engine as the module's point.
pub(crate) fn point(at: EnginePoint) -> Result<Point, DrawingProblem> {
    Ok(Point::exact(decimal(at.x)?, decimal(at.y)?))
}
