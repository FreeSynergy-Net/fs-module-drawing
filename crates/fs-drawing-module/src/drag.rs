//! The two points of a drag on the canvas, and what a kind makes of them.
//!
//! Pattern: Value Object (`Drag`, `Stroke`) - a drag is the place where it began and the place where it ended, as exact decimals; the
//! KIND says what it makes of them (a box, a line). The canvas reads nothing of it: it only reports the two points and the rule word.

use fs_kernel_types::Decimal;

use crate::{DrawingProblem, Extent, Point, ShapeKind, exact};

/// How a drag is read: as the box of its two points, or as the line from the first to the second.
///
/// Pattern: Value Object - parsed once at the edge from the word of the wire; the word is the only place that knows both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FrameRule {
    /// The box the two points span (rect, ellipse, diamond).
    Box,
    /// The line from the first point to the second (line).
    Segment,
}

impl FrameRule {
    /// The rule of a word (`box`, `segment`).
    ///
    /// # Errors
    /// [`DrawingProblem::FrameRuleUnknown`] for any other word.
    pub fn parse(word: &str) -> Result<Self, DrawingProblem> {
        match word.trim() {
            "box" => Ok(Self::Box),
            "segment" => Ok(Self::Segment),
            other => Err(DrawingProblem::FrameRuleUnknown(other.to_owned())),
        }
    }

    /// The word of the wire.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Segment => "segment",
        }
    }
}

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

/// What the frame tool reports: which kind, by which rule, from which drag. Made by [`crate::ShapeKinds::stroke`], which knows the kinds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    kind: ShapeKind,
    rule: FrameRule,
    drag: Drag,
}

impl Stroke {
    pub(crate) fn of(kind: ShapeKind, rule: FrameRule, drag: Drag) -> Self {
        Self { kind, rule, drag }
    }

    /// The kind to draw.
    #[must_use]
    pub fn kind(&self) -> ShapeKind {
        self.kind
    }

    /// The rule the tool said.
    #[must_use]
    pub fn rule(&self) -> FrameRule {
        self.rule
    }

    /// The drag.
    #[must_use]
    pub fn drag(&self) -> &Drag {
        &self.drag
    }
}
