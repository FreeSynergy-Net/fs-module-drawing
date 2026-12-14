//! What an element may not carry, and the paint it brings.
//!
//! Pattern: Specification (one question per attribute) - an element with an attribute that would make the reader resolve, fetch, run or
//! transform something is not carried at all: `href` of any kind, `xml:base`, event attributes, `url(...)` anywhere, `transform`.
//! Nothing is ever resolved; the element is named in `left_out`.

use roxmltree::Node;

use crate::{ImportDefaults, SvgLimits};

/// The reason an element is not carried because of one of its attributes, if there is one.
pub(crate) fn refusal(node: Node<'_, '_>, limits: &SvgLimits) -> Option<String> {
    for attribute in node.attributes() {
        let name = attribute.name();
        let value = attribute.value();
        if value.len() > limits.attribute_bytes() {
            return Some(format!("the attribute {name} is longer than allowed"));
        }
        if name == "href" {
            return Some("a link (href) is never resolved".to_owned());
        }
        if name == "base" && attribute.namespace().is_some() {
            return Some("xml:base is never resolved".to_owned());
        }
        if name.len() > 2 && name.starts_with("on") {
            return Some(format!("the event attribute {name} is never run"));
        }
        if name == "transform" {
            return Some("a transform is not carried in version 1".to_owned());
        }
        if value.to_ascii_lowercase().contains("url(") {
            return Some(format!("url(...) in {name} is never resolved"));
        }
    }
    None
}

/// The attributes of a carried element that this format does not carry, one line for all of them.
pub(crate) fn not_carried(node: Node<'_, '_>, defaults: &ImportDefaults) -> Option<String> {
    let names: Vec<&str> = node
        .attributes()
        .map(|a| a.name())
        .filter(|n| defaults.not_carried(node.tag_name().name(), n))
        .collect();
    (!names.is_empty()).then(|| format!("not carried: {}", names.join(", ")))
}

/// The paint a shape is drawn with, as written; it is inherited from the groups around it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Paint {
    pub(crate) fill: Option<String>,
    pub(crate) stroke: Option<String>,
    pub(crate) width: Option<f64>,
}

impl Paint {
    /// The paint of `node`: what it writes (an attribute, or a declaration in `style`) over what it inherits.
    pub(crate) fn over(&self, node: Node<'_, '_>) -> Self {
        let declared = |name: &str| -> Option<String> {
            let from_style = node.attribute("style").and_then(|style| {
                style
                    .split(';')
                    .filter_map(|d| d.split_once(':'))
                    .find(|(k, _)| k.trim() == name)
                    .map(|(_, v)| v.trim().to_owned())
            });
            from_style.or_else(|| node.attribute(name).map(|v| v.trim().to_owned()))
        };
        Self {
            fill: declared("fill").or_else(|| self.fill.clone()),
            stroke: declared("stroke").or_else(|| self.stroke.clone()),
            width: declared("stroke-width")
                .and_then(|w| w.parse::<f64>().ok())
                .or(self.width),
        }
    }
}
