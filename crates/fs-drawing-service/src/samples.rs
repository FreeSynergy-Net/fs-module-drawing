//! The sample drawings, imported once into the store of the person.
//!
//! Pattern: Seeder (idempotent) - the samples are data of the module (`data/samples.toml`); an EMPTY store gets them through the port, so
//! the store makes its own ids and revisions (no fixed id: a card in CHECKLIST.md); a store with any drawing is left alone, so a
//! restart never imports twice.

use fs_drawing_module::{DrawingProblem, Drawings, PageRequest, Samples};

/// How many sample drawings were imported (0 when the store already had drawings).
///
/// # Errors
/// What the store refuses or cannot read.
pub(crate) async fn import_once<R: Drawings>(drawings: &R) -> Result<usize, DrawingProblem> {
    let found = drawings.list(PageRequest { skip: 0, take: 1 }).await?;
    if found.total > 0 {
        return Ok(0);
    }
    let samples = Samples::standard().drawings;
    for sample in &samples {
        drawings
            .create(
                sample.name().clone(),
                sample.canvas().clone(),
                sample.shapes().to_vec(),
            )
            .await?;
    }
    Ok(samples.len())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use fs_drawing_store::ObjectDrawings;
    use fs_objects::testing::{options, owner};
    use fs_objects::{By, TursoStore};

    use super::*;

    async fn empty() -> ObjectDrawings<TursoStore> {
        let store = TursoStore::open_with(":memory:", options())
            .await
            .expect("a store in memory");
        ObjectDrawings::new(Arc::new(store), By::new("urn:fs:test", owner()))
    }

    #[tokio::test]
    async fn the_samples_come_once_into_an_empty_store() {
        let drawings = empty().await;
        let want = Samples::standard().drawings.len();
        assert!(want > 0);
        assert_eq!(import_once(&drawings).await.unwrap(), want);
        assert_eq!(import_once(&drawings).await.unwrap(), 0, "never twice");
        let all = drawings
            .list(PageRequest { skip: 0, take: 100 })
            .await
            .unwrap();
        assert_eq!(all.total, want);
    }
}
