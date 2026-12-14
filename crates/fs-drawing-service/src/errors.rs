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
        DrawingProblem::Unavailable(_) | DrawingProblem::Data(_) => {
            refuse(kinds::INTERNAL, why.to_string())
        }
        _ => refuse(kinds::INTERNAL, "the module failed"),
    }
}
