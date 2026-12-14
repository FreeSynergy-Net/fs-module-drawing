//! The keys of the commands of the kind `Drawing`.
//!
//! Pattern: Value Object - the keys are made once from the kind key `drawing`, so no caller spells a key by hand.

use fs_kernel_types::{CheckedName as _, CommandKey, KindKey, TypeProblem};

/// The commands of the first slice: list and read (create and edit are cards).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawingCommands {
    /// `drawing.list`: the drawings, paged.
    pub list: CommandKey,
    /// `drawing.get`: one drawing.
    pub get: CommandKey,
}

impl DrawingCommands {
    /// The keys of the kind `drawing`.
    ///
    /// # Errors
    /// What the key types refuse; never for these words.
    pub fn new() -> Result<Self, TypeProblem> {
        let kind = KindKey::parse("drawing")?;
        Ok(Self {
            list: CommandKey::of(&kind, "list")?,
            get: CommandKey::of(&kind, "get")?,
        })
    }

    /// Both, in the order list, get.
    #[must_use]
    pub fn all(&self) -> [&CommandKey; 2] {
        [&self.list, &self.get]
    }
}
