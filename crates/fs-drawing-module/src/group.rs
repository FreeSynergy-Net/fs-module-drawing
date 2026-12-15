//! The shape `group`.
//!
//! Pattern: Composite (the node of the tree) behind the trait `Shape` - a group holds shapes of any kind, itself included; it has an
//! optional style its children may inherit (the canvas decides, the model only names it).

use std::sync::Arc;

use crate::raw::{RawShape, ShapeFactory, ShapeKinds};
use crate::shape::styled;
use crate::{DrawingProblem, Remap, Shape, ShapeId, ShapeKind, SharedShape, StyleName, Summary};

/// A group of shapes.
#[derive(Clone, Debug)]
pub struct Group {
    id: ShapeId,
    style: Option<StyleName>,
    members: Vec<SharedShape>,
}

impl Group {
    /// The word of the kind.
    pub const KIND: ShapeKind = ShapeKind::named("group");

    /// A group of `members`, in drawing order.
    #[must_use]
    pub fn new(id: ShapeId, style: Option<StyleName>, members: Vec<SharedShape>) -> Self {
        Self { id, style, members }
    }
}

impl Shape for Group {
    fn id(&self) -> &ShapeId {
        &self.id
    }

    fn kind(&self) -> ShapeKind {
        Self::KIND
    }

    fn style(&self) -> Option<&StyleName> {
        self.style.as_ref()
    }

    fn raw(&self) -> RawShape {
        let mut raw = RawShape::of(Self::KIND, &self.id, &[]);
        if let Some(style) = &self.style {
            raw.values.insert("style".to_owned(), style.to_string());
        }
        raw.children = self.members.iter().map(|m| m.raw()).collect();
        raw
    }

    fn summary(&self) -> Summary {
        Summary::of(format!(
            "{} shapes{}",
            self.members.len(),
            styled(self.style())
        ))
    }

    fn mapped(&self, map: &Remap) -> Result<SharedShape, DrawingProblem> {
        let members = self
            .members
            .iter()
            .map(|m| m.mapped(map))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Arc::new(Self::new(
            self.id.clone(),
            self.style.clone(),
            members,
        )))
    }

    fn holding(&self, members: Vec<SharedShape>) -> Option<SharedShape> {
        Some(Arc::new(Self::new(
            self.id.clone(),
            self.style.clone(),
            members,
        )))
    }

    fn children(&self) -> &[SharedShape] {
        &self.members
    }
}

pub(crate) struct GroupFactory;

impl ShapeFactory for GroupFactory {
    fn word(&self) -> &'static str {
        Group::KIND.word()
    }

    fn build(&self, raw: &RawShape, kinds: &ShapeKinds) -> Result<SharedShape, DrawingProblem> {
        let members = raw
            .children
            .iter()
            .map(|c| kinds.build(c))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Arc::new(Group::new(
            ShapeId::parse(&raw.id)?,
            raw.style()?,
            members,
        )))
    }
}
