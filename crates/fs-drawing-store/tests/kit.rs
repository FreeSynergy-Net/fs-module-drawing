//! The object store meets the kit of the port, and keeps a drawing as a plain AS2 object.
//!
//! Pattern: Specification (tests).

use std::sync::Arc;

use fs_drawing_module::{
    CanvasSize, DrawingEdit, DrawingName, DrawingProblem, Drawings, Samples, kit,
};
use fs_drawing_store::ObjectDrawings;
use fs_objects::testing::{options, owner};
use fs_objects::{By, Query, Store, TursoStore};

async fn fresh() -> (Arc<TursoStore>, ObjectDrawings<TursoStore>) {
    let store = Arc::new(
        TursoStore::open_with(":memory:", options())
            .await
            .expect("a store in memory"),
    );
    let by = By::new("urn:fs:test", owner());
    (store.clone(), ObjectDrawings::new(store, by))
}

async fn seeded(seed: Vec<fs_drawing_module::Drawing>) -> ObjectDrawings<TursoStore> {
    let (_, drawings) = fresh().await;
    for d in seed {
        drawings
            .create(d.name().clone(), d.canvas().clone(), d.shapes().to_vec())
            .await
            .unwrap();
    }
    drawings
}

#[tokio::test]
async fn the_object_store_keeps_every_sample_drawing() {
    let drawings = seeded(Samples::standard().drawings).await;
    let all = drawings
        .list(fs_drawing_module::PageRequest { skip: 0, take: 50 })
        .await
        .unwrap();
    let wanted = Samples::standard().drawings;
    assert_eq!(all.total, wanted.len());
    for (got, want) in all.items.iter().zip(&wanted) {
        assert_eq!(got.name(), want.name());
        assert_eq!(got.canvas(), want.canvas());
        assert_eq!(got.shape_count(), want.shape_count());
        for (a, b) in got.shapes().iter().zip(want.shapes()) {
            assert!(a.same_as(b.as_ref()), "{}", b.id());
        }
    }
}

#[tokio::test]
async fn a_drawing_is_an_as2_object_of_the_type_drawing_with_the_revision_of_the_object() {
    let (objects, drawings) = fresh().await;
    let first = Samples::standard().drawings.remove(0);
    let made = drawings
        .create(
            first.name().clone(),
            first.canvas().clone(),
            first.shapes().to_vec(),
        )
        .await
        .unwrap();
    let stored = objects
        .query(&Query::new().of_type("Drawing"))
        .await
        .unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].rev, made.revision().number());
    assert_eq!(stored[0].envelope.name, "House");
    let edited = drawings
        .edit(
            made.id(),
            made.revision(),
            DrawingEdit {
                name: Some(DrawingName::in_language("en", "Home").unwrap()),
                ..DrawingEdit::default()
            },
        )
        .await
        .unwrap();
    assert!(edited.revision() > made.revision());
    let stored = objects
        .query(&Query::new().of_type("Drawing"))
        .await
        .unwrap();
    assert_eq!(stored[0].rev, edited.revision().number());
}

#[tokio::test]
async fn nothing_over_the_rules_is_written() {
    let (objects, drawings) = fresh().await;
    let shapes = Samples::standard().drawings.remove(0).shapes().to_vec();
    let twice = [shapes.clone(), shapes].concat();
    let refused = drawings
        .create(
            DrawingName::in_language("en", "Twice").unwrap(),
            CanvasSize::read("10", "10").unwrap(),
            twice,
        )
        .await;
    assert!(matches!(
        refused.err(),
        Some(DrawingProblem::ShapeIdTwice(_))
    ));
    assert!(
        objects
            .query(&Query::new().of_type("Drawing"))
            .await
            .unwrap()
            .is_empty()
    );
}

// The kit seeds a store with drawings that have ids of their own; an object store makes its own ids, so it runs the rows that
// start from `create` (`run_new`); the read rows are covered by `the_object_store_keeps_every_sample_drawing`.
#[tokio::test]
async fn the_object_store_meets_the_rows_of_the_kit_that_start_from_create() {
    kit::run_new(|| async { fresh().await.1 }).await;
}
