//! Exact arithmetic on decimals, for the few places a shape needs it (its outline, the checks of its numbers).
//!
//! Pattern: Facade (one helper over the decimal of the base types) - sums and halves stay exact; a result that does not fit is a
//! refusal, never a rounded number.

use fs_kernel_types::Decimal;

use crate::DrawingProblem;

fn back(value: Option<rust_decimal::Decimal>, shown: &str) -> Result<Decimal, DrawingProblem> {
    value
        .and_then(|v| Decimal::try_from(v).ok())
        .ok_or_else(|| DrawingProblem::NotANumber(shown.to_owned()))
}

/// `a + b`, exact.
pub(crate) fn sum(a: &Decimal, b: &Decimal) -> Result<Decimal, DrawingProblem> {
    back(
        a.to_rust_decimal().checked_add(b.to_rust_decimal()),
        &format!("{a} + {b}"),
    )
}

/// `a - b`, exact.
pub(crate) fn difference(a: &Decimal, b: &Decimal) -> Result<Decimal, DrawingProblem> {
    back(
        a.to_rust_decimal().checked_sub(b.to_rust_decimal()),
        &format!("{a} - {b}"),
    )
}

/// Half of `a`, exact (a decimal halves in decimals).
pub(crate) fn half(a: &Decimal) -> Result<Decimal, DrawingProblem> {
    back(
        a.to_rust_decimal()
            .checked_mul(rust_decimal::Decimal::new(5, 1)),
        &format!("{a} / 2"),
    )
}
