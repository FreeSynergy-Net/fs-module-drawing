//! The drawing itself: its name and its canvas.
//!
//! Pattern: Factory (one thing made from the root element) - the size comes from the view box, else from width and height (units
//! converted exactly), else from the defaults as data; whatever it cannot carry is told in the proposal.

use fs_drawing_module::CanvasSize;
use fs_kernel_interfaces::object::{FormatProblem, Made};
use fs_kernel_types::Decimal;
use roxmltree::Node;

use crate::SvgFormat;
use crate::length;
use crate::proposal::Proposal;

/// The thing that makes the drawing, from the root element `root`.
pub(crate) fn made(
    root: Node<'_, '_>,
    format: &SvgFormat,
    proposal: &mut Proposal,
) -> Result<Made, FormatProblem> {
    let (default_width, default_height) = format.defaults().canvas();
    let viewbox: Vec<&str> = root
        .attribute("viewBox")
        .map(|v| {
            v.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let (mut width, mut height) = (None, None);
    if let [x, y, w, h] = viewbox.as_slice() {
        if (*x, *y) != ("0", "0") {
            proposal.leave("viewBox", "the origin of the view box is not carried");
        }
        (width, height) = (Some((*w).to_owned()), Some((*h).to_owned()));
    } else {
        for (name, slot) in [("width", &mut width), ("height", &mut height)] {
            if let Some(text) = root.attribute(name) {
                match length::read(text) {
                    Ok(value) => *slot = Some(value.to_string()),
                    Err(why) => proposal.leave(name, &why.reason()),
                }
            }
        }
    }
    let width = width.unwrap_or_else(|| default_width.to_owned());
    let height = height.unwrap_or_else(|| default_height.to_owned());
    CanvasSize::read(&width, &height)
        .map_err(|e| FormatProblem::Broken(format!("the size of the drawing: {e}")))?;
    for text in [&width, &height] {
        let number = Decimal::parse(text).map_err(|_| {
            FormatProblem::Broken("the size of the drawing is no exact number".to_owned())
        })?;
        format
            .drawing()
            .admit_number(&number)
            .map_err(|e| FormatProblem::Broken(e.to_string()))?;
    }
    let name = format.defaults().name().to_owned();
    let mut made = Made::record(proposal.next_place());
    format.defaults().create_word().clone_into(&mut made.word);
    let made = made
        .with("name", &name)
        .with("width", &width)
        .with("height", &height);
    Ok(made)
}
