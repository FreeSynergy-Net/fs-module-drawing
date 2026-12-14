//! The shape `ellipse`.
//!
//! Pattern: Strategy (one kind of shape behind the trait `Shape`) - an ellipse by its centre and its two radii.

use std::sync::Arc;

use crate::raw::{RawShape, ShapeFactory, ShapeKinds};
use crate::shape::styled;
use crate::{
    DrawingProblem, Extent, Point, Shape, ShapeId, ShapeKind, SharedShape, StyleName, Summary,
};

/// An ellipse.
#[derive(Clone, Debug)]
pub struct Ellipse {
    id: ShapeId,
    style: StyleName,
    center: Point,
    radii: Extent,
}

impl Ellipse {
    /// The word of the kind.
    pub const KIND: ShapeKind = ShapeKind::named("ellipse");

    /// An ellipse.
    #[must_use]
    pub fn new(id: ShapeId, style: StyleName, center: Point, radii: Extent) -> Self {
        Self {
            id,
            style,
            center,
            radii,
        }
    }
}

impl Shape for Ellipse {
    fn id(&self) -> &ShapeId {
        &self.id
    }

    fn kind(&self) -> ShapeKind {
        Self::KIND
    }

    fn style(&self) -> Option<&StyleName> {
        Some(&self.style)
    }

    fn summary(&self) -> Summary {
        Summary::of(format!(
            "at {} radii {}{}",
            self.center,
            self.radii,
            styled(self.style())
        ))
    }
}

pub(crate) struct EllipseFactory;

impl ShapeFactory for EllipseFactory {
    fn word(&self) -> &'static str {
        Ellipse::KIND.word()
    }

    fn build(&self, raw: &RawShape, _: &ShapeKinds) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Ellipse::new(
            ShapeId::parse(&raw.id)?,
            raw.styled()?,
            Point::read(raw.need("cx")?, raw.need("cy")?)?,
            Extent::read(raw.need("rx")?, raw.need("ry")?)?,
        )))
    }
}
