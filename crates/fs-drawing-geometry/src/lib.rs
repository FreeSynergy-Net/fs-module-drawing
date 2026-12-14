//! `fs-drawing-geometry`: the geometry engine of the module drawing. Its ONE responsibility: tell where shapes lie and what a click
//! hits (the engine craft-geom behind the port `ShapeGeometry`), and keep the boxes of many shapes searchable (the index behind the
//! trait `ShapeIndex`). The numbers at the public edge are the exact decimals of the module; the floating point math of the
//! engines stays inside this crate and never crosses it.
//!
//! Not here: the shapes and their rules (`fs-drawing-module`), storage, formats, arranging (a card).
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod craft;
mod edge;
mod index;

pub use craft::CraftGeometry;
pub use index::{RStarIndex, ShapeIndex};
