//! A new shape that a drag draws: which kinds can be drawn, what they get, and how the drawing takes the new shape.
//!
//! Pattern: Registry + Factory (the existing [`ShapeKinds`]) - a kind that can be drawn says by which rule (`drawn_by`) and makes its
//! shape from the drag itself (`draw`); the registry only finds the kind and checks the rule, so a new drawable kind is one more
//! factory and nothing here changes. The defaults (style by kind, start of the id) are data.

use std::collections::{BTreeMap, HashSet};

use serde::Deserialize;

use crate::raw::{ShapeFactory, ShapeKinds};
use crate::words::unreadable;
use crate::{
    Drawing, DrawingProblem, ShapeId, ShapeKind, SharedShape, Stroke, StyleName, shape::walk,
};

const STANDARD: &str = include_str!("../data/drawn.toml");

/// A kind the frame tool can draw, and the rule word it is drawn by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawable {
    /// The kind.
    pub kind: ShapeKind,
    /// The rule word (`box` or `segment`).
    pub rule: &'static str,
    /// The freedesktop name of the icon a tool shows for the kind (data of `drawn.toml`).
    pub icon: String,
}

/// What a drawn shape gets that the drag does not say.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct DrawnDefaults {
    id_prefix: String,
    style: BTreeMap<String, String>,
    icon: BTreeMap<String, String>,
}

impl DrawnDefaults {
    /// The defaults of `data/drawn.toml`.
    pub(crate) fn standard() -> Self {
        toml::from_str(STANDARD)
            .map_err(|why| unreadable("drawn", why))
            .expect("data/drawn.toml reads")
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
                    icon: self.drawn.icon.get(f.word()).cloned().unwrap_or_default(),
                })
            })
            .collect()
    }

    /// The shape the stroke draws, with `id` and the default style of its kind.
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeKindUnknown`] for a word no kind has, [`DrawingProblem::ShapeUnplaceable`] for a kind that is not drawn
    /// by that rule (or at all), or what the kind refuses of the drag.
    pub fn draw(&self, stroke: &Stroke, id: ShapeId) -> Result<SharedShape, DrawingProblem> {
        let factory: &dyn ShapeFactory = self.factory(stroke.kind_word())?;
        if factory.drawn_by() != Some(stroke.rule_word()) {
            return Err(DrawingProblem::ShapeUnplaceable(
                stroke.kind_word().to_owned(),
            ));
        }
        factory.draw(stroke.drag(), id, self.drawn.style_of(stroke.kind_word())?)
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
