//! The port of the drawings: what the module needs from a store, and nothing about where the drawings live.
//!
//! Pattern: Repository - one async trait; the memory store and the object-model store (`fs-drawing-store`) stand behind it. A
//! stale edit is the `Conflict` of the compare-and-set. No delete yet: it comes as the AS2 `Delete` with the trash (card).

use async_trait::async_trait;

use crate::{CanvasSize, Drawing, DrawingId, DrawingName, DrawingProblem, Revision, SharedShape};

/// One page of a list: where it starts and how many at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageRequest {
    /// How many drawings to skip.
    pub skip: usize,
    /// How many to give at most.
    pub take: usize,
}

/// A page of drawings and how many there are in all.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingPage {
    /// The drawings of the page, in the order they were made.
    pub items: Vec<Drawing>,
    /// All drawings of the store.
    pub total: usize,
}

/// What an edit changes: each part that is `Some` replaces the one the drawing has, the others stay.
#[derive(Clone, Debug, Default)]
pub struct DrawingEdit {
    /// A new name.
    pub name: Option<DrawingName>,
    /// A new canvas.
    pub canvas: Option<CanvasSize>,
    /// The shapes, all of them (the drawing order is the order given).
    pub shapes: Option<Vec<SharedShape>>,
}

/// The store of drawings. Every call is one unit.
#[async_trait]
pub trait Drawings: Send + Sync {
    /// Makes a drawing; its revision is the first. The store makes the id and keeps the rules of the module.
    ///
    /// # Errors
    /// What the rules refuse ([`DrawingProblem::TooManyShapes`] ...), or what the store cannot take.
    async fn create(
        &self,
        name: DrawingName,
        canvas: CanvasSize,
        shapes: Vec<SharedShape>,
    ) -> Result<Drawing, DrawingProblem>;

    /// Changes a drawing if it is still at the revision `expect`.
    ///
    /// # Errors
    /// [`DrawingProblem::NotFound`], [`DrawingProblem::Conflict`] with the revision now (nothing is changed), or what the rules refuse.
    async fn edit(
        &self,
        id: &DrawingId,
        expect: Revision,
        change: DrawingEdit,
    ) -> Result<Drawing, DrawingProblem>;

    /// One drawing.
    ///
    /// # Errors
    /// [`DrawingProblem::NotFound`].
    async fn get(&self, id: &DrawingId) -> Result<Drawing, DrawingProblem>;

    /// A page of drawings.
    ///
    /// # Errors
    /// What the store cannot read.
    async fn list(&self, page: PageRequest) -> Result<DrawingPage, DrawingProblem>;
}
