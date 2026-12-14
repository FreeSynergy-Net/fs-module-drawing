//! The reading: bytes in, a proposal of commands and a list of what was left out.
//!
//! Pattern: Template method (the order is fixed: bound the bytes, decode, guard with craft-svg under OUR limits, walk the tree) with
//! the Strategy of `shapes` for each element. Nothing is executed, fetched or resolved.

use std::io::Read;

use craft_svg::{preflight, sniff, svgz};
use fs_drawing_module::{DrawingLimits, StyleName};
use fs_kernel_interfaces::object::{FormatProblem, Made, ReadLimits, Reading};
use roxmltree::Node;

use crate::colours::Chosen;
use crate::element::{self, Paint};
use crate::proposal::Proposal;
use crate::{ImportDefaults, PaintTable, SvgFormat, shapes};

const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// The state of one walk.
struct Walk<'a> {
    format: &'a SvgFormat,
    proposal: Proposal,
    made_at_most: usize,
    shapes: usize,
    ids: u32,
}

/// Reads `bytes` for the kind `into`.
pub(crate) fn read(
    format: &SvgFormat,
    bytes: &mut dyn Read,
    limits: ReadLimits,
) -> Result<Reading, FormatProblem> {
    let bound = format.limits().bytes_within(limits.bytes);
    let mut raw = Vec::new();
    bytes
        .take(bound.saturating_add(1))
        .read_to_end(&mut raw)
        .map_err(|e| FormatProblem::Io(e.to_string()))?;
    if raw.len() as u64 > bound {
        return Err(FormatProblem::TooLarge);
    }
    if sniff::is_svgz(&raw) {
        return Err(FormatProblem::Broken(
            "a compressed file (SVGZ) is not read in version 1".to_owned(),
        ));
    }
    let text = svgz::decode(&raw).map_err(|e| FormatProblem::Broken(e.to_string()))?;
    let document =
        preflight::parse_text(&text, &format.limits().preflight(bound)).map_err(problem)?;
    let root = document.root_element();
    if root.tag_name().name() != "svg" {
        return Err(FormatProblem::NotThisFormat);
    }
    if document.descendants().filter(Node::is_element).count() > format.limits().elements() {
        return Err(FormatProblem::TooLarge);
    }
    let mut walk = Walk {
        format,
        proposal: Proposal::default(),
        made_at_most: limits.made,
        shapes: 0,
        ids: 0,
    };
    walk.canvas(root)?;
    if let Some(why) = element::refusal(root, format.limits()) {
        walk.proposal.leave("svg", &why);
    }
    walk.children(root, 0, 1, &Paint::default())?;
    Ok(walk.proposal.into_reading())
}

fn problem(why: preflight::Error) -> FormatProblem {
    match why {
        preflight::Error::Text(svgz::Error::TooLarge(_))
        | preflight::Error::Entities
        | preflight::Error::TooDeep(_)
        | preflight::Error::TooWide(_) => FormatProblem::TooLarge,
        other => FormatProblem::Broken(other.to_string()),
    }
}

impl Walk<'_> {
    fn defaults(&self) -> &ImportDefaults {
        self.format.defaults()
    }

    fn drawing(&self) -> &DrawingLimits {
        self.format.drawing()
    }

    fn paints(&self) -> &PaintTable {
        self.format.paints()
    }

    /// The drawing itself: its name and its canvas.
    fn canvas(&mut self, root: Node<'_, '_>) -> Result<(), FormatProblem> {
        let made = crate::canvas::made(root, self.format, &mut self.proposal)?;
        self.make(made)
    }

    fn make(&mut self, made: Made) -> Result<(), FormatProblem> {
        if self.proposal.count() >= self.made_at_most {
            return Err(FormatProblem::TooLarge);
        }
        self.proposal.make(made);
        Ok(())
    }

    /// The elements inside `parent`; `onto` is the place the carried shapes are added to; `depth` counts the groups around.
    fn children(
        &mut self,
        parent: Node<'_, '_>,
        onto: u32,
        depth: usize,
        paint: &Paint,
    ) -> Result<(), FormatProblem> {
        for node in parent.children().filter(Node::is_element) {
            let name = node.tag_name().name();
            if self.defaults().quiet(name) {
                continue;
            }
            if node.tag_name().namespace().is_some_and(|ns| ns != SVG_NS) {
                self.proposal.leave(name, "not an SVG element");
                continue;
            }
            if let Some(why) = element::refusal(node, self.format.limits()) {
                self.proposal.leave(name, &why);
                continue;
            }
            if name == "g" {
                self.group(node, onto, depth, paint)?;
            } else if let Some(reader) = shapes::reader(name) {
                self.shape(node, name, reader, onto, paint)?;
            } else {
                let why = self.defaults().why_not_carried(name).to_owned();
                self.proposal.leave(name, &why);
            }
        }
        Ok(())
    }

    fn id(&mut self) -> String {
        self.ids += 1;
        format!("{}{}", self.defaults().id_prefix(), self.ids)
    }

    fn room(&mut self) -> Result<(), FormatProblem> {
        self.shapes += 1;
        if self.shapes > self.drawing().max_shapes() {
            return Err(FormatProblem::TooLarge);
        }
        Ok(())
    }

    fn style(&mut self, name: &str, paint: &Paint) -> Result<StyleName, FormatProblem> {
        let chosen = if name == "text" {
            self.paints().choose_text(paint.fill.as_deref())
        } else {
            self.paints()
                .choose(paint.fill.as_deref(), paint.stroke.as_deref(), paint.width)
        };
        let word = match chosen {
            Chosen::Named(style) => style,
            Chosen::Default => self
                .defaults()
                .style()
                .map_err(FormatProblem::Broken)?
                .to_string(),
            Chosen::Unknown(colour) => {
                self.proposal.leave(name, &format!("the paint {colour} is not in the table of styles; the default style is used"));
                self.defaults()
                    .style()
                    .map_err(FormatProblem::Broken)?
                    .to_string()
            }
        };
        StyleName::parse(&word).map_err(|e| FormatProblem::Broken(e.to_string()))
    }

    fn group(
        &mut self,
        node: Node<'_, '_>,
        onto: u32,
        depth: usize,
        outer: &Paint,
    ) -> Result<(), FormatProblem> {
        if depth >= self.drawing().max_depth() {
            self.proposal
                .leave("g", "nested deeper than a drawing allows");
            return Ok(());
        }
        self.room()?;
        let paint = outer.over(node);
        let id = self.id();
        let place = self.proposal.next_place();
        let made = Made::added(place, self.defaults().shape_word(), onto)
            .with("kind", "group")
            .with("id", &id);
        self.make(made)?;
        if let Some(note) = element::not_carried(node, self.defaults()) {
            self.proposal.leave("g", &note);
        }
        self.children(node, place, depth + 1, &paint)
    }

    fn shape(
        &mut self,
        node: Node<'_, '_>,
        name: &str,
        reader: shapes::Reader,
        onto: u32,
        outer: &Paint,
    ) -> Result<(), FormatProblem> {
        let fields = match reader(node, self.drawing()) {
            Ok(fields) => fields,
            Err(why) => {
                self.proposal.leave(name, &why);
                return Ok(());
            }
        };
        self.room()?;
        let paint = outer.over(node);
        let style = self.style(name, &paint)?;
        let id = self.id();
        let place = self.proposal.next_place();
        let mut made = Made::added(place, self.defaults().shape_word(), onto)
            .with("kind", fields.kind)
            .with("id", &id)
            .with("style", style.as_str());
        for (field, value) in &fields.values {
            made = made.with(field, value);
        }
        if fields.kind == "text" {
            made = made.with("font", self.defaults().font()).with(
                &format!("text.{}", self.defaults().text_language()),
                &fields.words,
            );
        }
        self.make(made)?;
        if let Some(note) = element::not_carried(node, self.defaults()) {
            self.proposal.leave(name, &note);
        }
        for child in node.children().filter(Node::is_element) {
            let why = self
                .defaults()
                .why_not_carried(child.tag_name().name())
                .to_owned();
            self.proposal.leave(child.tag_name().name(), &why);
        }
        Ok(())
    }
}
