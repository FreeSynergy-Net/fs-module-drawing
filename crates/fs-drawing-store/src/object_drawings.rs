//! The port `Drawings` over any store of `fs-objects`.
//!
//! Pattern: Repository (over the object model) - behind the same port as the memory store; the compare-and-set of the edit is the
//! `expect` of the store's `write_by`, so a revision is never kept twice. The rules of the module are checked BEFORE anything is
//! written, so a stored drawing always keeps them.

use std::sync::Arc;

use async_trait::async_trait;
use fs_drawing_module::{
    CanvasSize, Drawing, DrawingEdit, DrawingId, DrawingLimits, DrawingName, DrawingPage,
    DrawingProblem, Drawings, PageRequest, Revision, SharedShape,
};
use fs_objects::{By, Order, Outcome, Query, Store, StoredObject, Write};

use crate::mapping::{OBJECT_TYPE, content_of, drawing_of, object_id, object_of, problem_of};

/// The drawings of one person in an object store; every call acts as `by`.
pub struct ObjectDrawings<S> {
    store: Arc<S>,
    by: By,
    limits: DrawingLimits,
}

impl<S: Store> ObjectDrawings<S> {
    /// The drawings in `store`, written as `by` (the actor and the owner of what is made), under the default limits.
    #[must_use]
    pub fn new(store: Arc<S>, by: By) -> Self {
        Self::with_limits(store, by, DrawingLimits::standard())
    }

    /// The same under the given limits (a settings profile later).
    #[must_use]
    pub fn with_limits(store: Arc<S>, by: By, limits: DrawingLimits) -> Self {
        Self { store, by, limits }
    }

    async fn read(&self, id: &DrawingId) -> Result<StoredObject, DrawingProblem> {
        self.store
            .get(object_id(id)?)
            .await
            .map_err(|e| problem_of(&e))?
            .ok_or_else(|| DrawingProblem::NotFound(id.clone()))
    }

    async fn write(
        &self,
        object: StoredObject,
        expect: Option<u64>,
    ) -> Result<Outcome, DrawingProblem> {
        self.store
            .write_by(&self.by, vec![Write::Put { object, expect }])
            .await
            .map_err(|e| problem_of(&e))
    }

    fn listing() -> Query {
        Query::new()
            .of_type(OBJECT_TYPE)
            .ordered(Order::PublishedAsc)
    }
}

#[async_trait]
impl<S: Store> Drawings for ObjectDrawings<S> {
    async fn create(
        &self,
        name: DrawingName,
        canvas: CanvasSize,
        shapes: Vec<SharedShape>,
    ) -> Result<Drawing, DrawingProblem> {
        let object = object_of(&name, &canvas, &shapes);
        let id = DrawingId::read(&object.envelope.id.to_string());
        // The rules first: nothing is written that a reader could not read back.
        Drawing::kept(id.clone(), name, canvas, shapes, &self.limits)?;
        match self.write(object, None).await? {
            Outcome::Done(_) => self.get(&id).await,
            _ => Err(DrawingProblem::Unavailable(
                "the store did not take the new drawing".to_owned(),
            )),
        }
    }

    async fn get(&self, id: &DrawingId) -> Result<Drawing, DrawingProblem> {
        drawing_of(&self.read(id).await?, &self.limits)
    }

    async fn list(&self, page: PageRequest) -> Result<DrawingPage, DrawingProblem> {
        let rows = self
            .store
            .query(&Self::listing().offset(page.skip).limit(page.take))
            .await
            .map_err(|e| problem_of(&e))?;
        let total = self
            .store
            .count(&Self::listing())
            .await
            .map_err(|e| problem_of(&e))?;
        let items = rows
            .iter()
            .map(|o| drawing_of(o, &self.limits))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(DrawingPage { items, total })
    }

    async fn edit(
        &self,
        id: &DrawingId,
        expect: Revision,
        change: DrawingEdit,
    ) -> Result<Drawing, DrawingProblem> {
        let mut object = self.read(id).await?;
        let old = drawing_of(&object, &self.limits)?;
        if old.revision() != expect {
            return Err(DrawingProblem::Conflict {
                current: old.revision(),
            });
        }
        let name = change.name.unwrap_or_else(|| old.name().clone());
        let canvas = change.canvas.unwrap_or_else(|| old.canvas().clone());
        let shapes = change.shapes.unwrap_or_else(|| old.shapes().to_vec());
        Drawing::kept(
            id.clone(),
            name.clone(),
            canvas.clone(),
            shapes.clone(),
            &self.limits,
        )?;
        object.content = content_of(&name, &canvas, &shapes);
        match self.write(object, Some(expect.number())).await? {
            Outcome::Done(_) => self.get(id).await,
            Outcome::Conflict { .. } => Err(DrawingProblem::Conflict {
                current: self.get(id).await?.revision(),
            }),
            Outcome::Gone => Err(DrawingProblem::NotFound(id.clone())),
            _ => Err(DrawingProblem::Unavailable(
                "the store did not take the edit".to_owned(),
            )),
        }
    }
}
