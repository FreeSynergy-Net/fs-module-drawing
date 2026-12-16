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

/// `a` without trailing zeros (`5.0` is `5`): the same number, written plainly.
pub(crate) fn plain(a: &Decimal) -> Result<Decimal, DrawingProblem> {
    back(Some(a.to_rust_decimal().normalize()), &a.to_string())
}

/// `value * num / den`, exact: `None` of the sum when the quotient is not a finite decimal (it would have to be rounded).
pub(crate) fn scaled(
    value: &Decimal,
    num: &Decimal,
    den: &Decimal,
) -> Result<Decimal, DrawingProblem> {
    let shown = format!("{value} * {num} / {den}");
    let (v, n, d) = (
        value.to_rust_decimal(),
        num.to_rust_decimal(),
        den.to_rust_decimal(),
    );
    let product = v
        .checked_mul(n)
        .ok_or_else(|| DrawingProblem::NotANumber(shown.clone()))?;
    let quotient = product
        .checked_div(d)
        .ok_or_else(|| DrawingProblem::NotANumber(shown.clone()))?;
    if quotient.checked_mul(d) != Some(product) {
        return Err(DrawingProblem::NotExact(shown));
    }
    back(Some(quotient), &shown)
}
