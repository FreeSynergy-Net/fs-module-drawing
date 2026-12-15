//! The command table of SVG path data.
//!
//! Pattern: Lookup Table - a closed set of the standard (SVG 2), in this one place.

/// Commands of SVG path data, how many numbers one group of arguments has and how many points that group places (a closed set of
/// the standard, in this one place).
const COMMANDS: [(char, usize, usize); 10] = [
    ('M', 2, 1),
    ('L', 2, 1),
    ('H', 1, 1),
    ('V', 1, 1),
    ('C', 6, 3),
    ('S', 4, 2),
    ('Q', 4, 2),
    ('T', 2, 1),
    ('A', 7, 1),
    ('Z', 0, 0),
];

pub(super) fn arity(letter: char) -> Option<(usize, usize)> {
    let upper = letter.to_ascii_uppercase();
    COMMANDS
        .iter()
        .find(|(c, _, _)| *c == upper)
        .map(|(_, n, p)| (*n, *p))
}
