//! The writing: a drawing tree in, SVG bytes out.
//!
//! Pattern: Template method (fixed order: the root, then the shapes in drawing order) with the Strategy of `write_shapes` per kind. The
//! same tree gives the same bytes. Everything a person typed (text, ids, style names, path data) goes through the one escaper of
//! quick-xml, so it comes out inert; numbers are written from the exact decimal's own text.

use std::fmt::Write as _;
use std::io::Write;

use fs_kernel_interfaces::object::{FormatProblem, LeftOut, Node, Written};
use fs_kernel_types::Decimal;

use crate::{SvgFormat, write_shapes};

const SVG_NS: &str = "http://www.w3.org/2000/svg";
const INDENT: &str = "  ";
/// How deep a tree is followed (a drawing is far shallower: its own limit is data of the module).
pub(crate) const DEEPEST: usize = 64;

/// The text of a node's field, if given.
pub(crate) fn field<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    node.values
        .iter()
        .find(|v| v.path == name)
        .map(|v| v.text.as_str())
}

/// The escaped text, for content and for attribute values alike.
pub(crate) fn escaped(text: &str) -> String {
    quick_xml::escape::escape(text).into_owned()
}

/// An exact number of the tree, as the decimal's own text.
pub(crate) fn exact(node: &Node, name: &str) -> Result<Decimal, String> {
    let text = field(node, name).ok_or_else(|| format!("{name} is missing"))?;
    Decimal::parse(text.trim()).map_err(|_| format!("{name} is no exact number"))
}

/// The document being written.
pub(crate) struct Page {
    pub(crate) text: String,
    pub(crate) left_out: Vec<LeftOut>,
}

impl Page {
    pub(crate) fn line(&mut self, depth: usize, content: &str) {
        for _ in 0..depth {
            self.text.push_str(INDENT);
        }
        self.text.push_str(content);
        self.text.push('\n');
    }

    pub(crate) fn leave(&mut self, what: &str, reason: &str) {
        self.left_out.push(LeftOut::new(what, reason));
    }
}

pub(crate) fn write(
    format: &SvgFormat,
    tree: &Node,
    out: &mut dyn Write,
) -> Result<Written, FormatProblem> {
    if tree.kind != "drawing" {
        return Err(FormatProblem::NotOffered);
    }
    let broken = |why: String| FormatProblem::Broken(why);
    let (width, height) = (
        exact(tree, "width").map_err(broken)?,
        exact(tree, "height").map_err(broken)?,
    );
    let mut page = Page {
        text: String::new(),
        left_out: Vec::new(),
    };
    let _ = writeln!(page.text, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
    page.line(
        0,
        &format!("<svg xmlns=\"{SVG_NS}\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">"),
    );
    for child in &tree.children {
        write_shapes::shape(format, child, 1, &mut page);
    }
    page.line(0, "</svg>");
    out.write_all(page.text.as_bytes())
        .map_err(|e| FormatProblem::Io(e.to_string()))?;
    let mut written = Written::default();
    written.left_out = page.left_out;
    Ok(written)
}
