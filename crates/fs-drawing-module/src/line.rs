//! The shape `line`.
//!
//! Pattern: Strategy (one kind of shape behind the trait `Shape`) - a straight line from one point to another.

use std::sync::Arc;

use fs_kernel_types::Decimal;

use crate::outline;
use crate::raw::{RawShape, ShapeFactory, ShapeKinds};
use crate::shape::styled;
use crate::{
    Bounds, Drag, DrawingProblem, FrameRule, PathData, Point, Remap, Shape, ShapeId, ShapeKind,
    SharedShape, StyleName, Summary,
};

/// A straight line.
#[derive(Clone, Debug)]
pub struct Segment {
    id: ShapeId,
    style: StyleName,
    from: Point,
    to: Point,
}

impl Segment {
    /// The word of the kind.
    pub const KIND: ShapeKind = ShapeKind::named("line");

    /// A line from `from` to `to`.
    #[must_use]
    pub fn new(id: ShapeId, style: StyleName, from: Point, to: Point) -> Self {
        Self {
            id,
            style,
            from,
            to,
        }
    }
}

impl Shape for Segment {
    fn id(&self) -> &ShapeId {
        &self.id
    }

    fn kind(&self) -> ShapeKind {
        Self::KIND
    }

    fn style(&self) -> Option<&StyleName> {
        Some(&self.style)
    }

    fn outline(&self) -> Option<PathData> {
        outline::of_segment(&self.from, &self.to)
    }

    fn numbers(&self) -> Vec<Decimal> {
        vec![*self.from.x(), *self.from.y(), *self.to.x(), *self.to.y()]
    }

    fn raw(&self) -> RawShape {
        RawShape::of(
            Self::KIND,
            &self.id,
            &[
                ("style", self.style.to_string()),
                ("x1", self.from.x().to_string()),
                ("y1", self.from.y().to_string()),
                ("x2", self.to.x().to_string()),
                ("y2", self.to.y().to_string()),
            ],
        )
    }

    fn frame(&self) -> Option<Bounds> {
        outline::frame_between(&self.from, &self.to)
    }

    fn mapped(&self, map: &Remap) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Segment::new(
            self.id.clone(),
            self.style.clone(),
            map.point(&self.from)?,
            map.point(&self.to)?,
        )))
    }

    fn summary(&self) -> Summary {
        Summary::of(format!(
            "from {} to {}{}",
            self.from,
            self.to,
            styled(self.style())
        ))
    }
}

pub(crate) struct SegmentFactory;

impl ShapeFactory for SegmentFactory {
    fn word(&self) -> &'static str {
        Segment::KIND.word()
    }

    fn build(&self, raw: &RawShape, _: &ShapeKinds) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Segment::new(
            ShapeId::parse(&raw.id)?,
            raw.styled()?,
            Point::read(raw.need("x1")?, raw.need("y1")?)?,
            Point::read(raw.need("x2")?, raw.need("y2")?)?,
        )))
    }

    fn drawn_by(&self) -> Option<FrameRule> {
        Some(FrameRule::Segment)
    }

    fn draw(
        &self,
        drag: &Drag,
        id: ShapeId,
        style: StyleName,
    ) -> Result<SharedShape, DrawingProblem> {
        let (from, to) = drag.line()?;
        Ok(Arc::new(Segment::new(id, style, from, to)))
    }
}
