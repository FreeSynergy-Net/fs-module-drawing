//! `fs-drawing-module`: what the module `drawing` knows about its kind `Drawing` (a `CreativeWork` with a canvas size and shapes as
//! objects): the keys of its commands, the shape objects behind ONE trait (rect, ellipse, line, path, text, group) with exact decimal
//! geometry and styles by name, the rules as data, the port `Drawings` (list, get) with a memory store, the sample drawings (data) and
//! the conformance kit. The service on top (forms, catalog, texts) takes its rules from here.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod bounds;
mod commands;
mod diamond;
mod drag;
mod drawing;
mod drawn;
mod ellipse;
mod exact;
mod geometry;
mod group;
mod icon;
mod ids;
mod kind;
#[cfg(feature = "conformance")]
pub mod kit;
mod label;
mod limits;
mod line;
mod memory;
mod names;
mod outline;
mod path;
mod path_data;
mod place;
mod problem;
mod raw;
mod rect;
mod samples;
mod shape;
mod shape_geometry;
mod store;
mod tree;
mod words;

pub use bounds::{Bounds, Reach};
pub use commands::DrawingCommands;
pub use diamond::Diamond;
pub use drag::{Drag, FrameRule, Stroke};
pub use drawing::Drawing;
pub use drawn::Drawable;
pub use ellipse::Ellipse;
pub use geometry::{CanvasSize, Extent, Point};
pub use group::Group;
pub use icon::IconName;
pub use ids::{ShapeId, StyleName};
pub use kind::DrawingKind;
pub use label::Label;
pub use limits::DrawingLimits;
pub use line::Segment;
pub use memory::MemoryDrawings;
pub use names::{DrawingId, DrawingName, Revision};
pub use path::Path;
pub use path_data::{PathBounds, PathData};
pub use place::{Frame, Remap};
pub use problem::DrawingProblem;
pub use raw::{RawShape, ShapeKinds};
pub use rect::Rect;
pub use samples::Samples;
pub use shape::{Shape, ShapeKind, SharedShape, Summary, walk};
pub use shape_geometry::ShapeGeometry;
pub use store::{DrawingEdit, DrawingPage, Drawings, PageRequest};
