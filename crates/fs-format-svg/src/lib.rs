//! `fs-format-svg`: the format SVG (`image/svg+xml`) for the kind `Drawing` of the module drawing.
//!
//! Pattern: Adapter in a Registry (the `Format` trait of the interfaces: bytes in, the things to make out; a tree in, bytes out). Deviation: none.
//!
//! Reading: craft-svg's guards run first, with OUR bounds as data (`data/limits.toml`; no document type, so no entity of any kind);
//! then the tree is walked by the shape objects of the module: what maps to a shape becomes a proposed command, every other part goes to
//! `left_out` with its element name and the reason. Nothing is executed, fetched or resolved (no href, no `url(...)`, no `xml:base`, no
//! script). Colours become the NAMES of existing styles through a data table; there are no raw colours in the model. Writing: native
//! elements for rect, ellipse, line and text, `path` for the rest; every text a person typed is escaped; the same tree gives the same bytes.
//!
//! Honest limits: plain `.svg` only (no SVGZ); no `transform`, `use`, gradients or style sheets; path numbers keep the ~15-17 significant
//! digits of the `f64` of the path grammar of craft-svg; units mm, cm, pt are exact rationals rounded at the 28 digits of the decimal.
//! craft-svg's geometry reader `paths::import` is NOT used: it flattens every shape to a Bezier path in millimetres, skips text and
//! refuses a file with a script in it, so it cannot make a proposal per element.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod canvas;
mod colours;
mod defaults;
mod element;
mod format;
mod length;
mod limits;
mod numbers;
mod path_edge;
mod proposal;
mod read;
mod shapes;
mod write;
mod write_shapes;

pub use colours::PaintTable;
pub use defaults::ImportDefaults;
pub use format::SvgFormat;
pub use limits::SvgLimits;
