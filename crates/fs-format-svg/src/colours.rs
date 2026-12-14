//! Paint to the name of an existing style, and back.
//!
//! Pattern: Registry (a table of data) - the model keeps no raw colour: a paint is turned into the NAME of a style the style layer
//! already has, by `data/colours.toml`. A paint that is not in the table becomes the default style and is told to the person.

use std::collections::BTreeMap;

use craft_svg::color::parse_color;
use serde::Deserialize;

const STANDARD: &str = include_str!("../data/colours.toml");

/// The table of paints and style names.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PaintTable {
    fill: BTreeMap<String, String>,
    stroke: BTreeMap<String, String>,
    thick_from: String,
    thick_style: String,
    thick_colour: String,
}

/// What a paint (`fill`, `stroke` or none of them) turned into.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// The paint is in the table: this style name.
    Named(String),
    /// Nothing was painted explicitly: the default style, no remark.
    Default,
    /// A paint the table does not know: the default style, and this is what to tell the person.
    Unknown(String),
}

/// How a style name is written as SVG paint on export.
pub(crate) struct Painted {
    pub(crate) fill: String,
    pub(crate) stroke: String,
    pub(crate) width: Option<String>,
}

impl PaintTable {
    /// The table of `data/colours.toml`.
    ///
    /// # Panics
    /// Never: the file is part of the crate and a test reads it.
    #[must_use]
    pub fn standard() -> Self {
        Self::read(STANDARD).expect("data/colours.toml reads")
    }

    /// A table read from TOML text.
    ///
    /// # Errors
    /// The text of the reading problem.
    pub fn read(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|why| why.to_string())
    }

    /// The style of a shape painted with `fill` and `stroke` (as written; `None` = not written), stroke width in user units.
    pub(crate) fn choose(
        &self,
        fill: Option<&str>,
        stroke: Option<&str>,
        width: Option<f64>,
    ) -> Chosen {
        fn visible(v: Option<&str>) -> Option<&str> {
            v.map(str::trim).filter(|v| !v.is_empty() && *v != "none")
        }
        if let Some(paint) = visible(fill) {
            return Self::look(&self.fill, paint);
        }
        if let Some(paint) = visible(stroke) {
            let thick: f64 = self.thick_from.parse().unwrap_or(f64::MAX);
            return match Self::look(&self.stroke, paint) {
                Chosen::Named(_) if width.is_some_and(|w| w >= thick) => {
                    Chosen::Named(self.thick_style.clone())
                }
                other => other,
            };
        }
        Chosen::Default
    }

    /// The style of a text: its colour is its `fill`, and the table of strokes names it as well as the table of fills (a text is
    /// drawn in the colour of a line style or of a surface style alike).
    pub(crate) fn choose_text(&self, fill: Option<&str>) -> Chosen {
        match self.choose(None, fill, None) {
            Chosen::Unknown(_) => self.choose(fill, None, None),
            found => found,
        }
    }

    fn look(table: &BTreeMap<String, String>, paint: &str) -> Chosen {
        match parse_color(paint) {
            Ok(c) => {
                let hex = format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b);
                table
                    .get(&hex)
                    .map_or_else(|| Chosen::Unknown(hex), |name| Chosen::Named(name.clone()))
            }
            Err(_) => Chosen::Unknown(paint.to_owned()),
        }
    }

    /// The SVG paint of a style name, if the table knows it (smallest colour first, so the answer is the same every time).
    pub(crate) fn paint_of(&self, style: &str) -> Option<Painted> {
        let first = |table: &BTreeMap<String, String>| {
            table
                .iter()
                .find(|(_, name)| name.as_str() == style)
                .map(|(hex, _)| hex.clone())
        };
        if style == self.thick_style {
            return Some(Painted {
                fill: "none".into(),
                stroke: self.thick_colour.clone(),
                width: Some(self.thick_from.clone()),
            });
        }
        if let Some(hex) = first(&self.fill) {
            return Some(Painted {
                fill: hex,
                stroke: "none".into(),
                width: None,
            });
        }
        first(&self.stroke).map(|hex| Painted {
            fill: "none".into(),
            stroke: hex,
            width: None,
        })
    }
}
