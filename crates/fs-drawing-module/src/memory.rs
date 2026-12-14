//! The drawings in memory.
//!
//! Pattern: Repository (in memory) - the first store and the one the tests use; it makes the same promises as any other.

use async_trait::async_trait;

use crate::{Drawing, DrawingId, DrawingPage, DrawingProblem, Drawings, PageRequest};

/// Drawings in a `Vec`, in the order they were given (the sample loader seeds it).
#[derive(Debug)]
pub struct MemoryDrawings {
    all: Vec<Drawing>,
}

impl MemoryDrawings {
    /// A store holding `drawings`.
    #[must_use]
    pub fn seeded(drawings: Vec<Drawing>) -> Self {
        Self { all: drawings }
    }
}

#[async_trait]
impl Drawings for MemoryDrawings {
    async fn get(&self, id: &DrawingId) -> Result<Drawing, DrawingProblem> {
        self.all
            .iter()
            .find(|d| d.id() == id)
            .cloned()
            .ok_or_else(|| DrawingProblem::NotFound(id.clone()))
    }

    async fn list(&self, page: PageRequest) -> Result<DrawingPage, DrawingProblem> {
        Ok(DrawingPage {
            items: self
                .all
                .iter()
                .skip(page.skip)
                .take(page.take)
                .cloned()
                .collect(),
            total: self.all.len(),
        })
    }
}
