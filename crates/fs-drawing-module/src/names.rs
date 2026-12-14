//! The id and the name of a drawing.
//!
//! Pattern: Value Object - each is checked where it is made (parse, do not validate) and never handed out as a bare text. The name is
//! a text object (all languages inside), never one string.

use std::collections::BTreeMap;
use std::fmt;

use fs_kernel_types::{BasicValue, Language, LanguageChain, Line, Text};

use crate::DrawingProblem;

/// The identity of a drawing: a text the store (or the sample data) made, never chosen by a caller of the module.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DrawingId(String);

impl DrawingId {
    /// An id read from outside (a command argument, the sample data); whether a drawing of that id exists is the store's answer.
    #[must_use]
    pub fn read(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DrawingId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The name of a drawing: a text in one or more languages, never empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingName(Line);

impl DrawingName {
    /// The name given as a text object.
    ///
    /// # Errors
    /// [`DrawingProblem::NameEmpty`] when the text object holds no language.
    pub fn new(line: Line) -> Result<Self, DrawingProblem> {
        if line.is_empty() {
            return Err(DrawingProblem::NameEmpty);
        }
        Ok(Self(line))
    }

    /// A name in one language.
    ///
    /// # Errors
    /// [`DrawingProblem::NameEmpty`], or what the language tag or the text refuse.
    pub fn in_language(language: &str, text: &str) -> Result<Self, DrawingProblem> {
        let mut line = Line::default();
        line.set(Some(Language::parse(language)?), Text::parse(text)?);
        Self::new(line)
    }

    /// A name from the data: one text per language tag.
    ///
    /// # Errors
    /// [`DrawingProblem::NameEmpty`], or what a language tag or a text refuse.
    pub fn from_languages(texts: &BTreeMap<String, String>) -> Result<Self, DrawingProblem> {
        let mut line = Line::default();
        for (language, text) in texts {
            line.set(Some(Language::parse(language)?), Text::parse(text)?);
        }
        Self::new(line)
    }

    /// The name as the data files write it: one text per language tag (what [`Self::from_languages`] reads).
    #[must_use]
    pub fn languages(&self) -> BTreeMap<String, String> {
        let mut texts = BTreeMap::new();
        for language in self.0.languages().flatten() {
            if let Some(text) = self
                .0
                .show(&LanguageChain::new(vec![language.clone()]))
                .value()
            {
                texts.insert(language.canonical(), text.canonical());
            }
        }
        texts
    }

    /// The text object.
    #[must_use]
    pub fn line(&self) -> &Line {
        &self.0
    }

    /// The name for a reader whose languages are `chain` (the nearest one the name has, else any); `None` only for a name
    /// without any language, which cannot be made.
    #[must_use]
    pub fn shown(&self, chain: &LanguageChain) -> Option<String> {
        self.0.show(chain).value().map(|text| text.canonical())
    }
}

/// The revision of a drawing: it starts at 1 and grows by one with every change. An edit names the one it was read at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Revision(u64);

impl Revision {
    /// The first revision.
    pub(crate) const FIRST: Self = Self(1);

    /// The revision after this one.
    pub(crate) fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// A revision read from outside (the expectation of an edit, the revision of a stored object).
    #[must_use]
    pub const fn read(number: u64) -> Self {
        Self(number)
    }

    /// The number, for the wire and the store only.
    #[must_use]
    pub const fn number(self) -> u64 {
        self.0
    }
}
