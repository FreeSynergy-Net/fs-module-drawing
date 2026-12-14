//! What the drawing module tells the shell of every module service about its start.
//!
//! Pattern: Factory Method (`DoorStart::doors`) over the one [`build`]: the doors are made from the start value of the shell (its
//! owner and ports). The wait for the person "me" is the shell's (`serve_late`), not the module's.

#![allow(clippy::unused_async_trait_impl)] // the trait is async, building the memory store has nothing to await

use std::io;

use fs_drawing_module::MemoryDrawings;
use fs_kernel_service_shell::{About, DoorStart, ModuleName, ModuleService};
use fs_rpc::{ServerIdentity, Start};

use crate::compose::{NAME, build};
use crate::forms::PROGRAM;
use crate::service::DrawingService;

/// The drawing module as a service. It has no sample of its own (the sample drawings are data of the module) and never starts without
/// its owner.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawingModule;

impl ModuleService for DrawingModule {
    fn module(&self) -> ModuleName {
        ModuleName::new(PROGRAM)
    }

    fn identity(&self) -> ServerIdentity {
        ServerIdentity::new(NAME, env!("CARGO_PKG_VERSION"))
    }

    fn about(&self) -> About {
        About(
            "Serves the form source of the module drawing (forms rows, single-record; commands drawing.list, drawing.get); the actor is the connection.",
        )
    }
}

impl DoorStart for DrawingModule {
    type Doors = DrawingService<MemoryDrawings>;

    async fn doors(&self, start: &Start) -> io::Result<Self::Doors> {
        build(start)
    }
}
