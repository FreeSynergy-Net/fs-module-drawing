//! One SVG element as the fields of one shape of the module.
//!
//! Pattern: Strategy in a Registry - one reader per element name (`rect`, `circle`, ...), found by name in ONE table; a new element is
//! a new reader and a new row. Each reader makes the values of the kind the way the shape objects of the module name them (exact
//! decimals as text), and checks them with the value objects of the module (parse once at the edge).

use fs_drawing_module::{DrawingLimits, Extent, PathData, Point};
use fs_kernel_types::{BasicValue as _, Decimal, Text};
use roxmltree::Node;

use crate::{length, path_edge};

/// What an element makes: the kind of shape and its values by field name.
pub(crate) struct Fields {
    pub(crate) kind: &'static str,
    pub(crate) values: Vec<(&'static str, String)>,
    /// The words of a text shape (one line), else empty.
    pub(crate) words: String,
}

/// An element that is not carried, with the reason.
pub(crate) type Skip = String;

/// How one element is read.
pub(crate) type Reader = fn(Node<'_, '_>, &DrawingLimits) -> Result<Fields, Skip>;

const READERS: [(&str, Reader); 8] = [
    ("rect", rect),
    ("ellipse", ellipse),
    ("circle", circle),
    ("line", line),
    ("polyline", |n, l| poly(n, l, false)),
    ("polygon", |n, l| poly(n, l, true)),
    ("path", path),
    ("text", text),
];

/// The reader of the element `name`, if it makes a shape.
pub(crate) fn reader(name: &str) -> Option<Reader> {
    READERS.iter().find(|(n, _)| *n == name).map(|(_, r)| *r)
}

/// A length attribute (user units); `default` when it is not there.
fn len(node: Node<'_, '_>, name: &str, default: &str) -> Result<Decimal, Skip> {
    let text = node.attribute(name).unwrap_or(default);
    length::read(text).map_err(|why| format!("{name}: {}", why.reason()))
}

fn far(number: &Decimal, limits: &DrawingLimits) -> Result<String, Skip> {
    limits.admit_number(number).map_err(|e| e.to_string())?;
    Ok(number.to_string())
}

fn number(node: Node<'_, '_>, name: &str, limits: &DrawingLimits) -> Result<String, Skip> {
    far(&len(node, name, "0")?, limits)
}

fn size(node: Node<'_, '_>, name: &str, limits: &DrawingLimits) -> Result<String, Skip> {
    let value = len(node, name, "")?;
    Extent::read(&value.to_string(), "1").map_err(|e| format!("{name}: {e}"))?;
    far(&value, limits)
}

fn rect(node: Node<'_, '_>, limits: &DrawingLimits) -> Result<Fields, Skip> {
    Ok(Fields {
        kind: "rect",
        values: vec![
            ("x", number(node, "x", limits)?),
            ("y", number(node, "y", limits)?),
            ("width", size(node, "width", limits)?),
            ("height", size(node, "height", limits)?),
        ],
        words: String::new(),
    })
}

fn ellipse(node: Node<'_, '_>, limits: &DrawingLimits) -> Result<Fields, Skip> {
    Ok(Fields {
        kind: "ellipse",
        values: vec![
            ("cx", number(node, "cx", limits)?),
            ("cy", number(node, "cy", limits)?),
            ("rx", size(node, "rx", limits)?),
            ("ry", size(node, "ry", limits)?),
        ],
        words: String::new(),
    })
}

fn circle(node: Node<'_, '_>, limits: &DrawingLimits) -> Result<Fields, Skip> {
    let r = size(node, "r", limits)?;
    Ok(Fields {
        kind: "ellipse",
        values: vec![
            ("cx", number(node, "cx", limits)?),
            ("cy", number(node, "cy", limits)?),
            ("rx", r.clone()),
            ("ry", r),
        ],
        words: String::new(),
    })
}

fn line(node: Node<'_, '_>, limits: &DrawingLimits) -> Result<Fields, Skip> {
    Ok(Fields {
        kind: "line",
        values: vec![
            ("x1", number(node, "x1", limits)?),
            ("y1", number(node, "y1", limits)?),
            ("x2", number(node, "x2", limits)?),
            ("y2", number(node, "y2", limits)?),
        ],
        words: String::new(),
    })
}

fn poly(node: Node<'_, '_>, limits: &DrawingLimits, closed: bool) -> Result<Fields, Skip> {
    let mut data = String::new();
    let mut count = 0_usize;
    let tokens = node
        .attribute("points")
        .unwrap_or("")
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty());
    let mut pending: Option<String> = None;
    for token in tokens {
        let value = far(
            &length::read(token).map_err(|why| format!("points: {}", why.reason()))?,
            limits,
        )?;
        match pending.take() {
            None => pending = Some(value),
            Some(x) => {
                data.push_str(if count == 0 { "M " } else { " L " });
                data.push_str(&x);
                data.push(' ');
                data.push_str(&value);
                count += 1;
            }
        }
    }
    if pending.is_some() || count < 2 {
        return Err("points: needs at least two whole points".to_owned());
    }
    if closed {
        data.push_str(" Z");
    }
    PathData::parse(&data, limits.max_path_length()).map_err(|e| e.to_string())?;
    Ok(Fields {
        kind: "path",
        values: vec![("d", data)],
        words: String::new(),
    })
}

fn path(node: Node<'_, '_>, limits: &DrawingLimits) -> Result<Fields, Skip> {
    let data = path_edge::clean(node.attribute("d").unwrap_or(""), limits)?;
    Ok(Fields {
        kind: "path",
        values: vec![("d", data.to_string())],
        words: String::new(),
    })
}

fn text(node: Node<'_, '_>, limits: &DrawingLimits) -> Result<Fields, Skip> {
    let joined: String = node
        .children()
        .filter(Node::is_text)
        .filter_map(|t| t.text())
        .collect();
    let words = joined.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.is_empty() {
        return Err("the text is empty".to_owned());
    }
    if words.len() > limits.max_text_bytes() {
        return Err("the text is longer than allowed".to_owned());
    }
    Text::parse(&words).map_err(|e| e.to_string())?;
    Point::read(&number(node, "x", limits)?, &number(node, "y", limits)?)
        .map_err(|e| e.to_string())?;
    Ok(Fields {
        kind: "text",
        values: vec![
            ("x", number(node, "x", limits)?),
            ("y", number(node, "y", limits)?),
        ],
        words,
    })
}
