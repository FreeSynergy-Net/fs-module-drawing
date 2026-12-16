//! The name of an icon.
//!
//! Pattern: Value Object (parse, do not validate) - a freedesktop-style icon NAME (`draw-line`), never a file or a path; the icon set
//! looks it up. No type for it exists in the base crates yet (searched fs-kernel-types, -interfaces, -formats, -module).

use std::fmt;

use crate::DrawingProblem;

/// A checked icon name: lower-case letters, digits, `-` and `_` in words joined by `-`, at most 64 characters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct IconName(String);

impl IconName {
    /// The icon name in `text`.
    ///
    /// # Errors
    /// [`DrawingProblem::IconNameBad`] for an empty name, a long one, or one with other characters (a path, a dot, a blank).
    pub fn parse(text: &str) -> Result<Self, DrawingProblem> {
        let fine = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_';
        if text.is_empty() || text.len() > 64 || !text.chars().all(fine) || text.starts_with('-') {
            return Err(DrawingProblem::IconNameBad(text.to_owned()));
        }
        Ok(Self(text.to_owned()))
    }

    /// The name as text (for the wire).
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IconName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
