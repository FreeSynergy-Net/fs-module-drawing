//! A new shape that a drag draws: which kinds can be drawn, what they get, and how the drawing takes the new shape.
//!
//! Pattern: Registry + Factory (the existing [`ShapeKinds`]) - a kind that can be drawn says by which rule (`drawn_by`) and makes its
//! shape from the drag itself (`draw`); the registry only finds the kind and checks the rule, so a new drawable kind is one more
//! factory and nothing here changes. The defaults (style by kind, start of the id) are data.

use std::collections::{BTreeMap, HashSet};

use serde::Deserialize;

use fs_kernel_types::IconName;

use crate::raw::{ShapeFactory, ShapeKinds};
use crate::words::unreadable;
use crate::{
    Drag, Drawing, DrawingProblem, FrameRule, ShapeId, ShapeKind, SharedShape, Stroke, StyleName,
    shape::walk,
};

const STANDARD: &str = include_str!("../data/drawn.toml");

/// A kind the frame tool can draw, the rule it is drawn by and the icon a tool shows for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawable {
    /// The kind.
    pub kind: ShapeKind,
    /// The rule it is drawn by.
    pub rule: FrameRule,
    /// The icon (data of `drawn.toml`); `None` when the data has no line for the kind.
    pub icon: Option<IconName>,
}

/// What a drawn shape gets that the drag does not say.
pub(crate) struct DrawnDefaults {
    id_prefix: String,
    style: BTreeMap<String, String>,
    icon: BTreeMap<String, IconName>,
}

/// The file as written, before the icon names are checked.
#[derive(Deserialize)]
struct Written {
    id_prefix: String,
    style: BTreeMap<String, String>,
    #[serde(default)]
    icon: BTreeMap<String, String>,
}

impl DrawnDefaults {
    /// The defaults of `data/drawn.toml`.
    pub(crate) fn standard() -> Self {
        Self::read(STANDARD).expect("data/drawn.toml reads")
    }

    /// The defaults of a text (TOML); an icon name that does not parse refuses the whole text.
    ///
    /// # Errors
    /// [`DrawingProblem::Data`] when the text does not read, [`DrawingProblem::IconNameBad`] for a bad icon name.
    pub(crate) fn read(text: &str) -> Result<Self, DrawingProblem> {
        let written: Written = toml::from_str(text).map_err(|why| unreadable("drawn", why))?;
        let icon = written
            .icon
            .iter()
            .map(|(kind, name)| {
                Ok((
                    kind.clone(),
                    IconName::parse(name)
                        .map_err(|e| DrawingProblem::IconNameBad(e.code().to_owned()))?,
                ))
            })
            .collect::<Result<_, DrawingProblem>>()?;
        Ok(Self {
            id_prefix: written.id_prefix,
            style: written.style,
            icon,
        })
    }

    fn style_of(&self, kind: &str) -> Result<StyleName, DrawingProblem> {
        let name = self
            .style
            .get(kind)
            .ok_or_else(|| DrawingProblem::ShapeFieldMissing(format!("style of {kind}")))?;
        StyleName::parse(name)
    }
}

impl ShapeKinds {
    /// The kinds a drag can draw, each with its rule word (what a module declares to the canvas).
    #[must_use]
    pub fn drawable(&self) -> Vec<Drawable> {
        self.factories()
            .filter_map(|f| {
                f.drawn_by().map(|rule| Drawable {
                    kind: ShapeKind::named(f.word()),
                    rule,
                    icon: self.drawn.icon.get(f.word()).cloned(),
                })
            })
            .collect()
    }

    /// The stroke of a kind word, a rule word and a drag (the outer edge: the words are checked here once).
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeKindUnknown`], [`DrawingProblem::FrameRuleUnknown`], or [`DrawingProblem::ShapeUnplaceable`] for a kind
    /// that is not drawn by that rule (or at all).
    pub fn stroke(&self, kind: &str, rule: &str, drag: Drag) -> Result<Stroke, DrawingProblem> {
        let kind = kind.trim();
        let factory = self.factory(kind)?;
        let rule = FrameRule::parse(rule)?;
        if factory.drawn_by() != Some(rule) {
            return Err(DrawingProblem::ShapeUnplaceable(kind.to_owned()));
        }
        Ok(Stroke::of(ShapeKind::named(factory.word()), rule, drag))
    }

    /// The shape the stroke draws, with `id` and the default style of its kind.
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeKindUnknown`] when the kind is not of this registry, [`DrawingProblem::ShapeUnplaceable`] for a kind that
    /// is not drawn by that rule, or what the kind refuses of the drag.
    pub fn draw(&self, stroke: &Stroke, id: ShapeId) -> Result<SharedShape, DrawingProblem> {
        let word = stroke.kind().word();
        let factory: &dyn ShapeFactory = self.factory(word)?;
        if factory.drawn_by() != Some(stroke.rule()) {
            return Err(DrawingProblem::ShapeUnplaceable(word.to_owned()));
        }
        factory.draw(stroke.drag(), id, self.drawn.style_of(word)?)
    }
}

impl Drawing {
    /// A shape id no shape of the drawing (inside groups too) has: the prefix of the data and the first free number.
    fn free_shape_id(&self, kinds: &ShapeKinds) -> Result<ShapeId, DrawingProblem> {
        let mut used = HashSet::new();
        for shape in self.shapes() {
            walk(shape.as_ref(), &mut |s| {
                used.insert(s.id().to_string());
            });
        }
        let prefix = &kinds.drawn.id_prefix;
        (1..=used.len() + 1)
            .map(|n| format!("{prefix}-{n}"))
            .find(|id| !used.contains(id))
            .map_or(Err(DrawingProblem::ShapeIdBad), |id| ShapeId::parse(&id))
    }

    /// The shapes of the drawing with the shape `stroke` draws at the end, and its id.
    ///
    /// # Errors
    /// What [`ShapeKinds::draw`] refuses.
    pub fn with_shape_drawn(
        &self,
        kinds: &ShapeKinds,
        stroke: &Stroke,
    ) -> Result<(Vec<SharedShape>, ShapeId), DrawingProblem> {
        let id = self.free_shape_id(kinds)?;
        let mut shapes = self.shapes().to_vec();
        shapes.push(kinds.draw(stroke, id.clone())?);
        Ok((shapes, id))
    }
}
