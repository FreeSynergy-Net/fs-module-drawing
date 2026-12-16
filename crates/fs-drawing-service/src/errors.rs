//! A refusal of the store as the refusal of the contract.
//!
//! Pattern: Adapter - a `DrawingProblem` of the module as the `Refusal` of the module contract, each with its status and reason.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`

use fs_drawing_module::DrawingProblem;
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::module::kinds;

use crate::forms::refuse;

/// The refusal for a problem of the module.
#[must_use]
pub(crate) fn refusal_of(why: &DrawingProblem) -> Refusal {
    match why {
        DrawingProblem::NotFound(id) => refuse(kinds::UNKNOWN_RECORD, format!("no drawing {id}")),
        DrawingProblem::Conflict { current } => refuse(
            kinds::CONFLICT,
            format!("changed by someone else (revision {})", current.number()),
        ),
        DrawingProblem::ShapeNotFound(id) => refuse(
            kinds::UNKNOWN_RECORD,
            format!("no shape {id} on the drawing"),
        ),
        DrawingProblem::ShapeUnplaceable(_)
        | DrawingProblem::FrameFlat
        | DrawingProblem::NotExact(_)
        | DrawingProblem::NameEmpty
        | DrawingProblem::ExtentNotPositive
        | DrawingProblem::NotANumber(_)
        | DrawingProblem::StyleNameBad(_)
        | DrawingProblem::ShapeIdBad
        | DrawingProblem::ShapeIdTwice(_)
        | DrawingProblem::PathBad(_)
        | DrawingProblem::LimitAboveFloor(_)
        | DrawingProblem::TooManyShapes
        | DrawingProblem::TooDeep
        | DrawingProblem::ShapeKindUnknown(_)
        | DrawingProblem::FrameRuleUnknown(_)
        | DrawingProblem::IconNameBad(_)
        | DrawingProblem::ShapeFieldMissing(_)
        | DrawingProblem::Type(_)
        | DrawingProblem::Data(_)
        | DrawingProblem::BoundsInverted
        | DrawingProblem::CoordinateTooFar(_)
        | DrawingProblem::TextTooLong => refuse(kinds::REJECTED, why.to_string()),
        DrawingProblem::Unavailable(_) => refuse(kinds::INTERNAL, why.to_string()),
        _ => refuse(kinds::INTERNAL, "the module failed"),
    }
}
