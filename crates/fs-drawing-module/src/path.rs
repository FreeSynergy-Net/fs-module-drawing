//! The shape `path`.
//!
//! Pattern: Strategy (one kind of shape behind the trait `Shape`) - a path by checked SVG path data, parsed once at the edge.

use std::sync::Arc;

use crate::raw::{RawShape, ShapeFactory, ShapeKinds};
use crate::shape::styled;
use crate::{
    DrawingProblem, PathData, Remap, Shape, ShapeId, ShapeKind, SharedShape, StyleName, Summary,
};

/// A path.
#[derive(Clone, Debug)]
pub struct Path {
    id: ShapeId,
    style: StyleName,
    data: PathData,
}

impl Path {
    /// The word of the kind.
    pub const KIND: ShapeKind = ShapeKind::named("path");

    /// A path.
    #[must_use]
    pub fn new(id: ShapeId, style: StyleName, data: PathData) -> Self {
        Self { id, style, data }
    }

    /// Its path data.
    #[must_use]
    pub fn data(&self) -> &PathData {
        &self.data
    }
}

impl Shape for Path {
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
        Some(self.data.clone())
    }

    fn raw(&self) -> RawShape {
        RawShape::of(
            Self::KIND,
            &self.id,
            &[
                ("style", self.style.to_string()),
                ("d", self.data.to_string()),
            ],
        )
    }

    fn mapped(&self, map: &Remap) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Self::new(
            self.id.clone(),
            self.style.clone(),
            self.data.mapped(map)?,
        )))
    }

    fn summary(&self) -> Summary {
        Summary::of(format!(
            "{} commands d {}{}",
            self.data.commands(),
            self.data,
            styled(self.style())
        ))
    }
}

pub(crate) struct PathFactory;

impl ShapeFactory for PathFactory {
    fn word(&self) -> &'static str {
        Path::KIND.word()
    }

    fn build(&self, raw: &RawShape, kinds: &ShapeKinds) -> Result<SharedShape, DrawingProblem> {
        Ok(Arc::new(Path::new(
            ShapeId::parse(&raw.id)?,
            raw.styled()?,
            PathData::parse(raw.need("d")?, &kinds.limits().path_bounds())?,
        )))
    }
}
