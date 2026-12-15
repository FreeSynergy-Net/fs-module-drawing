//! Path data carried through a map (a move and/or a resize).
//!
//! Pattern: Visitor over the numbers of the path - each number is told which side it belongs to (a place along x or y, a length, a
//! turn, a flag) by the command table of the standard; a lower-case command is relative, so only its lengths scale, never shift.

use fs_kernel_types::Decimal;

use super::{PathBounds, PathData, arity, bad};
use crate::{DrawingProblem, Remap};

/// What the number at `index` of a group of `letter` is.
enum Role {
    PlaceX,
    PlaceY,
    LengthX,
    LengthY,
    Turn,
    Flag,
}

/// The closed set of the SVG path grammar: the role of the `index`-th number of a group, for an upper-case `letter`.
fn role(letter: char, index: usize) -> Role {
    match (letter, index) {
        ('A', 0) => Role::LengthX,
        ('A', 1) => Role::LengthY,
        ('A', 2) => Role::Turn,
        ('A', 3 | 4) => Role::Flag,
        ('H', _) | ('A', 5) => Role::PlaceX,
        ('V' | 'A', _) => Role::PlaceY,
        (_, i) if i % 2 == 0 => Role::PlaceX,
        _ => Role::PlaceY,
    }
}

fn carried(
    letter: char,
    first_move: bool,
    index: usize,
    value: &Decimal,
    map: &Remap,
) -> Result<Decimal, DrawingProblem> {
    let relative = letter.is_ascii_lowercase() && !first_move;
    match role(letter.to_ascii_uppercase(), index) {
        Role::PlaceX if relative => map.across(value),
        Role::PlaceX => map.x(value),
        Role::PlaceY if relative => map.down(value),
        Role::PlaceY => map.y(value),
        Role::LengthX => map.across(value),
        Role::LengthY => map.down(value),
        Role::Turn if value.is_zero() || map.is_uniform() => Ok(*value),
        Role::Turn => Err(bad("a turned arc cannot be scaled to another shape")),
        Role::Flag => Ok(*value),
    }
}

impl PathData {
    /// The path with every number carried through `map`; the commands stay as they are.
    ///
    /// # Errors
    /// What an exact number refuses, or [`DrawingProblem::PathBad`] for a turned arc that would change its shape.
    pub fn mapped(&self, map: &Remap) -> Result<Self, DrawingProblem> {
        let mut out: Vec<String> = Vec::new();
        let (mut letter, mut count, mut commands) = ('M', 0_usize, 0_usize);
        let mut chars = self.text.chars().peekable();
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() || c == ',' {
                chars.next();
            } else if c.is_ascii_alphabetic() {
                (letter, count) = (c, 0);
                commands += 1;
                out.push(c.to_string());
                chars.next();
            } else {
                let index = count % arity(letter).map_or(1, |(n, _)| n.max(1));
                count += 1;
                if letter.eq_ignore_ascii_case(&'A') && matches!(index, 3 | 4) {
                    out.push(c.to_string());
                    chars.next();
                    continue;
                }
                let mut token = String::new();
                if matches!(c, '+' | '-') {
                    token.push(c);
                    chars.next();
                }
                let mut dot = false;
                while let Some(&d) = chars.peek() {
                    if d.is_ascii_digit() || (d == '.' && !dot) {
                        dot |= d == '.';
                        token.push(d);
                        chars.next();
                    } else {
                        break;
                    }
                }
                // the first pair of the first `m` is a place, the pairs after it are steps (SVG 2)
                let first_move = commands == 1 && letter == 'm' && count <= 2;
                let value = Decimal::parse(token.trim_start_matches('+'))
                    .map_err(|_| DrawingProblem::NotANumber(token.clone()))?;
                out.push(carried(letter, first_move, index, &value, map)?.to_string());
            }
        }
        Self::parse(&out.join(" "), &PathBounds::floor())
    }
}
