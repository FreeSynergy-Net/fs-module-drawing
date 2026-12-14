//! The ONE way the drawing module comes into being: from the start value of the shell.
//!
//! Pattern: Factory Method - the owner (ready, never asked for here) and who on a connection is a person come from the composition
//! root; no owner makes no module. The drawings are the memory store seeded with the sample drawings (data); the store over the object
//! model replaces it (a card in CHECKLIST.md), no other file changes.

use std::io;

use fs_drawing_module::{Drawings, MemoryDrawings, Samples};
use fs_kernel_rights::OwnerOnly;
use fs_kernel_types::PersonRef;
use fs_rpc::{Ports, Start};

use crate::core::DrawingCore;
use crate::limits::Limits;
use crate::service::DrawingService;

/// The name in front of every line of the module.
pub(crate) const NAME: &str = "fs-drawing-service";

/// The module over the sample drawings. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made then).
pub fn build(start: &Start) -> io::Result<DrawingService<MemoryDrawings>> {
    let me = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let drawings = MemoryDrawings::seeded(Samples::standard().drawings);
    Ok(build_over(drawings, me, ports, Limits::standard()))
}

/// The module over a store of drawings (the memory store of a test, or later the object store) behind the door, with the rules of `me`.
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
