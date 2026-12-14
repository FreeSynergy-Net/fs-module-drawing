//! The rows every store of the port `Drawings` must pass. A crate that implements the port runs them on its own store.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row on a store seeded with the sample drawings; the rows say
//! what the port promises and nothing about where the drawings live. Behind the feature `conformance`.

use std::future::Future;

use crate::{Drawing, DrawingId, DrawingProblem, Drawings, PageRequest, Samples};

/// The sample drawings a store of the kit is seeded with.
#[must_use]
pub fn seed() -> Vec<Drawing> {
    Samples::standard().drawings
}

/// Runs every row; `make` gives a fresh store holding exactly the drawings it is given.
///
/// # Panics
/// A row that the store does not meet.
pub async fn run<D, F, Fut>(make: F)
where
    D: Drawings,
    F: Fn(Vec<Drawing>) -> Fut,
    Fut: Future<Output = D>,
{
    seeded_drawing_reads_back(&make(seed()).await).await;
    unknown_id_is_not_found(&make(seed()).await).await;
    list_is_paged_in_order(&make(seed()).await).await;
    shapes_come_back_in_drawing_order(&make(seed()).await).await;
}

async fn seeded_drawing_reads_back(store: &impl Drawings) {
    for drawing in seed() {
        assert_eq!(store.get(drawing.id()).await.unwrap(), drawing);
    }
}

async fn unknown_id_is_not_found(store: &impl Drawings) {
    let id = DrawingId::read("drawing-nobody-drew");
    assert_eq!(
        store.get(&id).await.err(),
        Some(DrawingProblem::NotFound(id))
    );
}

async fn list_is_paged_in_order(store: &impl Drawings) {
    let all = seed();
    let page = store.list(PageRequest { skip: 1, take: 2 }).await.unwrap();
    assert_eq!(page.total, all.len());
    assert_eq!(page.items, all[1..3]);
    let beyond = store
        .list(PageRequest { skip: 500, take: 2 })
        .await
        .unwrap();
    assert_eq!(beyond.items.len(), 0);
    assert_eq!(beyond.total, all.len());
}

async fn shapes_come_back_in_drawing_order(store: &impl Drawings) {
    let first = seed().remove(0);
    let got = store.get(first.id()).await.unwrap();
    let ids =
        |d: &Drawing| -> Vec<String> { d.shapes().iter().map(|s| s.id().to_string()).collect() };
    assert_eq!(ids(&got), ids(&first));
    assert_eq!(got.shape_count(), first.shape_count());
}
