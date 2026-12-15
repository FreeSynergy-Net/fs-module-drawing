//! Path data (the `d` of an SVG path) as a checked value.
//!
//! Pattern: Value Object (parse once at the edge) - the text is read command by command; every number must be an exact decimal and every
//! command must have a whole number of argument groups. Exponent notation is refused (a decimal is exact). The rules of the syntax are
//! those of SVG 2 (a fact of the standard); the bounds (length, commands, points) are rules of the module (data, `data/limits.toml`)
//! carried by [`PathBounds`], which never exceed the FLOORS below: the one code constant, tighten-only (a profile may be stricter,
//! never weaker).

use std::fmt;

use fs_kernel_types::Decimal;

use crate::DrawingProblem;

mod bounds;
mod commands;
mod mapped;

pub use bounds::PathBounds;
use commands::arity;

fn bad(why: impl Into<String>) -> DrawingProblem {
    DrawingProblem::PathBad(why.into())
}

/// Checked path data and the number of commands it has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathData {
    text: String,
    commands: usize,
}

impl PathData {
    /// Path data read from outside, within `bounds`. The length is checked first and the counts while reading, so nothing grows
    /// beyond the bounds.
    ///
    /// # Errors
    /// [`DrawingProblem::PathBad`] with the reason.
    pub fn parse(text: &str, bounds: &PathBounds) -> Result<Self, DrawingProblem> {
        let text = text.trim();
        if text.is_empty() {
            return Err(bad("empty"));
        }
        if text.chars().count() > bounds.longest() {
            return Err(bad("longer than allowed"));
        }
        let mut commands = 0;
        let mut points = 0;
        let mut open: Option<(char, usize, usize)> = None; // letter, arity, numbers so far
        let mut chars = text.chars().peekable();
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() || c == ',' {
                chars.next();
            } else if c.is_ascii_alphabetic() {
                Self::close(open)?;
                let (n, _) = arity(c).ok_or_else(|| bad(format!("unknown command {c}")))?;
                if commands == 0 && !c.eq_ignore_ascii_case(&'M') {
                    return Err(bad("must start with a move (M)"));
                }
                commands += 1;
                if commands > bounds.commands() {
                    return Err(bad("more commands than allowed"));
                }
                open = Some((c, n, 0));
                chars.next();
            } else {
                let mut token = String::new();
                // The two flags of an arc (the 4th and 5th number) are ONE character each (SVG 2), `a1 1 0 00.5.5` has no separator.
                if let Some((letter, _, count)) = open
                    && letter.eq_ignore_ascii_case(&'A')
                    && matches!(count % 7, 3 | 4)
                {
                    if c != '0' && c != '1' {
                        return Err(bad("a flag of an arc is 0 or 1"));
                    }
                    chars.next();
                    if let Some((_, _, count)) = open.as_mut() {
                        *count += 1;
                    }
                    continue;
                }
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
                Decimal::parse(token.trim_start_matches('+'))
                    .map_err(|_| bad(format!("\"{token}\" is no exact number")))?;
                let Some((letter, n, count)) = open.as_mut() else {
                    return Err(bad("a number without a command"));
                };
                if *n == 0 {
                    return Err(bad("Z takes no numbers"));
                }
                *count += 1;
                if *count % *n == 0 {
                    points += arity(*letter).map_or(0, |(_, placed)| placed);
                    if points > bounds.points() {
                        return Err(bad("more points than allowed"));
                    }
                }
            }
        }
        Self::close(open)?;
        Ok(Self {
            text: text.to_owned(),
            commands,
        })
    }

    fn close(open: Option<(char, usize, usize)>) -> Result<(), DrawingProblem> {
        match open {
            Some((_, n, count))
                if (n == 0 && count == 0) || (n > 0 && count > 0 && count % n == 0) =>
            {
                Ok(())
            }
            Some((c, _, _)) => Err(bad(format!("wrong number of numbers after {c}"))),
            None => Ok(()),
        }
    }

    /// The path data as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// How many commands it has.
    #[must_use]
    pub fn commands(&self) -> usize {
        self.commands
    }
}

impl fmt::Display for PathData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests;
