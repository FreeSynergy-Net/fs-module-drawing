//! `fs-drawing-store`: the drawings of the module drawing on the object model. Its ONE responsibility: the port `Drawings` over
//! `fs-objects`, so a drawing is an AS2 object of the type `Drawing` whose every change is one unit with its entry in the log.
//!
//! The revision of a drawing is the `rev` of its object (the port's `Revision` is only its edge form); a stale edit is the
//! `Conflict` of the store's compare-and-set. There is no delete here: it comes as the AS2 `Delete` of the log with the trash.
//! Concurrent editing by several people is not this crate (a card: Loro and iroh); until then one writer edits at the revision it read.
//!
//! Not here: the rules of a drawing and its shapes (`fs-drawing-module`), the wire and the forms (`fs-drawing-service`).
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod mapping;
mod object_drawings;

pub use object_drawings::ObjectDrawings;
