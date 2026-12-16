//! The shape `ellipse`.
//!
//! Pattern: Strategy (one kind of shape behind the trait `Shape`) - an ellipse by its centre and its two radii.

use std::sync::Arc;

use fs_kernel_types::Decimal;

use crate::outline;
use crate::raw::{RawShape, ShapeFactory, ShapeKinds};
use crate::shape::styled;
use crate::{
    Bounds, Drag, DrawingProblem, Extent, FrameRule, PathData, Point, Remap, Shape, ShapeId,
    ShapeKind, SharedShape, StyleName, Summary, exact,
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

    fn outline(&self) -> Option<PathData> {
        outline::of_ellipse(&self.center, &self.radii)
    }

    fn numbers(&self) -> Vec<Decimal> {
        outline::frame_numbers(&self.center, &self.radii)
    }

    fn raw(&self) -> RawShape {
        RawShape::of(
            Self::KIND,
            &self.id,
            &[
                ("style", self.style.to_string()),
                ("cx", self.center.x().to_string()),
                ("cy", self.center.y().to_string()),
                ("rx", self.radii.width().to_string()),
                ("ry", self.radii.height().to_string()),
            ],
        )
    }

    fn frame(&self) -> Option<Bounds> {
        outline::frame_around(&self.center, &self.radii)
    }

    fn mapped(&self, map: &Remap) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Ellipse::new(
            self.id.clone(),
            self.style.clone(),
            map.point(&self.center)?,
            Extent::exact(
                map.across(self.radii.width())?,
                map.down(self.radii.height())?,
            )?,
        )))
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
        let radii = Extent::exact(
            exact::plain(&exact::half(extent.width())?)?,
            exact::plain(&exact::half(extent.height())?)?,
        )?;
        let center = Point::exact(
            exact::plain(&exact::sum(origin.x(), radii.width())?)?,
            exact::plain(&exact::sum(origin.y(), radii.height())?)?,
        );
        Ok(Arc::new(Ellipse::new(id, style, center, radii)))
    }
}
