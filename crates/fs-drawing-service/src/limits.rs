//! What a person may set about the module: the size of a page and the bounds of an import.
//!
//! Pattern: Parameter Object (data with a default) - the default ships as data (`data/limits.toml`) and a settings profile replaces it;
//! no number stands in the code of a command. Nothing picks its own profile: the composition root hands the limits in.

use serde::Deserialize;

const STANDARD: &str = include_str!("../data/limits.toml");

/// How many drawings a page holds: when the caller names none, and the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct PageSize {
    default: u32,
    max: u32,
}

impl PageSize {
    /// A page of `default` drawings when none is asked, never more than `max` (and never fewer than one).
    #[must_use]
    pub const fn new(default: u32, max: u32) -> Self {
        let max = if max == 0 { 1 } else { max };
        let default = if default == 0 || default > max {
            max
        } else {
            default
        };
        Self { default, max }
    }

    /// The default size of `data/limits.toml`.
    #[must_use]
    pub fn standard() -> Self {
        Limits::standard().page
    }

    /// How many to give for a caller who asked `asked` (0 = nothing named).
    #[must_use]
    pub fn of(self, asked: u32) -> usize {
        let this = Self::new(self.default, self.max);
        (if asked == 0 {
            this.default
        } else {
            asked.min(this.max)
        }) as usize
    }
}

/// How much one `drawing.import` takes: the bytes of the text and the things it may make.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct ImportBounds {
    /// Most bytes of the SVG text.
    pub max_bytes: u64,
    /// Most things one reading may make.
    pub max_made: usize,
}

/// The limits of the module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Limits {
    /// The page size.
    pub page: PageSize,
    /// The bounds of an import.
    pub import: ImportBounds,
}

impl Limits {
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
    /// The text of the reading problem.
    pub fn read(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|why| why.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_data_reads_and_keeps_the_old_defaults() {
        let limits = Limits::standard();
        assert_eq!(limits.page.of(0), 100);
        assert_eq!(limits.page.of(9999), 500);
        assert!(limits.import.max_bytes > 0 && limits.import.max_made > 1);
    }
}
