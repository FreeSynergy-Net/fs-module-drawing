//! The port of the drawings: what the module needs from a store, and nothing about where the drawings live.
//!
//! Pattern: Repository - one async trait; the memory store (and, later, the object-model store) stand behind it. No create, edit or
//! delete yet (cards in the checklist).

use async_trait::async_trait;

use crate::{Drawing, DrawingId, DrawingProblem};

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

/// The store of drawings. Every call is one unit.
#[async_trait]
pub trait Drawings: Send + Sync {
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
