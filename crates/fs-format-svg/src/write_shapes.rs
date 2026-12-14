//! One shape node as SVG elements.
//!
//! Pattern: Strategy in a Registry - one writer per kind of shape, found by the kind's word in ONE table. Native elements for rect,
//! ellipse, line and text; `path` for a path, a diamond (four exact points) and nothing else; `g` for a group. A kind this table does not
//! know goes to `left_out`. Every value a person could have typed is escaped.

use fs_drawing_module::PathData;
use fs_kernel_interfaces::object::Node;
use rust_decimal::Decimal as Wide;

use crate::SvgFormat;
use crate::write::{DEEPEST, Page, escaped, exact, field};

/// How one kind is written: its open tag attributes, or `None` and why not.
type Writer = fn(&Node, &SvgFormat, usize, &mut Page) -> Result<(), String>;

const WRITERS: [(&str, Writer); 7] = [
    ("rect", rect),
    ("ellipse", ellipse),
    ("line", line),
    ("path", path),
    ("diamond", diamond),
    ("text", text),
    ("group", group),
];

/// Writes `node` (and what is inside) at `depth`.
pub(crate) fn shape(format: &SvgFormat, node: &Node, depth: usize, page: &mut Page) {
    let Some((_, writer)) = WRITERS.iter().find(|(kind, _)| *kind == node.kind) else {
        page.leave(&node.kind, "this kind of shape is not written");
        return;
    };
    if depth > DEEPEST {
        page.leave(&node.kind, "nested deeper than a file is written");
        return;
    }
    if let Err(why) = writer(node, format, depth, page) {
        page.leave(&node.kind, &why);
    }
}

fn number(node: &Node, name: &str) -> Result<String, String> {
    exact(node, name).map(|d| d.to_string())
}

/// ` name="value"` with the value escaped, added to `out`.
fn attr(out: &mut String, name: &str, value: &str) {
    out.push(' ');
    out.push_str(name);
    out.push_str("=\"");
    out.push_str(&escaped(value));
    out.push('"');
}

/// The attributes every shape has: its id and the NAME of its style, then the paint the table gives that name.
fn common(node: &Node, format: &SvgFormat, page: &mut Page, text: bool) -> String {
    let mut out = String::new();
    if !node.id.is_empty() {
        attr(&mut out, "id", &node.id);
    }
    if let Some(style) = field(node, "style") {
        attr(&mut out, "data-style", style);
        match format.paints().paint_of(style) {
            Some(paint) if text => {
                let fill = if paint.fill == "none" {
                    &paint.stroke
                } else {
                    &paint.fill
                };
                attr(&mut out, "fill", fill);
            }
            Some(paint) => {
                attr(&mut out, "fill", &paint.fill);
                attr(&mut out, "stroke", &paint.stroke);
                if let Some(width) = &paint.width {
                    attr(&mut out, "stroke-width", width);
                }
            }
            None => page.leave(
                &node.kind,
                &format!("the style {style} is not in the table of paints; no colour is written"),
            ),
        }
    }
    out
}

fn element(page: &mut Page, depth: usize, name: &str, attributes: &str, inner: Option<&str>) {
    match inner {
        None => page.line(depth, &format!("<{name}{attributes}/>")),
        Some(text) => page.line(depth, &format!("<{name}{attributes}>{text}</{name}>")),
    }
}

fn rect(node: &Node, format: &SvgFormat, depth: usize, page: &mut Page) -> Result<(), String> {
    let at = format!(
        " x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"",
        number(node, "x")?,
        number(node, "y")?,
        number(node, "width")?,
        number(node, "height")?
    );
    let rest = common(node, format, page, false);
    element(page, depth, "rect", &format!("{at}{rest}"), None);
    Ok(())
}

fn ellipse(node: &Node, format: &SvgFormat, depth: usize, page: &mut Page) -> Result<(), String> {
    let at = format!(
        " cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"",
        number(node, "cx")?,
        number(node, "cy")?,
        number(node, "rx")?,
        number(node, "ry")?
    );
    let rest = common(node, format, page, false);
    element(page, depth, "ellipse", &format!("{at}{rest}"), None);
    Ok(())
}

fn line(node: &Node, format: &SvgFormat, depth: usize, page: &mut Page) -> Result<(), String> {
    let at = format!(
        " x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"",
        number(node, "x1")?,
        number(node, "y1")?,
        number(node, "x2")?,
        number(node, "y2")?
    );
    let rest = common(node, format, page, false);
    element(page, depth, "line", &format!("{at}{rest}"), None);
    Ok(())
}

fn path(node: &Node, format: &SvgFormat, depth: usize, page: &mut Page) -> Result<(), String> {
    let d = field(node, "d").ok_or("d is missing")?;
    PathData::parse(d, format.drawing().max_path_length()).map_err(|e| e.to_string())?;
    let rest = common(node, format, page, false);
    element(
        page,
        depth,
        "path",
        &format!(" d=\"{}\"{rest}", escaped(d.trim())),
        None,
    );
    Ok(())
}

fn diamond(node: &Node, format: &SvgFormat, depth: usize, page: &mut Page) -> Result<(), String> {
    let (left, top) = (
        exact(node, "x")?.to_rust_decimal(),
        exact(node, "y")?.to_rust_decimal(),
    );
    let (width, height) = (
        exact(node, "width")?.to_rust_decimal(),
        exact(node, "height")?.to_rust_decimal(),
    );
    let half = Wide::new(5, 1);
    let sum = |a: Wide, b: Wide| {
        a.checked_add(b)
            .ok_or_else(|| "the diamond is too large".to_owned())
    };
    let times = |a: Wide| {
        a.checked_mul(half)
            .ok_or_else(|| "the diamond is too large".to_owned())
    };
    let (mid_x, mid_y) = (sum(left, times(width)?)?, sum(top, times(height)?)?);
    let (right, bottom) = (sum(left, width)?, sum(top, height)?);
    let d = format!("M {mid_x} {top} L {right} {mid_y} L {mid_x} {bottom} L {left} {mid_y} Z");
    let rest = common(node, format, page, false);
    element(
        page,
        depth,
        "path",
        &format!(" d=\"{}\"{rest}", escaped(&d)),
        None,
    );
    Ok(())
}

fn text(node: &Node, format: &SvgFormat, depth: usize, page: &mut Page) -> Result<(), String> {
    let at = format!(" x=\"{}\" y=\"{}\"", number(node, "x")?, number(node, "y")?);
    // The words in the language the tree names first by its sort order, English before any other.
    let mut languages: Vec<&fs_kernel_interfaces::module::Value> = node
        .values
        .iter()
        .filter(|v| v.path.starts_with("text."))
        .collect();
    languages.sort_by_key(|v| (v.path != "text.en", v.path.clone()));
    let words = languages.first().ok_or("the text has no words")?;
    let font =
        field(node, "font").map_or_else(String::new, |f| format!(" data-font=\"{}\"", escaped(f)));
    let rest = common(node, format, page, true);
    element(
        page,
        depth,
        "text",
        &format!("{at}{font}{rest}"),
        Some(&escaped(&words.text)),
    );
    Ok(())
}

#[allow(clippy::unnecessary_wraps)] // one signature for every writer of the table
fn group(node: &Node, format: &SvgFormat, depth: usize, page: &mut Page) -> Result<(), String> {
    let rest = common(node, format, page, false);
    // A group keeps only its id and the name of its style: the paint belongs to the shapes inside.
    let attributes: String = rest.split(" fill=").next().unwrap_or_default().to_owned();
    page.line(depth, &format!("<g{attributes}>"));
    for child in &node.children {
        shape(format, child, depth + 1, page);
    }
    page.line(depth, "</g>");
    Ok(())
}
