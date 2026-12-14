//! The proposal being made: the things to make and what was left out.
//!
//! Pattern: Builder - collects the `Made` things (each place once, in order) and the `LeftOut` lines; it is the only thing that turns
//! them into a `Reading`. Nothing here decides what a shape is.

use fs_kernel_interfaces::object::{LeftOut, Made, Reading};

/// A reading under construction.
#[derive(Debug, Default)]
pub(crate) struct Proposal {
    made: Vec<Made>,
    left_out: Vec<LeftOut>,
}

impl Proposal {
    /// How many things are made so far.
    pub(crate) fn count(&self) -> usize {
        self.made.len()
    }

    /// The place the next thing will have.
    pub(crate) fn next_place(&self) -> u32 {
        u32::try_from(self.made.len()).unwrap_or(u32::MAX)
    }

    /// Adds a thing.
    pub(crate) fn make(&mut self, one: Made) {
        self.made.push(one);
    }

    /// Notes a part that was not carried.
    pub(crate) fn leave(&mut self, what: &str, reason: &str) {
        self.left_out.push(LeftOut::new(what, reason));
    }

    /// The proposal as a reading.
    pub(crate) fn into_reading(self) -> Reading {
        let mut reading = Reading::default();
        reading.made = self.made;
        reading.left_out = self.left_out;
        reading
    }
}
