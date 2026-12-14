//! The memory store passes the conformance kit of the port `Drawings`.
//!
//! Pattern: Conformance test - the kit is the specification, the store is the subject.

use fs_drawing_module::{MemoryDrawings, kit};

#[tokio::test(flavor = "current_thread")]
async fn the_memory_store_meets_every_row() {
    kit::run(|seed| async { MemoryDrawings::seeded(seed) }).await;
}
