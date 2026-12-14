//! The sample drawings, read from data.
//!
//! Pattern: Factory (from import data) - `data/samples.toml` is TOML; the loader turns each entry into a checked `Drawing` through the
//! shape kinds of the module (exact numbers as text, styles by name). No drawing content is in code.

use serde::Deserialize;

use crate::raw::RawShape;
use crate::words::unreadable;
use crate::{
    CanvasSize, Drawing, DrawingId, DrawingLimits, DrawingName, DrawingProblem, ShapeKinds,
};

const STANDARD: &str = include_str!("../data/samples.toml");

#[derive(Deserialize)]
struct Raw {
    drawing: Vec<RawDrawing>,
}

#[derive(Deserialize)]
struct RawDrawing {
    id: String,
    name: std::collections::BTreeMap<String, String>,
    width: String,
    height: String,
    shapes: Vec<RawShape>,
}

/// The sample drawings.
#[derive(Clone, Debug)]
pub struct Samples {
    /// The drawings, in the order of the file.
    pub drawings: Vec<Drawing>,
}

impl Samples {
    /// The samples of `data/samples.toml`, under the default limits.
    ///
    /// # Panics
    /// Never: the file is part of the crate and a test reads it.
    #[must_use]
    pub fn standard() -> Self {
        Self::read(STANDARD, DrawingLimits::standard()).expect("data/samples.toml reads")
    }

    /// Samples read from TOML text, kept under `limits`.
    ///
    /// # Errors
    /// [`DrawingProblem::Data`] when the text does not read, or what a value refuses.
    pub fn read(text: &str, limits: DrawingLimits) -> Result<Self, DrawingProblem> {
        let raw: Raw = toml::from_str(text).map_err(|why| unreadable("samples", why))?;
        let kinds = ShapeKinds::standard(limits);
        let drawings = raw
            .drawing
            .iter()
            .map(|d| Self::drawing(d, &kinds))
            .collect::<Result<_, _>>()?;
        Ok(Self { drawings })
    }

    fn drawing(raw: &RawDrawing, kinds: &ShapeKinds) -> Result<Drawing, DrawingProblem> {
        let shapes = raw
            .shapes
            .iter()
            .map(|s| kinds.build(s))
            .collect::<Result<Vec<_>, _>>()?;
        Drawing::kept(
            DrawingId::read(&raw.id),
            DrawingName::from_languages(&raw.name)?,
            CanvasSize::read(&raw.width, &raw.height)?,
            shapes,
            kinds.limits(),
        )
    }
}
