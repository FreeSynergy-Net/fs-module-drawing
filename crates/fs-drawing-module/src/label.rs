//! The shape `text`.
//!
//! Pattern: Strategy (one kind of shape behind the trait `Shape`) - a text object placed at a point; the font is a style NAME, the words
//! are a text object with all languages inside (never one string).

use std::sync::Arc;

use fs_kernel_types::{BasicValue as _, Decimal, Language, LanguageChain, Line, Text};

use crate::raw::{RawShape, ShapeFactory, ShapeKinds};
use crate::shape::styled;
use crate::{
    DrawingProblem, Point, Remap, Shape, ShapeId, ShapeKind, SharedShape, StyleName, Summary,
};

/// A text on the drawing.
#[derive(Clone, Debug)]
pub struct Label {
    id: ShapeId,
    style: StyleName,
    font: StyleName,
    at: Point,
    words: Line,
}

impl Label {
    /// The word of the kind.
    pub const KIND: ShapeKind = ShapeKind::named("text");

    /// A text at `at`, drawn in `style` with the font named `font`.
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeFieldMissing`] when the text object holds no language.
    pub fn new(
        id: ShapeId,
        style: StyleName,
        font: StyleName,
        at: Point,
        words: Line,
    ) -> Result<Self, DrawingProblem> {
        if words.is_empty() {
            return Err(DrawingProblem::ShapeFieldMissing("text".to_owned()));
        }
        Ok(Self {
            id,
            style,
            font,
            at,
            words,
        })
    }

    /// The text object.
    #[must_use]
    pub fn words(&self) -> &Line {
        &self.words
    }

    fn shown(&self) -> String {
        let english = LanguageChain::new(Language::parse("en").into_iter().collect());
        self.words
            .show(&english)
            .value()
            .map(|t| t.canonical())
            .unwrap_or_default()
    }
}

impl Shape for Label {
    fn id(&self) -> &ShapeId {
        &self.id
    }

    fn kind(&self) -> ShapeKind {
        Self::KIND
    }

    fn style(&self) -> Option<&StyleName> {
        Some(&self.style)
    }

    fn numbers(&self) -> Vec<Decimal> {
        vec![*self.at.x(), *self.at.y()]
    }

    fn raw(&self) -> RawShape {
        let mut raw = RawShape::of(
            Self::KIND,
            &self.id,
            &[
                ("style", self.style.to_string()),
                ("font", self.font.to_string()),
                ("x", self.at.x().to_string()),
                ("y", self.at.y().to_string()),
            ],
        );
        for language in self.words.languages().flatten() {
            if let Some(text) = self
                .words
                .show(&LanguageChain::new(vec![language.clone()]))
                .value()
            {
                raw.text.insert(language.canonical(), text.canonical());
            }
        }
        raw
    }

    fn mapped(&self, map: &Remap) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Self {
            at: map.point(&self.at)?,
            ..self.clone()
        }))
    }

    fn summary(&self) -> Summary {
        Summary::of(format!(
            "\"{}\" at {} font {}{}",
            self.shown(),
            self.at,
            self.font,
            styled(self.style())
        ))
    }
}

pub(crate) struct TextFactory;

impl ShapeFactory for TextFactory {
    fn word(&self) -> &'static str {
        Label::KIND.word()
    }

    fn build(&self, raw: &RawShape, kinds: &ShapeKinds) -> Result<SharedShape, DrawingProblem> {
        let mut words = Line::default();
        for (language, text) in &raw.text {
            if text.len() > kinds.limits().max_text_bytes() {
                return Err(DrawingProblem::TextTooLong);
            }
            words.set(Some(Language::parse(language)?), Text::parse(text)?);
        }
        Ok(Arc::new(Label::new(
            ShapeId::parse(&raw.id)?,
            raw.styled()?,
            StyleName::parse(raw.need("font")?)?,
            Point::read(raw.need("x")?, raw.need("y")?)?,
            words,
        )?))
    }
}
