//! The bounds of one reading, as data.
//!
//! Pattern: Parameter Object (data with a default) - `data/limits.toml` ships the defaults; a settings profile replaces them later and
//! nothing picks its own. They become the limits of craft-svg's preflight, so its guards work with OUR numbers.

use craft_svg::preflight::Limits;
use serde::Deserialize;

const STANDARD: &str = include_str!("../data/limits.toml");

/// How big, deep, wide and many a file may be.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SvgLimits {
    max_bytes: u64,
    max_depth: usize,
    max_elements: usize,
    max_nodes: u32,
    max_attributes: usize,
    max_attribute_work: usize,
    max_attribute_bytes: usize,
    max_entity_bytes: usize,
    allow_dtd: bool,
}

impl SvgLimits {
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

    /// The most bytes of a file: the lower of ours and the host's bound.
    pub(crate) fn bytes_within(&self, host: u64) -> u64 {
        self.max_bytes.min(host)
    }

    /// The most elements.
    pub(crate) fn elements(&self) -> usize {
        self.max_elements
    }

    /// The longest attribute value, in bytes.
    pub(crate) fn attribute_bytes(&self) -> usize {
        self.max_attribute_bytes
    }

    /// Our bounds as the limits of craft-svg's preflight (`bytes` is the lower of ours and the host's).
    pub(crate) fn preflight(&self, bytes: u64) -> Limits {
        Limits {
            bytes: usize::try_from(bytes).unwrap_or(usize::MAX),
            depth: self.max_depth,
            entity_bytes: self.max_entity_bytes,
            refuse_entity_markup: true,
            attributes: self.max_attributes,
            attribute_work: self.max_attribute_work,
            xml_nodes: self.max_nodes,
            allow_dtd: self.allow_dtd,
        }
    }
}
