//! Path data (the `d` of an SVG path) as a checked value.
//!
//! Pattern: Value Object (parse once at the edge) - the text is read command by command; every number must be an exact decimal and every
//! command must have a whole number of argument groups. Exponent notation is refused (a decimal is exact). The rules of the syntax are
//! those of SVG 2 (a fact of the standard); the longest path is a rule of the module (data).

use std::fmt;

use fs_kernel_types::Decimal;

use crate::DrawingProblem;

/// Commands of SVG path data and how many numbers one group of arguments has (a closed set of the standard, in this one place).
const COMMANDS: [(char, usize); 10] = [
    ('M', 2),
    ('L', 2),
    ('H', 1),
    ('V', 1),
    ('C', 6),
    ('S', 4),
    ('Q', 4),
    ('T', 2),
    ('A', 7),
    ('Z', 0),
];

fn arity(letter: char) -> Option<usize> {
    let upper = letter.to_ascii_uppercase();
    COMMANDS.iter().find(|(c, _)| *c == upper).map(|(_, n)| *n)
}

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
    /// Path data read from outside, at most `longest` characters.
    ///
    /// # Errors
    /// [`DrawingProblem::PathBad`] with the reason.
    pub fn parse(text: &str, longest: usize) -> Result<Self, DrawingProblem> {
        let text = text.trim();
        if text.is_empty() {
            return Err(bad("empty"));
        }
        if text.chars().count() > longest {
            return Err(bad("longer than allowed"));
        }
        let mut commands = 0;
        let mut open: Option<(char, usize, usize)> = None; // letter, arity, numbers so far
        let mut chars = text.chars().peekable();
        while let Some(&c) = chars.peek() {
            if c.is_whitespace() || c == ',' {
                chars.next();
            } else if c.is_ascii_alphabetic() {
                Self::close(open)?;
                let n = arity(c).ok_or_else(|| bad(format!("unknown command {c}")))?;
                if commands == 0 && !c.eq_ignore_ascii_case(&'M') {
                    return Err(bad("must start with a move (M)"));
                }
                commands += 1;
                open = Some((c, n, 0));
                chars.next();
            } else {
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
                Decimal::parse(token.trim_start_matches('+'))
                    .map_err(|_| bad(format!("\"{token}\" is no exact number")))?;
                let Some((_, n, count)) = open.as_mut() else {
                    return Err(bad("a number without a command"));
                };
                if *n == 0 {
                    return Err(bad("Z takes no numbers"));
                }
                *count += 1;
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
