//! Why the module refuses a call or a value.
//!
//! Pattern: Value Object (a closed set of refusals, each with what the caller needs to say it).

use std::fmt;

use fs_kernel_types::TypeProblem;

use crate::DrawingId;

/// A call or a value the module does not take.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DrawingProblem {
    /// No drawing has this id.
    NotFound(DrawingId),
    /// A name (of a drawing) is empty.
    NameEmpty,
    /// A canvas or a shape extent whose width or height is zero, negative or no number.
    ExtentNotPositive,
    /// A coordinate that is no exact decimal number.
    NotANumber(String),
    /// A style name that is not a dotted lower-case name (a raw colour is refused here).
    StyleNameBad(String),
    /// A shape id that is empty or has blanks.
    ShapeIdBad,
    /// Two shapes of one drawing have this id.
    ShapeIdTwice(String),
    /// Path data that is empty, too long or not made of path commands and numbers.
    PathBad(String),
    /// A configured limit above its code floor (or zero): stricter limits are allowed, weaker never.
    LimitAboveFloor(String),
    /// More shapes than the rules of the module allow.
    TooManyShapes,
    /// Groups nested deeper than the rules of the module allow.
    TooDeep,
    /// The word names no kind of shape.
    ShapeKindUnknown(String),
    /// A shape lacks a value its kind needs.
    ShapeFieldMissing(String),
    /// A value that is of the wrong form (a language tag, a text).
    Type(TypeProblem),
    /// Data (the limits or the samples) that cannot be read; the text says where.
    Data(String),
    /// A box whose second corner lies before the first.
    BoundsInverted,
    /// A number beyond the farthest coordinate the rules allow.
    CoordinateTooFar(String),
    /// A text longer than the rules allow.
    TextTooLong,
    /// The drawing changed since the revision the caller expected; the one now is given.
    Conflict {
        /// The revision the drawing has now.
        current: crate::Revision,
    },
    /// No shape of the drawing has this id.
    ShapeNotFound(String),
    /// The shape has no box of its own (a text), so no frame can be given to it.
    ShapeUnplaceable(String),
    /// A flat box (no width or no height) cannot be given a width or height it does not have.
    FrameFlat,
    /// A scale whose result is not a finite decimal: it would have to be rounded.
    NotExact(String),
    /// A rule word that is neither `box` nor `segment`.
    FrameRuleUnknown(String),
    /// An icon name that is not a plain freedesktop-style name (carries the code of the shared name type).
    IconNameBad(String),
    /// The store itself failed; nothing was changed.
    Unavailable(String),
}

impl From<TypeProblem> for DrawingProblem {
    fn from(why: TypeProblem) -> Self {
        Self::Type(why)
    }
}

impl fmt::Display for DrawingProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "no drawing {id}"),
            Self::NameEmpty => f.write_str("the name is empty"),
            Self::ExtentNotPositive => f.write_str("a width and a height must be above zero"),
            Self::NotANumber(t) => write!(f, "\"{t}\" is no exact number"),
            Self::StyleNameBad(t) => write!(f, "\"{t}\" is no style name (like stroke.default)"),
            Self::ShapeIdBad => f.write_str("a shape id must be one word without blanks"),
            Self::ShapeIdTwice(id) => write!(f, "the shape id {id} is used twice"),
            Self::PathBad(why) => write!(f, "the path data is not valid: {why}"),
            Self::LimitAboveFloor(what) => write!(f, "the limit is above its floor: {what}"),
            Self::TooManyShapes => f.write_str("the drawing has more shapes than allowed"),
            Self::TooDeep => f.write_str("the groups are nested deeper than allowed"),
            Self::ShapeKindUnknown(k) => write!(f, "no shape kind \"{k}\""),
            Self::ShapeFieldMissing(n) => write!(f, "the shape needs \"{n}\""),
            Self::Type(why) => write!(f, "{why:?}"),
            Self::Data(why) => write!(f, "the data cannot be read: {why}"),
            Self::BoundsInverted => f.write_str("the box ends before it starts"),
            Self::CoordinateTooFar(n) => write!(f, "{n} is beyond the farthest coordinate allowed"),
            Self::TextTooLong => f.write_str("the text is longer than allowed"),
            Self::Conflict { current } => {
                write!(
                    f,
                    "the drawing changed meanwhile (now at revision {})",
                    current.number()
                )
            }
            Self::ShapeNotFound(id) => write!(f, "no shape {id} on the drawing"),
            Self::ShapeUnplaceable(id) => write!(f, "the shape {id} has no box to place"),
            Self::FrameFlat => f.write_str("a flat shape cannot be given a size it does not have"),
            Self::NotExact(sum) => write!(f, "{sum} is no exact decimal (it would be rounded)"),
            Self::FrameRuleUnknown(w) => write!(f, "no frame rule \"{w}\" (box or segment)"),
            Self::IconNameBad(n) => write!(f, "not an icon name ({n}), like draw-line"),
            Self::Unavailable(why) => write!(f, "the store failed: {why}"),
        }
    }
}

impl std::error::Error for DrawingProblem {}
