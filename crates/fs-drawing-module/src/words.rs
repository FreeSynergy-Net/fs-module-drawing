//! A data file that does not read, as the problem of the module.
//!
//! Pattern: Facade (one helper) - the same words for every data file of the module.

use crate::DrawingProblem;

/// A data file that does not read, as the problem of the module.
pub(crate) fn unreadable(what: &str, why: impl std::fmt::Display) -> DrawingProblem {
    DrawingProblem::Data(format!("{what}: {why}"))
}
