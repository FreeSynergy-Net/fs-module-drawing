//! The format object of SVG.
//!
//! Pattern: Adapter (the `Format` trait, key = media type) - it holds the data it works with (bounds, defaults, the table of paints, the
//! limits of a drawing) and hands the work to `read` and `write`. Its declaration says: reads and writes, the kind `drawing`.

use std::io::{Read, Write};

use fs_drawing_module::DrawingLimits;
use fs_kernel_formats::{CheckedName as _, Ending, FormatSpec, KindKey, MediaType, Openness};
use fs_kernel_interfaces::object::{
    Format, FormatProblem, Keyed, Node, ReadLimits, Reading, Written,
};

use crate::{ImportDefaults, PaintTable, SvgLimits, read, write};

const MEDIA_TYPE: &str = "image/svg+xml";

/// SVG, the file format of vector drawings.
#[derive(Debug)]
pub struct SvgFormat {
    spec: FormatSpec,
    limits: SvgLimits,
    defaults: ImportDefaults,
    paints: PaintTable,
    drawing: DrawingLimits,
}

impl SvgFormat {
    /// The format with the data shipped in this crate and the default limits of a drawing.
    ///
    /// # Panics
    /// Never: the names are fixed, valid ones and a test reads them.
    #[must_use]
    pub fn standard() -> Self {
        Self::with(
            SvgLimits::standard(),
            ImportDefaults::standard(),
            PaintTable::standard(),
            DrawingLimits::standard(),
        )
    }

    /// The format under the given data (a settings profile replaces the defaults).
    ///
    /// # Panics
    /// Never: the names are fixed, valid ones and a test reads them.
    #[must_use]
    pub fn with(
        limits: SvgLimits,
        defaults: ImportDefaults,
        paints: PaintTable,
        drawing: DrawingLimits,
    ) -> Self {
        let mut spec = FormatSpec::new(MediaType::new(MEDIA_TYPE).expect("a media type"));
        spec.endings = Ending::new("svg").into_iter().collect();
        spec.reads = true;
        spec.writes = true;
        spec.shapes = vec![KindKey::parse("drawing").expect("a kind key")];
        "SVG 2 (W3C)".clone_into(&mut spec.standard);
        spec.open = Openness::Specification;
        "an open W3C standard".clone_into(&mut spec.open_reason);
        spec.loses = [
            "transform",
            "use",
            "gradients",
            "filters, masks, clip paths",
            "style sheets",
            "animation",
            "images",
            "styled text runs",
            "raw colours (only the names of styles are kept)",
        ]
        .map(str::to_owned)
        .to_vec();
        Self {
            spec,
            limits,
            defaults,
            paints,
            drawing,
        }
    }

    pub(crate) fn limits(&self) -> &SvgLimits {
        &self.limits
    }

    pub(crate) fn defaults(&self) -> &ImportDefaults {
        &self.defaults
    }

    pub(crate) fn paints(&self) -> &PaintTable {
        &self.paints
    }

    pub(crate) fn drawing(&self) -> &DrawingLimits {
        &self.drawing
    }
}

impl Keyed for SvgFormat {
    fn key(&self) -> &str {
        MEDIA_TYPE
    }
}

impl Format for SvgFormat {
    fn spec(&self) -> &FormatSpec {
        &self.spec
    }

    fn read(
        &self,
        bytes: &mut dyn Read,
        into: &KindKey,
        limits: ReadLimits,
    ) -> Result<Reading, FormatProblem> {
        if !self.spec.shapes.contains(into) {
            return Err(FormatProblem::NotOffered);
        }
        read::read(self, bytes, limits)
    }

    fn write(&self, tree: &Node, out: &mut dyn Write) -> Result<Written, FormatProblem> {
        write::write(self, tree, out)
    }
}
