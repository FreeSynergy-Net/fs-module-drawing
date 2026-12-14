//! What an import takes when the file says nothing.
//!
//! Pattern: Parameter Object (data with a default) - `data/import.toml`: names, words, the default canvas and the attributes that are
//! not carried. No text, name or number of this sort stands in code.

use fs_drawing_module::StyleName;
use serde::Deserialize;

const STANDARD: &str = include_str!("../data/import.toml");

/// The defaults of an import.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ImportDefaults {
    name: String,
    text_language: String,
    id_prefix: String,
    default_style: String,
    default_font: String,
    canvas_width: String,
    canvas_height: String,
    create_word: String,
    shape_word: String,
    not_carried: std::collections::BTreeMap<String, Vec<String>>,
    quiet_elements: Vec<String>,
    reason_default: String,
    reasons: std::collections::BTreeMap<String, String>,
}

impl ImportDefaults {
    /// The defaults of `data/import.toml`.
    ///
    /// # Panics
    /// Never: the file is part of the crate and a test reads it.
    #[must_use]
    pub fn standard() -> Self {
        Self::read(STANDARD).expect("data/import.toml reads")
    }

    /// Defaults read from TOML text.
    ///
    /// # Errors
    /// The text of the reading problem.
    pub fn read(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|why| why.to_string())
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn text_language(&self) -> &str {
        &self.text_language
    }

    pub(crate) fn id_prefix(&self) -> &str {
        &self.id_prefix
    }

    pub(crate) fn style(&self) -> Result<StyleName, String> {
        StyleName::parse(&self.default_style).map_err(|e| e.to_string())
    }

    pub(crate) fn font(&self) -> &str {
        &self.default_font
    }

    pub(crate) fn canvas(&self) -> (&str, &str) {
        (&self.canvas_width, &self.canvas_height)
    }

    pub(crate) fn create_word(&self) -> &str {
        &self.create_word
    }

    pub(crate) fn shape_word(&self) -> &str {
        &self.shape_word
    }

    pub(crate) fn not_carried(&self, element: &str, attribute: &str) -> bool {
        ["all", element]
            .iter()
            .filter_map(|key| self.not_carried.get(*key))
            .any(|names| names.iter().any(|a| a == attribute))
    }

    pub(crate) fn quiet(&self, element: &str) -> bool {
        self.quiet_elements.iter().any(|e| e == element)
    }

    pub(crate) fn why_not_carried(&self, element: &str) -> &str {
        self.reasons.get(element).unwrap_or(&self.reason_default)
    }
}
