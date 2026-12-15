//! The ONE way the drawing module comes into being: from the start value of the shell.
//!
//! Pattern: Factory Method - the data folder, the owner (ready, never asked for here) and who on a connection is a person come from the
//! composition root; no owner, a data folder that is not private or a store that fails make no module. The drawings are the object
//! store `objects.db` of the data folder, written as the owner; the sample drawings are imported once, into an empty store.

use std::io;
use std::sync::Arc;

use fs_drawing_module::Drawings;
use fs_drawing_store::ObjectDrawings;
use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::{BasicValue as _, PersonRef};
use fs_objects::{By, OpenOptions, TursoStore};
use fs_rpc::{Ports, Start, prepare_data_dir};

use crate::core::DrawingCore;
use crate::limits::Limits;
use crate::samples::import_once;
use crate::service::DrawingService;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-drawing-service";

/// The module over its store `objects.db` in [`Start::data`]. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made or opened then), the data folder is not private to this user or cannot be made, the
/// store cannot be opened, or the sample drawings cannot be imported.
pub async fn build(start: &Start) -> io::Result<DrawingService<ObjectDrawings<TursoStore>>> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let file = prepare_data_dir(start.data())?.join("objects.db");
    let store = TursoStore::open_with(&file, OpenOptions::default().with_owner(me.clone()))
        .await
        .map_err(io::Error::other)?;
    let by = By::new(me.id.canonical(), me.clone());
    let drawings = ObjectDrawings::new(Arc::new(store), by);
    import_once(&drawings).await.map_err(io::Error::other)?;
    Ok(build_over(drawings, me, ports, Limits::standard()))
}

/// The module over a store of drawings (the object store, or the memory store of a test) behind the door, with the rules of `me`.
#[must_use]
pub fn build_over<R: Drawings + 'static>(
    drawings: R,
    me: PersonRef,
    ports: Ports,
    limits: Limits,
) -> DrawingService<R> {
    let core = DrawingCore::new(drawings, limits, Box::new(OwnerOnly::new(me)));
    DrawingService::guarding(core, ports, |why| {
        eprintln!("{NAME}: connection dropped, the system did not say who it is: {why:?}");
    })
}
