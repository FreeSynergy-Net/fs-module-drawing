//! The one trait of everything on a drawing: `Shape`.
//!
//! Pattern: Composite (a group is a shape that holds shapes) with Strategy (each kind of shape is an object behind this trait: it says
//! what it is, how it summarises itself and what it contains; nobody outside matches over kinds). A new kind is a new object and a new
//! factory entry in [`crate::ShapeKinds`]; no existing file changes.

use std::fmt;
use std::sync::Arc;

use fs_kernel_types::Decimal;

use crate::{Bounds, DrawingProblem, PathData, RawShape, Remap, ShapeId, StyleName};

/// The word of a kind of shape (`rect`, `group`): what a form shows in its kind column and what the data names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeKind(&'static str);

impl ShapeKind {
    /// The kind of this word. Only a kind of shape makes one, with its own word.
    #[must_use]
    pub const fn named(word: &'static str) -> Self {
        Self(word)
    }

    /// The word.
    #[must_use]
    pub fn word(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for ShapeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// A short line saying what a shape is (its numbers and its style), made by the shape itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary(String);

impl Summary {
    /// A summary made by a shape.
    #[must_use]
    pub fn of(text: String) -> Self {
        Self(text)
    }

    /// The summary as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A shape on a drawing (shared, so a drawing is cheap to hand out).
pub type SharedShape = Arc<dyn Shape>;

/// Everything that can be on a drawing.
pub trait Shape: fmt::Debug + Send + Sync {
    /// The stable id.
    fn id(&self) -> &ShapeId;

    /// What kind of shape it is.
    fn kind(&self) -> ShapeKind;

    /// The style it is drawn in, by name (a group may have none and leave it to its children).
    fn style(&self) -> Option<&StyleName>;

    /// Its numbers and style in one line (exact decimals as text).
    fn summary(&self) -> Summary;

    /// The line it is drawn along, as exact path data: what hit tests and bounds read. A shape without a line of its own (a text,
    /// a group) has none.
    fn outline(&self) -> Option<PathData> {
        None
    }

    /// The shape as the data files write it (the form `ShapeKinds::build` reads), so a store keeps it and a reader makes the same
    /// shape again.
    fn raw(&self) -> RawShape;

    /// Every number the shape holds (coordinates and extents), so the rules can check them.
    fn numbers(&self) -> Vec<Decimal> {
        Vec::new()
    }

    /// The shapes inside (only a group has some).
    fn children(&self) -> &[SharedShape] {
        &[]
    }

    /// The exact box around the shape when it knows it by its own numbers (a path and a text do not: the engine finds theirs);
    /// a group has one when every shape in it has.
    fn frame(&self) -> Option<Bounds> {
        let mut found: Option<Bounds> = None;
        for child in self.children() {
            let inner = child.frame()?;
            found = Some(found.map_or(inner.clone(), |b| b.union(&inner)));
        }
        found
    }

    /// The same shape with every place and length of it carried through `map` (a move, a resize, or both). A kind that cannot
    /// be carried says so.
    ///
    /// # Errors
    /// [`DrawingProblem::ShapeUnplaceable`] for a kind that does not take a map, or what an exact number refuses.
    fn mapped(&self, _map: &Remap) -> Result<SharedShape, DrawingProblem> {
        Err(DrawingProblem::ShapeUnplaceable(self.id().to_string()))
    }

    /// The same shape holding `members` instead of its own (only a group holds some); `None` for a shape that holds none.
    fn holding(&self, _members: Vec<SharedShape>) -> Option<SharedShape> {
        None
    }

    /// How many shapes this one is, itself and everything inside.
    fn count(&self) -> usize {
        1 + self.children().iter().map(|c| c.count()).sum::<usize>()
    }

    /// How deep it nests: 1 for a shape without children.
    fn depth(&self) -> usize {
        1 + self.children().iter().map(|c| c.depth()).max().unwrap_or(0)
    }

    /// Whether `other` is the same shape with the same content (kind, id, style, numbers, children).
    fn same_as(&self, other: &dyn Shape) -> bool {
        let (mine, theirs) = (self.children(), other.children());
        self.id() == other.id()
            && self.kind() == other.kind()
            && self.style() == other.style()
            && self.summary() == other.summary()
            && mine.len() == theirs.len()
            && mine.iter().zip(theirs).all(|(a, b)| a.same_as(b.as_ref()))
    }
}

/// Calls `seen` for `shape` and every shape inside it, in drawing order (parents before their children).
pub fn walk(shape: &dyn Shape, seen: &mut dyn FnMut(&dyn Shape)) {
    seen(shape);
    for child in shape.children() {
        walk(child.as_ref(), seen);
    }
}

pub(crate) fn styled(style: Option<&StyleName>) -> String {
    style.map_or_else(String::new, |s| format!(" style {s}"))
}
