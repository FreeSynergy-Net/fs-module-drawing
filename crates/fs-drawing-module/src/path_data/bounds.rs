//! The bounds of one path and the code floors they never exceed.
//!
//! Pattern: Parameter Object - data with a code floor (tighten-only).

use crate::DrawingProblem;

/// FLOOR: the longest path data (characters) no profile may raise. Security floor: a fact of the module, not a default.
pub const FLOOR_PATH_LENGTH: usize = 65_536;
/// FLOOR: the most commands in one path no profile may raise.
pub const FLOOR_PATH_COMMANDS: usize = 16_384;
/// FLOOR: the most points in one path no profile may raise.
pub const FLOOR_PATH_POINTS: usize = 32_768;

/// How long, how many commands and how many points one path may have.
///
/// Pattern: Parameter Object (data with a code floor) - read from `data/limits.toml` by [`crate::DrawingLimits`]; a value above the
/// floor is refused where the bounds are made, so a `PathBounds` always lies at or under the floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathBounds {
    longest: usize,
    commands: usize,
    points: usize,
}

impl PathBounds {
    /// Bounds read from data (the edge: bare numbers become one object, once).
    ///
    /// # Errors
    /// [`DrawingProblem::LimitAboveFloor`] when one value is above its floor (stricter is allowed, weaker never), or is zero.
    pub fn new(longest: usize, commands: usize, points: usize) -> Result<Self, DrawingProblem> {
        for (name, value, floor) in [
            ("max_path_length", longest, FLOOR_PATH_LENGTH),
            ("max_path_commands", commands, FLOOR_PATH_COMMANDS),
            ("max_path_points", points, FLOOR_PATH_POINTS),
        ] {
            if value == 0 || value > floor {
                return Err(DrawingProblem::LimitAboveFloor(format!(
                    "{name} = {value} (allowed 1 to {floor})"
                )));
            }
        }
        Ok(Self {
            longest,
            commands,
            points,
        })
    }

    /// The loosest bounds there are: the floors themselves (for paths we wrote ourselves).
    #[must_use]
    pub const fn floor() -> Self {
        Self {
            longest: FLOOR_PATH_LENGTH,
            commands: FLOOR_PATH_COMMANDS,
            points: FLOOR_PATH_POINTS,
        }
    }

    /// The longest path data, in characters.
    #[must_use]
    pub fn longest(&self) -> usize {
        self.longest
    }

    /// The most commands.
    #[must_use]
    pub fn commands(&self) -> usize {
        self.commands
    }

    /// The most points.
    #[must_use]
    pub fn points(&self) -> usize {
        self.points
    }
}
