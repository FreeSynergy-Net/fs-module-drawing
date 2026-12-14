//! The id of a shape and the name of a style.
//!
//! Pattern: Value Object - each is checked where it is made (parse, do not validate). A style is only ever a NAME of the style layer
//! (`stroke.default`); a raw colour never reaches the model.

use std::fmt;

use crate::DrawingProblem;

/// The stable identity of one shape inside a drawing (two people merging a drawing find a shape by it).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ShapeId(String);

impl ShapeId {
    /// A shape id read from outside (the sample data, a later command).
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeIdBad`] when it is empty, has blanks or is longer than 64 characters.
    pub fn parse(text: &str) -> Result<Self, DrawingProblem> {
        if text.is_empty() || text.chars().count() > 64 || text.chars().any(char::is_whitespace) {
            return Err(DrawingProblem::ShapeIdBad);
        }
        Ok(Self(text.to_owned()))
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ShapeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The name of a style of the style layer: two or more lower-case words joined by dots (`stroke.default`, `font.body`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StyleName(String);

impl StyleName {
    /// A style name read from outside.
    ///
    /// # Errors
    /// [`DrawingProblem::StyleNameBad`] for anything that is not such a name (so `#ff0000` and `rgb(0,0,0)` are refused).
    pub fn parse(text: &str) -> Result<Self, DrawingProblem> {
        let word = |w: &str| {
            !w.is_empty()
                && w.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        };
        let words: Vec<&str> = text.split('.').collect();
        if words.len() < 2 || !words.iter().all(|w| word(w)) {
            return Err(DrawingProblem::StyleNameBad(text.to_owned()));
        }
        Ok(Self(text.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for StyleName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
