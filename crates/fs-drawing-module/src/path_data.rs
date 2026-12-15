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

/// FLOOR: the longest path data (characters) no profile may raise. Security floor: a fact of the module, not a default.
pub const FLOOR_PATH_LENGTH: usize = 65_536;
/// FLOOR: the most commands in one path no profile may raise.
pub const FLOOR_PATH_COMMANDS: usize = 16_384;
/// FLOOR: the most points in one path no profile may raise.
pub const FLOOR_PATH_POINTS: usize = 32_768;

fn arity(letter: char) -> Option<(usize, usize)> {
    let upper = letter.to_ascii_uppercase();
    COMMANDS
        .iter()
        .find(|(c, _, _)| *c == upper)
        .map(|(_, n, p)| (*n, *p))
}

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
        if text.chars().count() > bounds.longest {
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
                if commands > bounds.commands {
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
                    if points > bounds.points {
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
mod tests {
    use super::*;

    fn bounds(longest: usize, commands: usize, points: usize) -> PathBounds {
        PathBounds::new(longest, commands, points).expect("within the floors")
    }

    #[test]
    fn compact_arc_flags_are_single_characters() {
        // SVG 2: the two flags of an arc are one character each and need no separator: `a1 1 0 00.5.5` is rx ry rot 0 0 x y.
        let data = PathData::parse("M 0 0 a1 1 0 00.5.5", &PathBounds::floor())
            .expect("a compact arc reads");
        assert_eq!(data.commands(), 2);
        assert!(
            PathData::parse(
                "M 0 0 a1 1 0 0 0 0.5 0.5 a1 1 0 11 2 2",
                &PathBounds::floor()
            )
            .is_ok()
        );
        assert!(
            PathData::parse("M 0 0 a1 1 0 2 0 1 1", &PathBounds::floor()).is_err(),
            "a flag is 0 or 1"
        );
    }

    #[test]
    fn the_length_is_bounded_and_at_the_limit_is_accepted() {
        let at = "M 1 2 L 3 4"; // 11 characters
        assert!(PathData::parse(at, &bounds(11, 10, 10)).is_ok());
        assert!(PathData::parse(at, &bounds(10, 10, 10)).is_err());
        let huge = format!("M 0 0 {}", "L 1 1 ".repeat(FLOOR_PATH_LENGTH));
        assert!(PathData::parse(&huge, &PathBounds::floor()).is_err());
    }

    #[test]
    fn the_commands_are_bounded() {
        let three = "M 0 0 L 1 1 Z";
        assert!(PathData::parse(three, &bounds(100, 3, 100)).is_ok());
        let refused = PathData::parse(three, &bounds(100, 2, 100));
        assert!(matches!(refused, Err(DrawingProblem::PathBad(why)) if why.contains("commands")));
        let many = format!("M 0 0 {}", "Z ".repeat(FLOOR_PATH_COMMANDS));
        assert!(
            PathData::parse(&many, &PathBounds::floor()).is_err(),
            "a hostile run of Z"
        );
    }

    #[test]
    fn the_points_are_bounded_counting_every_group() {
        // M 1 point, C 3 points, a second group of C 3 more: 7.
        let path = "M 0 0 C 1 1 2 2 3 3 4 4 5 5 6 6";
        assert!(PathData::parse(path, &bounds(100, 10, 7)).is_ok());
        let refused = PathData::parse(path, &bounds(100, 10, 6));
        assert!(matches!(refused, Err(DrawingProblem::PathBad(why)) if why.contains("points")));
        // implicit repeats of one command count too, with few commands.
        let repeats = format!("M 0 0 L {}", "1 1 ".repeat(FLOOR_PATH_POINTS));
        assert!(PathData::parse(&repeats, &PathBounds::floor()).is_err());
    }

    #[test]
    fn a_value_above_a_floor_is_refused_and_the_floor_itself_is_taken() {
        assert!(PathBounds::new(FLOOR_PATH_LENGTH, FLOOR_PATH_COMMANDS, FLOOR_PATH_POINTS).is_ok());
        for (l, c, p) in [
            (FLOOR_PATH_LENGTH + 1, 1, 1),
            (1, FLOOR_PATH_COMMANDS + 1, 1),
            (1, 1, FLOOR_PATH_POINTS + 1),
            (0, 1, 1),
        ] {
            assert!(
                matches!(
                    PathBounds::new(l, c, p),
                    Err(DrawingProblem::LimitAboveFloor(_))
                ),
                "{l} {c} {p}"
            );
        }
        // Mutant guard: the floors are the agreed ceilings; raising one must be a visible, deliberate change.
        assert_eq!(
            (FLOOR_PATH_LENGTH, FLOOR_PATH_COMMANDS, FLOOR_PATH_POINTS),
            (65_536, 16_384, 32_768)
        );
    }
}
