//! A length of the file as an exact decimal in user units (px).
//!
//! Pattern: Value Object (parse once at the edge) - px and unitless are taken as written; the absolute units follow the CSS fixed
//! ratio 96 px = 1 in (in, pc exactly; mm, cm, pt as exact rationals rounded at the 28 digits of the decimal, the product first so
//! `25.4mm` is exactly 96). A percentage, em or ex has no meaning without a context: it is not read.

use fs_kernel_types::Decimal;
use rust_decimal::Decimal as Wide;

/// Why a length was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LengthProblem {
    /// A unit that needs a context (`%`, `em`, `ex`) or is unknown; the unit as written.
    Unit(String),
    /// Not an exact decimal number (an exponent, a letter, too many digits).
    Number(String),
}

impl LengthProblem {
    pub(crate) fn reason(&self) -> String {
        match self {
            Self::Unit(unit) => format!("the unit \"{unit}\" needs a context and is not carried"),
            Self::Number(text) => format!("\"{text}\" is no exact number"),
        }
    }
}

/// px per unit as the fraction (numerator, denominator): 1 in = 96 px, 1 pt = 96/72, 1 pc = 16, 1 mm = 96/25.4, 1 cm = 960/25.4.
const UNITS: [(&str, i64, i64); 7] = [
    ("px", 1, 1),
    ("in", 96, 1),
    ("pc", 16, 1),
    ("pt", 4, 3),
    ("mm", 480, 127),
    ("cm", 4800, 127),
    ("", 1, 1),
];

/// The length `text` in user units.
pub(crate) fn read(text: &str) -> Result<Decimal, LengthProblem> {
    let text = text.trim();
    let split = text
        .find(|c: char| c.is_ascii_alphabetic() || c == '%')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let unit = unit.trim();
    let bad = || LengthProblem::Number(text.to_owned());
    let plain = Decimal::parse(number.trim().trim_start_matches('+')).map_err(|_| bad())?;
    let Some((_, up, down)) = UNITS.iter().find(|(u, _, _)| *u == unit) else {
        return Err(LengthProblem::Unit(unit.to_owned()));
    };
    if *up == 1 && *down == 1 {
        return Ok(plain);
    }
    let scaled = plain
        .to_rust_decimal()
        .checked_mul(Wide::from(*up))
        .and_then(|v| v.checked_div(Wide::from(*down)))
        .ok_or_else(bad)?;
    Decimal::try_from(scaled.normalize()).map_err(|_| bad())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(text: &str) -> String {
        read(text).unwrap().to_string()
    }

    #[test]
    fn absolute_units_are_exact() {
        assert_eq!(px("1in"), "96");
        assert_eq!(px("25.4mm"), "96");
        assert_eq!(px("2.54cm"), "96");
        assert_eq!(px("72pt"), "96");
        assert_eq!(px("6pc"), "96");
        assert_eq!(px("12.5px"), "12.5");
        assert_eq!(px("12.5"), "12.5");
    }

    #[test]
    fn relative_units_and_garbage_are_refused() {
        assert!(matches!(read("50%"), Err(LengthProblem::Unit(_))));
        assert!(matches!(read("2em"), Err(LengthProblem::Unit(_))));
        assert!(read("1e3").is_err());
        assert!(read("abc").is_err());
        assert!(matches!(read(""), Err(LengthProblem::Number(_))));
    }
}
