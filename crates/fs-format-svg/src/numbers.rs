//! Floating point numbers of the path grammar to exact decimals, at the edge.
//!
//! Pattern: Adapter (numbers) - the same rule as the geometry adapter: the shortest text that reads back as the same `f64`, never an
//! exponent; a number that is no number (NaN, infinite) or lies farther than the drawing allows is refused. Honest limit: a path
//! number keeps at most the 15-17 significant digits of an `f64`.

use fs_drawing_module::DrawingLimits;
use fs_kernel_types::Decimal;

/// The exact decimal of `number`, or why it is not one.
pub(crate) fn decimal(number: f64, limits: &DrawingLimits) -> Result<Decimal, String> {
    if !number.is_finite() {
        return Err(format!("{number} is no number"));
    }
    // `-0` has the text "-0": the decimal of it is zero.
    let text = if number == 0.0 {
        "0".to_owned()
    } else {
        number.to_string()
    };
    let exact =
        Decimal::parse(&text).map_err(|_| format!("{text} is too long for an exact number"))?;
    limits.admit_number(&exact).map_err(|e| e.to_string())?;
    Ok(exact)
}
