//! The shape `diamond`.
//!
//! Pattern: Strategy (one kind of shape behind the trait `Shape`) - a diamond (a rhombus) inside the frame given by its top-left corner and its extent: it touches the middle of each side.

use std::sync::Arc;

use fs_kernel_types::Decimal;

use crate::outline;
use crate::raw::{RawShape, ShapeFactory, ShapeKinds};
use crate::shape::styled;
use crate::{
    Bounds, Drag, DrawingProblem, Extent, FrameRule, PathData, Point, Remap, Shape, ShapeId,
    ShapeKind, SharedShape, StyleName, Summary,
};

/// A diamond.
#[derive(Clone, Debug)]
pub struct Diamond {
    id: ShapeId,
    style: StyleName,
    origin: Point,
    extent: Extent,
}

impl Diamond {
    /// The word of the kind.
    pub const KIND: ShapeKind = ShapeKind::named("diamond");

    /// A diamond.
    #[must_use]
    pub fn new(id: ShapeId, style: StyleName, origin: Point, extent: Extent) -> Self {
        Self {
            id,
            style,
            origin,
            extent,
        }
    }
}

impl Shape for Diamond {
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
        outline::of_frame(&self.origin, &self.extent, true)
    }

    fn numbers(&self) -> Vec<Decimal> {
        outline::frame_numbers(&self.origin, &self.extent)
    }

    fn raw(&self) -> RawShape {
        RawShape::of(
            Self::KIND,
            &self.id,
            &[
                ("style", self.style.to_string()),
                ("x", self.origin.x().to_string()),
                ("y", self.origin.y().to_string()),
                ("width", self.extent.width().to_string()),
                ("height", self.extent.height().to_string()),
            ],
        )
    }

    fn frame(&self) -> Option<Bounds> {
        outline::frame_of(&self.origin, &self.extent)
    }

    fn mapped(&self, map: &Remap) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Diamond::new(
            self.id.clone(),
            self.style.clone(),
            map.point(&self.origin)?,
            Extent::exact(
                map.across(self.extent.width())?,
                map.down(self.extent.height())?,
            )?,
        )))
    }

    fn summary(&self) -> Summary {
        Summary::of(format!(
            "at {} size {}{}",
            self.origin,
            self.extent,
            styled(self.style())
        ))
    }
}

pub(crate) struct DiamondFactory;

impl ShapeFactory for DiamondFactory {
    fn word(&self) -> &'static str {
        Diamond::KIND.word()
    }

    fn build(&self, raw: &RawShape, _: &ShapeKinds) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Diamond::new(
            ShapeId::parse(&raw.id)?,
            raw.styled()?,
            Point::read(raw.need("x")?, raw.need("y")?)?,
            Extent::read(raw.need("width")?, raw.need("height")?)?,
        )))
    }

    fn drawn_by(&self) -> Option<FrameRule> {
        Some(FrameRule::Box)
    }

    fn draw(
        &self,
        drag: &Drag,
        id: ShapeId,
        style: StyleName,
    ) -> Result<SharedShape, DrawingProblem> {
        let (origin, extent) = drag.spanned_box()?;
        Ok(Arc::new(Diamond::new(id, style, origin, extent)))
    }
}
