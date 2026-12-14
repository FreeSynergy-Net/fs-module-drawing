//! The rows every store of the port `Drawings` must pass. A crate that implements the port runs them on its own store.
//!
//! Pattern: Conformance Kit (Template Method) - one function runs every row on a store seeded with the sample drawings; the rows say
//! what the port promises and nothing about where the drawings live. Behind the feature `conformance`.

use std::future::Future;

use crate::{
    Bounds, CanvasSize, Diamond, Drawing, DrawingEdit, DrawingId, DrawingName, DrawingProblem,
    Drawings, Extent, PageRequest, Point, Reach, Rect, Revision, Samples, Segment, Shape,
    ShapeGeometry, ShapeId, StyleName,
};
use std::sync::Arc;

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
    run_new(|| make(Vec::new())).await;
}

/// The rows of create and edit, which need no seeded drawing (a store that makes its own ids passes them too).
///
/// # Panics
/// A row that the store does not meet.
pub async fn run_new<D, F, Fut>(make: F)
where
    D: Drawings,
    F: Fn() -> Fut,
    Fut: Future<Output = D>,
{
    a_new_drawing_reads_back_at_revision_one(&make().await).await;
    an_edit_counts_the_revision_up(&make().await).await;
    a_stale_edit_conflicts_and_changes_nothing(&make().await).await;
    an_edit_of_an_unknown_drawing_is_not_found(&make().await).await;
    a_drawing_over_the_rules_is_refused(&make().await).await;
}

fn name(text: &str) -> DrawingName {
    DrawingName::in_language("en", text).unwrap()
}

fn canvas() -> CanvasSize {
    CanvasSize::read("100", "50").unwrap()
}

fn rect_at(id: &str, x: &str) -> Arc<dyn Shape> {
    Arc::new(Rect::new(
        ShapeId::parse(id).unwrap(),
        StyleName::parse("stroke.default").unwrap(),
        Point::read(x, "0").unwrap(),
        Extent::read("10", "10").unwrap(),
    ))
}

async fn a_new_drawing_reads_back_at_revision_one(store: &impl Drawings) {
    let before = store
        .list(PageRequest { skip: 0, take: 1 })
        .await
        .unwrap()
        .total;
    let made = store
        .create(name("Fresh"), canvas(), vec![rect_at("a", "1")])
        .await
        .unwrap();
    assert_eq!(made.revision(), Revision::read(1));
    assert_eq!(store.get(made.id()).await.unwrap(), made);
    let after = store
        .list(PageRequest { skip: 0, take: 1 })
        .await
        .unwrap()
        .total;
    assert_eq!(after, before + 1);
}

async fn an_edit_counts_the_revision_up(store: &impl Drawings) {
    let first = store
        .create(
            name("Before"),
            canvas(),
            vec![rect_at("a", "1"), rect_at("b", "2")],
        )
        .await
        .unwrap();
    let edit = DrawingEdit {
        name: Some(name("Renamed")),
        shapes: Some(vec![rect_at("only", "2.5")]),
        ..DrawingEdit::default()
    };
    let changed = store
        .edit(first.id(), first.revision(), edit)
        .await
        .unwrap();
    assert_eq!(
        changed.revision(),
        Revision::read(first.revision().number() + 1)
    );
    assert_eq!(changed.name(), &name("Renamed"));
    assert_eq!(
        changed.canvas(),
        first.canvas(),
        "what the edit does not name stays"
    );
    assert_eq!(changed.shape_count(), 1);
    assert_eq!(store.get(first.id()).await.unwrap(), changed);
}

async fn a_stale_edit_conflicts_and_changes_nothing(store: &impl Drawings) {
    let first = store
        .create(name("Twice edited"), canvas(), vec![rect_at("a", "1")])
        .await
        .unwrap();
    let change = || DrawingEdit {
        name: Some(name("Once")),
        ..DrawingEdit::default()
    };
    let now = store
        .edit(first.id(), first.revision(), change())
        .await
        .unwrap();
    let stale = store.edit(first.id(), first.revision(), change()).await;
    assert_eq!(
        stale.err(),
        Some(DrawingProblem::Conflict {
            current: now.revision()
        })
    );
    assert_eq!(
        store.get(first.id()).await.unwrap().revision(),
        now.revision()
    );
}

async fn an_edit_of_an_unknown_drawing_is_not_found(store: &impl Drawings) {
    let id = DrawingId::read("drawing-nobody-drew");
    let got = store
        .edit(&id, Revision::read(1), DrawingEdit::default())
        .await;
    assert_eq!(got.err(), Some(DrawingProblem::NotFound(id)));
}

async fn a_drawing_over_the_rules_is_refused(store: &impl Drawings) {
    let twice = store
        .create(
            name("Twice"),
            canvas(),
            vec![rect_at("a", "1"), rect_at("a", "2")],
        )
        .await;
    assert_eq!(
        twice.err(),
        Some(DrawingProblem::ShapeIdTwice("a".to_owned()))
    );
    let far = store
        .create(
            name("Far"),
            canvas(),
            vec![rect_at("a", "1000000000000001")],
        )
        .await;
    assert!(matches!(
        far.err(),
        Some(DrawingProblem::CoordinateTooFar(_))
    ));
}

/// The rows every engine of the port `ShapeGeometry` must pass.
///
/// # Panics
/// A row that the engine does not meet.
pub fn run_geometry(engine: &impl ShapeGeometry) {
    let point = |x: &str, y: &str| Point::read(x, y).unwrap();
    let reach = |r: &str| Reach::read(r).unwrap();
    let style = || StyleName::parse("stroke.default").unwrap();
    let id = |n: &str| ShapeId::parse(n).unwrap();
    let rect = Rect::new(
        id("r"),
        style(),
        point("10", "20"),
        Extent::read("30", "40").unwrap(),
    );
    let flat = Segment::new(id("l"), style(), point("0", "5"), point("8", "5"));
    let diamond = Diamond::new(
        id("d"),
        style(),
        point("0", "0"),
        Extent::read("10", "10").unwrap(),
    );

    // a rectangle: its frame, inside, outside, near its edge
    let b = |a: &str, b: &str, c: &str, d: &str| Bounds::between(point(a, b), point(c, d)).unwrap();
    assert_eq!(
        engine.bounds(&rect).unwrap(),
        Some(b("10", "20", "40", "60"))
    );
    assert!(engine.hits(&rect, &point("20", "30"), &reach("0")).unwrap());
    assert!(!engine.hits(&rect, &point("50", "30"), &reach("0")).unwrap());
    assert!(engine.hits(&rect, &point("42", "30"), &reach("3")).unwrap());
    // a flat line has a flat box and is hit only near it
    assert_eq!(engine.bounds(&flat).unwrap(), Some(b("0", "5", "8", "5")));
    assert!(engine.hits(&flat, &point("4", "6"), &reach("2")).unwrap());
    assert!(!engine.hits(&flat, &point("4", "9"), &reach("2")).unwrap());
    // a diamond does not fill its corners
    assert!(
        engine
            .hits(&diamond, &point("5", "5"), &reach("0"))
            .unwrap()
    );
    assert!(
        !engine
            .hits(&diamond, &point("1", "1"), &reach("0"))
            .unwrap()
    );
    assert_eq!(
        engine.bounds(&diamond).unwrap(),
        Some(b("0", "0", "10", "10"))
    );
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
