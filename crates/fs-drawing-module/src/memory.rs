//! The drawings in memory.
//!
//! Pattern: Repository (in memory) - the first store and the one the tests use; it makes the same promises as any other.

use std::sync::Mutex;

use async_trait::async_trait;

use crate::{
    CanvasSize, Drawing, DrawingEdit, DrawingId, DrawingLimits, DrawingName, DrawingPage,
    DrawingProblem, Drawings, PageRequest, Revision, SharedShape,
};

/// Drawings in a `Vec`, in the order they were made (the sample loader seeds it).
#[derive(Debug)]
pub struct MemoryDrawings {
    inner: Mutex<Inner>,
    limits: DrawingLimits,
}

#[derive(Debug)]
struct Inner {
    made: u64,
    all: Vec<Drawing>,
}

impl MemoryDrawings {
    /// A store holding `drawings`, under the default limits.
    #[must_use]
    pub fn seeded(drawings: Vec<Drawing>) -> Self {
        Self {
            inner: Mutex::new(Inner {
                made: 0,
                all: drawings,
            }),
            limits: DrawingLimits::standard(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[async_trait]
impl Drawings for MemoryDrawings {
    async fn create(
        &self,
        name: DrawingName,
        canvas: CanvasSize,
        shapes: Vec<SharedShape>,
    ) -> Result<Drawing, DrawingProblem> {
        let mut inner = self.lock();
        inner.made += 1;
        let id = DrawingId::read(&format!("drawing-made-{}", inner.made));
        let drawing = Drawing::kept(id, name, canvas, shapes, &self.limits)?;
        inner.all.push(drawing.clone());
        Ok(drawing)
    }

    async fn get(&self, id: &DrawingId) -> Result<Drawing, DrawingProblem> {
        self.lock()
            .all
            .iter()
            .find(|d| d.id() == id)
            .cloned()
            .ok_or_else(|| DrawingProblem::NotFound(id.clone()))
    }

    async fn list(&self, page: PageRequest) -> Result<DrawingPage, DrawingProblem> {
        let inner = self.lock();
        Ok(DrawingPage {
            items: inner
                .all
                .iter()
                .skip(page.skip)
                .take(page.take)
                .cloned()
                .collect(),
            total: inner.all.len(),
        })
    }

    async fn edit(
        &self,
        id: &DrawingId,
        expect: Revision,
        change: DrawingEdit,
    ) -> Result<Drawing, DrawingProblem> {
        let mut inner = self.lock();
        let at = inner
            .all
            .iter()
            .position(|d| d.id() == id)
            .ok_or_else(|| DrawingProblem::NotFound(id.clone()))?;
        let old = &inner.all[at];
        if old.revision() != expect {
            return Err(DrawingProblem::Conflict {
                current: old.revision(),
            });
        }
        let changed = Drawing::kept_at(
            id.clone(),
            change.name.unwrap_or_else(|| old.name().clone()),
            change.canvas.unwrap_or_else(|| old.canvas().clone()),
            change.shapes.unwrap_or_else(|| old.shapes().to_vec()),
            &self.limits,
            old.revision(),
        )?
        .revised();
        inner.all[at] = changed.clone();
        Ok(changed)
    }
}
