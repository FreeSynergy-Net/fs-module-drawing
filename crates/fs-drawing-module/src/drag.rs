//! The two points of a drag on the canvas, and what a kind makes of them.
//!
//! Pattern: Value Object (`Drag`, `Stroke`) - a drag is the place where it began and the place where it ended, as exact decimals; the
//! KIND says what it makes of them (a box, a line). The canvas reads nothing of it: it only reports the two points and the rule word.

use fs_kernel_types::Decimal;

use crate::{DrawingProblem, Extent, Point, exact};

/// The rule word of a kind drawn as the box of the two points (rect, ellipse, diamond).
pub const RULE_BOX: &str = "box";
/// The rule word of a kind drawn as the line from the first point to the second (line).
pub const RULE_SEGMENT: &str = "segment";

/// Where a drag began and where it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drag {
    from: Point,
    to: Point,
}

impl Drag {
    /// A drag from four numbers as text.
    ///
    /// # Errors
    /// [`DrawingProblem::NotANumber`].
    pub fn read(x1: &str, y1: &str, x2: &str, y2: &str) -> Result<Self, DrawingProblem> {
        Ok(Self {
            from: Point::read(x1, y1)?,
            to: Point::read(x2, y2)?,
        })
    }

    /// The box the two points span: its upper left corner and its extent, the same whichever way the drag went.
    ///
    /// # Errors
    /// [`DrawingProblem::FrameFlat`] when the box has no width or no height, or what an exact number refuses.
    pub fn spanned_box(&self) -> Result<(Point, Extent), DrawingProblem> {
        let low = |a: &Decimal, b: &Decimal| *a.min(b);
        let high = |a: &Decimal, b: &Decimal| *a.max(b);
        let (left, top) = (
            low(self.from.x(), self.to.x()),
            low(self.from.y(), self.to.y()),
        );
        let (width, height) = (
            exact::difference(&high(self.from.x(), self.to.x()), &left)?,
            exact::difference(&high(self.from.y(), self.to.y()), &top)?,
        );
        if width.is_zero() || height.is_zero() {
            return Err(DrawingProblem::FrameFlat);
        }
        Ok((Point::exact(left, top), Extent::exact(width, height)?))
    }

    /// The line from the first point to the second.
    ///
    /// # Errors
    /// [`DrawingProblem::FrameFlat`] when both points are the same one.
    pub fn line(&self) -> Result<(Point, Point), DrawingProblem> {
        if self.from == self.to {
            return Err(DrawingProblem::FrameFlat);
        }
        Ok((self.from.clone(), self.to.clone()))
    }
}

/// What the frame tool reports: which kind, by which rule, from which drag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    kind: String,
    rule: String,
    drag: Drag,
}

impl Stroke {
    /// A stroke from the words and numbers of the wire (the outer edge, checked here once).
    ///
    /// # Errors
    /// [`DrawingProblem::NotANumber`].
    pub fn read(
        kind: &str,
        rule: &str,
        x1: &str,
        y1: &str,
        x2: &str,
        y2: &str,
    ) -> Result<Self, DrawingProblem> {
        Ok(Self {
            kind: kind.trim().to_owned(),
            rule: rule.trim().to_owned(),
            drag: Drag::read(x1, y1, x2, y2)?,
        })
    }

    /// The word of the kind to draw.
    #[must_use]
    pub fn kind_word(&self) -> &str {
        &self.kind
    }

    /// The rule word the tool said (`box` or `segment`).
    #[must_use]
    pub fn rule_word(&self) -> &str {
        &self.rule
    }

    /// The drag.
    #[must_use]
    pub fn drag(&self) -> &Drag {
        &self.drag
    }
}
