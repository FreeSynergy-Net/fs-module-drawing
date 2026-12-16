//! The bounds of one reading, as data.
//!
//! Pattern: Parameter Object (data with a default) - `data/limits.toml` ships the defaults; a settings profile replaces them later and
//! nothing picks its own. They become the limits of craft-svg's preflight, so its guards work with OUR numbers.

use craft_svg::preflight::Limits;
use serde::Deserialize;

const STANDARD: &str = include_str!("../data/limits.toml");

/// FLOOR: the most bytes of one file no profile may raise. Security floor: a fact of the module, not a default.
pub const FLOOR_BYTES: u64 = 67_108_864;
/// FLOOR: the deepest element nesting no profile may raise.
pub const FLOOR_DEPTH: usize = 256;
/// FLOOR: the most elements no profile may raise.
pub const FLOOR_ELEMENTS: usize = 400_000;
/// FLOOR: the most XML nodes no profile may raise.
pub const FLOOR_NODES: u32 = 1_600_000;
/// FLOOR: the most attributes on one element no profile may raise.
pub const FLOOR_ATTRIBUTES: usize = 256;
/// FLOOR: the largest sum of squared attribute counts no profile may raise.
pub const FLOOR_ATTRIBUTE_WORK: usize = 4_000_000;
/// FLOOR: the longest attribute value (bytes) no profile may raise.
pub const FLOOR_ATTRIBUTE_BYTES: usize = 1_048_576;
/// FLOOR: the bytes entities may expand to; no document type is taken, so no profile may allow any.
pub const FLOOR_ENTITY_BYTES: usize = 0;

/// How big, deep, wide and many a file may be.
///
/// Pattern: Parameter Object (data with a code floor, tighten-only) - the same rule as `PathBounds` of fs-drawing-module: a value
/// above its floor (or a zero count, or a document type allowed) is REFUSED where the limits are read, never clamped, so an
/// `SvgLimits` always lies at or under the floors; stricter is allowed, weaker never. It has no `Deserialize` and no public
/// fields: [`SvgLimits::read`] is the only way from text, so there is no bypass (this doc-test fails to compile if one returns):
///
/// ```compile_fail
/// let _ = toml::from_str::<fs_format_svg::SvgLimits>("allow_dtd = true");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SvgLimits {
    raw: Raw,
}

/// The text as read, before the floors: private and the only `Deserialize`, so no public path from text skips the floors.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Raw {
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
    /// The text of the reading problem, or of the first value above its floor (or zero, or `allow_dtd = true`).
    pub fn read(text: &str) -> Result<Self, String> {
        let raw: Raw = toml::from_str(text).map_err(|why| why.to_string())?;
        let read = Self { raw };
        read.within_floors()?;
        Ok(read)
    }

    fn within_floors(&self) -> Result<(), String> {
        let counts = [
            ("max_bytes", self.raw.max_bytes, FLOOR_BYTES),
            ("max_depth", self.raw.max_depth as u64, FLOOR_DEPTH as u64),
            (
                "max_elements",
                self.raw.max_elements as u64,
                FLOOR_ELEMENTS as u64,
            ),
            (
                "max_nodes",
                u64::from(self.raw.max_nodes),
                u64::from(FLOOR_NODES),
            ),
            (
                "max_attributes",
                self.raw.max_attributes as u64,
                FLOOR_ATTRIBUTES as u64,
            ),
            (
                "max_attribute_work",
                self.raw.max_attribute_work as u64,
                FLOOR_ATTRIBUTE_WORK as u64,
            ),
            (
                "max_attribute_bytes",
                self.raw.max_attribute_bytes as u64,
                FLOOR_ATTRIBUTE_BYTES as u64,
            ),
        ];
        for (name, value, floor) in counts {
            if value == 0 || value > floor {
                return Err(format!("{name} = {value} (allowed 1 to {floor})"));
            }
        }
        if self.raw.max_entity_bytes > FLOOR_ENTITY_BYTES {
            return Err(format!(
                "max_entity_bytes = {} (allowed {FLOOR_ENTITY_BYTES})",
                self.raw.max_entity_bytes
            ));
        }
        if self.raw.allow_dtd {
            return Err(
                "allow_dtd = true (allowed: false, a document type is never taken)".to_owned(),
            );
        }
        Ok(())
    }

    /// The most bytes of a file: the lower of ours and the host's bound.
    pub(crate) fn bytes_within(&self, host: u64) -> u64 {
        self.raw.max_bytes.min(host)
    }

    /// The most bytes of a file by our data alone (without the host's bound).
    #[must_use]
    pub fn max_bytes_value(&self) -> u64 {
        self.raw.max_bytes
    }

    /// The most elements.
    pub(crate) fn elements(&self) -> usize {
        self.raw.max_elements
    }

    /// The longest attribute value, in bytes.
    pub(crate) fn attribute_bytes(&self) -> usize {
        self.raw.max_attribute_bytes
    }

    /// Our bounds as the limits of craft-svg's preflight (`bytes` is the lower of ours and the host's).
    pub(crate) fn preflight(&self, bytes: u64) -> Limits {
        Limits {
            bytes: usize::try_from(bytes).unwrap_or(usize::MAX),
            depth: self.raw.max_depth,
            entity_bytes: self.raw.max_entity_bytes,
            refuse_entity_markup: true,
            attributes: self.raw.max_attributes,
            attribute_work: self.raw.max_attribute_work,
            xml_nodes: self.raw.max_nodes,
            allow_dtd: self.raw.allow_dtd,
        }
    }
}
