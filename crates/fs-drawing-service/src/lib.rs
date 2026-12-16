//! `fs-drawing-service`: the module drawing as a service (one process per person) over fs-rpc. It serves the form source of the module
//! `drawing` as `Guarded<DrawingCore<R>>` (rights: the owner only): the forms `rows@1.0.0` (the list) and `single-record@1.2.0` (one
//! drawing with its shapes as read-only rows) and the commands `drawing.list`, `drawing.get`, `drawing.create`, `drawing.edit` and `drawing.shape.add`, `drawing.shape.place.set`, `drawing.shape.frame` and `drawing.shape.remove` (each with the revision the caller saw), and `drawing.import` / `drawing.export` (SVG).
//! The drawings are the port `Drawings`, here `ObjectDrawings` over the object store `objects.db` in the data folder (the memory store
//! of the tests runs through `build_over`); the sample drawings are imported once into an empty store.
//!
//! Nobody names the actor: the connection only decides who may call, the owner is the person "me" of the module person (the service
//! stays up and says `not-set-up-yet` until it exists). Nothing is deleted yet (the trash comes with the activity log).
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod args;
mod catalog;
mod commands;
mod compose;
mod core;
mod errors;
mod exchange;
mod forms;
mod limits;
mod revision;
mod rows;
mod samples;
mod service;
mod shape_edit;
mod start;
mod svg_tree;
mod writes;

pub use catalog::{COMMANDS, FORMS};
pub use compose::{build, build_over};
pub use core::DrawingCore;
pub use forms::{
    COMMAND_CREATE, COMMAND_EDIT, COMMAND_EXPORT, COMMAND_GET, COMMAND_IMPORT, COMMAND_LIST,
    COMMAND_SHAPE_ADD, FORM_RECORD, FORM_ROWS, LEVEL, PROGRAM, PROVIDER,
};
pub use limits::{ImportBounds, Limits, PageSize};
pub use service::DrawingService;
pub use start::DrawingModule;
