//! A drawing as the tree a format takes, and the shapes of a reading as the data the shape kinds build from.
//!
//! Pattern: Adapter (two directions) - the drawing of the port to a `Node` tree whose field names are those of the shapes (the data
//! form `RawShape`), and the `Made` things of a checked reading to `RawShape` entries. Nothing here decides what a shape is: the
//! kinds of the module build and check the shapes.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use std::collections::BTreeMap;

use fs_drawing_module::{Drawing, RawShape};
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Refusal, Value};
use fs_kernel_interfaces::object::{Made, Node};
use serde_json::{Map, Value as Json};

use crate::forms::refuse;

/// The drawing as the tree the writer of a format takes (width, height and the shapes in drawing order).
pub(crate) fn tree_of(drawing: &Drawing) -> Result<Node, Refusal> {
    let extent = drawing.canvas().extent();
    let mut root = Node::new("drawing", drawing.id().as_str());
    root.values = vec![
        Value::new("width", &extent.width().to_string()),
        Value::new("height", &extent.height().to_string()),
    ];
    for shape in drawing.shapes() {
        let json = serde_json::to_value(shape.raw())
            .map_err(|e| refuse(kinds::INTERNAL, format!("a shape does not write: {e}")))?;
        root.children.push(node_of(&json));
    }
    Ok(root)
}

fn node_of(json: &Json) -> Node {
    let text = |key: &str| json.get(key).and_then(Json::as_str).unwrap_or_default();
    let mut node = Node::new(text("kind"), text("id"));
    for (key, value) in json.as_object().into_iter().flatten() {
        match (key.as_str(), value) {
            ("kind" | "id" | "children", _) => {}
            ("text", Json::Object(words)) => {
                for (language, word) in words {
                    node.values.push(Value::new(
                        &format!("text.{language}"),
                        word.as_str().unwrap_or_default(),
                    ));
                }
            }
            (name, Json::String(one)) => node.values.push(Value::new(name, one)),
            _ => {}
        }
    }
    node.children = json
        .get("children")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .map(node_of)
        .collect();
    node
}

/// A shape of a reading while it is put together: where it hangs, its own data and the shapes found inside it.
struct Pending {
    parent: Option<usize>,
    json: Map<String, Json>,
    kids: Vec<Json>,
}

/// What a checked reading makes: the values of the drawing itself and the shapes at its top level.
pub(crate) struct Imported {
    pub(crate) name: String,
    pub(crate) width: String,
    pub(crate) height: String,
    pub(crate) shapes: Vec<RawShape>,
}

fn value<'a>(made: &'a Made, path: &str) -> Option<&'a str> {
    made.values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.as_str())
}

/// The drawing and its shapes out of the things of a reading, in order (the first makes the drawing, every other adds a shape onto an
/// earlier thing: the drawing or a group).
pub(crate) fn imported(mades: &[&Made]) -> Result<Imported, Refusal> {
    let broken = |why: &str| refuse(kinds::REJECTED, format!("the file makes no drawing: {why}"));
    let (first, rest) = mades.split_first().ok_or_else(|| broken("nothing made"))?;
    let mut by_place: BTreeMap<u32, usize> = BTreeMap::new();
    let mut pending: Vec<Pending> = Vec::new();
    for made in rest {
        let mut json = Map::new();
        let mut words = Map::new();
        for v in &made.values {
            match v.path.strip_prefix("text.") {
                Some(language) => {
                    words.insert(language.to_owned(), Json::String(v.text.clone()));
                }
                None => {
                    json.insert(v.path.clone(), Json::String(v.text.clone()));
                }
            }
        }
        if !words.is_empty() {
            json.insert("text".to_owned(), Json::Object(words));
        }
        let parent = match made.onto {
            Some(place) if place == first.place => None,
            Some(place) => Some(*by_place.get(&place).ok_or_else(|| broken("onto"))?),
            None => return Err(broken("a shape without a drawing")),
        };
        by_place.insert(made.place, pending.len());
        pending.push(Pending {
            parent,
            json,
            kids: Vec::new(),
        });
    }
    let mut top: Vec<Json> = Vec::new();
    while let Some(Pending {
        parent,
        mut json,
        mut kids,
    }) = pending.pop()
    {
        if !kids.is_empty() {
            kids.reverse();
            json.insert("children".to_owned(), Json::Array(kids));
        }
        match parent {
            Some(at) => pending[at].kids.push(Json::Object(json)),
            None => top.push(Json::Object(json)),
        }
    }
    top.reverse();
    let shapes = top
        .into_iter()
        .map(|j| serde_json::from_value::<RawShape>(j).map_err(|e| broken(&e.to_string())))
        .collect::<Result<Vec<_>, _>>()?;
    let need = |path: &str| {
        value(first, path)
            .map(str::to_owned)
            .ok_or_else(|| broken(&format!("{path} is missing")))
    };
    Ok(Imported {
        name: need("name")?,
        width: need("width")?,
        height: need("height")?,
        shapes,
    })
}
