//! A shape as the data files write it, and the registry that makes shape objects from it.
//!
//! Pattern: Registry + Factory - the ONE place where a word of the data (`rect`) becomes an object is [`ShapeKinds`]; every kind brings
//! its own [`ShapeFactory`]. The values of a shape are plain text in the data (exact numbers as text, styles by name) and are checked
//! into value objects by the factory (parse, do not validate).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::drawn::DrawnDefaults;
use crate::words::unreadable;
use crate::{
    Drag, DrawingLimits, DrawingProblem, FrameRule, ShapeId, ShapeKind, SharedShape, StyleName,
};

/// One shape entry of a data file.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct RawShape {
    pub(crate) kind: String,
    pub(crate) id: String,
    /// The text of a text shape, one entry per language.
    #[serde(default)]
    pub(crate) text: BTreeMap<String, String>,
    /// The shapes of a group.
    #[serde(default)]
    pub(crate) children: Vec<RawShape>,
    /// Every other value (`x`, `y`, `width`, `d`, `style`, ...), as text.
    #[serde(flatten)]
    pub(crate) values: BTreeMap<String, String>,
}

impl RawShape {
    /// The data of a shape of `kind` with `id`, and the values it needs given as (name, text) pairs.
    pub(crate) fn of(kind: ShapeKind, id: &ShapeId, values: &[(&str, String)]) -> Self {
        Self {
            kind: kind.word().to_owned(),
            id: id.to_string(),
            text: BTreeMap::new(),
            children: Vec::new(),
            values: values
                .iter()
                .map(|(name, text)| ((*name).to_owned(), text.clone()))
                .collect(),
        }
    }

    /// A value the kind needs.
    pub(crate) fn need(&self, name: &str) -> Result<&str, DrawingProblem> {
        self.values
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| DrawingProblem::ShapeFieldMissing(name.to_owned()))
    }

    /// The style of a shape, if the data names one.
    pub(crate) fn style(&self) -> Result<Option<StyleName>, DrawingProblem> {
        self.values
            .get("style")
            .map(|s| StyleName::parse(s))
            .transpose()
    }

    /// The style of a shape that must have one.
    pub(crate) fn styled(&self) -> Result<StyleName, DrawingProblem> {
        StyleName::parse(self.need("style")?)
    }
}

/// How one kind of shape is made from its data.
pub(crate) trait ShapeFactory: Send + Sync {
    /// The word of the kind in the data.
    fn word(&self) -> &'static str;

    /// The shape object of `raw`; `kinds` makes the children of a group.
    fn build(&self, raw: &RawShape, kinds: &ShapeKinds) -> Result<SharedShape, DrawingProblem>;

    /// The rule a drag draws this kind by (`box`, `segment`); `None` = a drag cannot draw it.
    fn drawn_by(&self) -> Option<FrameRule> {
        None
    }

    /// The shape of this kind a drag draws.
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeUnplaceable`] for a kind that is not drawn by a drag, or what the drag refuses.
    fn draw(
        &self,
        _drag: &Drag,
        id: ShapeId,
        _style: StyleName,
    ) -> Result<SharedShape, DrawingProblem> {
        Err(DrawingProblem::ShapeUnplaceable(id.to_string()))
    }
}

/// The kinds of shape the module knows, and the rules shapes are made under.
pub struct ShapeKinds {
    factories: Vec<Box<dyn ShapeFactory>>,
    limits: DrawingLimits,
    pub(crate) drawn: DrawnDefaults,
}

impl ShapeKinds {
    /// The kinds of the module: rect, ellipse, diamond, line, path, text, group.
    #[must_use]
    pub fn standard(limits: DrawingLimits) -> Self {
        Self {
            factories: vec![
                Box::new(crate::rect::RectFactory),
                Box::new(crate::ellipse::EllipseFactory),
                Box::new(crate::diamond::DiamondFactory),
                Box::new(crate::line::SegmentFactory),
                Box::new(crate::path::PathFactory),
                Box::new(crate::label::TextFactory),
                Box::new(crate::group::GroupFactory),
            ],
            limits,
            drawn: DrawnDefaults::standard(),
        }
    }

    pub(crate) fn factories(&self) -> impl Iterator<Item = &dyn ShapeFactory> {
        self.factories.iter().map(AsRef::as_ref)
    }

    pub(crate) fn factory(&self, word: &str) -> Result<&dyn ShapeFactory, DrawingProblem> {
        self.factories()
            .find(|f| f.word() == word)
            .ok_or_else(|| DrawingProblem::ShapeKindUnknown(word.to_owned()))
    }

    /// The rules shapes are made under.
    #[must_use]
    pub fn limits(&self) -> &DrawingLimits {
        &self.limits
    }

    /// The shapes of a text in the form of the data files: `[[shape]]` entries (TOML, the import form), in drawing order.
    ///
    /// # Errors
    /// [`DrawingProblem::Data`] when the text does not read, or what [`Self::build`] refuses.
    pub fn read(&self, text: &str) -> Result<Vec<SharedShape>, DrawingProblem> {
        #[derive(Deserialize)]
        struct Listed {
            #[serde(default)]
            shape: Vec<RawShape>,
        }
        let listed: Listed = toml::from_str(text).map_err(|why| unreadable("shapes", why))?;
        listed.shape.iter().map(|raw| self.build(raw)).collect()
    }

    /// The shape object of one data entry.
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeKindUnknown`], or what the kind refuses of the values.
    pub fn build(&self, raw: &RawShape) -> Result<SharedShape, DrawingProblem> {
        self.factory(&raw.kind)?.build(raw, self)
    }
}
