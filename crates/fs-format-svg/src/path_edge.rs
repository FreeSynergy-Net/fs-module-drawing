//! A path of the file as checked path data of the module.
//!
//! Pattern: Adapter (grammar) - ONE path grammar: craft-svg's parser (relative commands and smooth controls resolved, flags of an arc read
//! as single characters, so `a1 1 0 00.5.5` is read right). It runs behind this function; what comes out is absolute path data with exact
//! decimals, parsed again by the value object of the module.

use craft_svg::path_data::{Point, Segment, parse_path};
use fs_drawing_module::{DrawingLimits, PathData};

use crate::numbers;

/// Path data written piece by piece.
struct Text<'a> {
    out: String,
    limits: &'a DrawingLimits,
}

impl Text<'_> {
    fn word(&mut self, word: &str) {
        if !self.out.is_empty() {
            self.out.push(' ');
        }
        self.out.push_str(word);
    }

    fn number(&mut self, value: f64) -> Result<(), String> {
        let text = numbers::decimal(value, self.limits)?.to_string();
        self.word(&text);
        Ok(())
    }

    fn point(&mut self, at: Point) -> Result<(), String> {
        self.number(at.x)?;
        self.number(at.y)
    }
}

/// Absolute path data of `d`, or the reason it is not carried.
pub(crate) fn clean(d: &str, limits: &DrawingLimits) -> Result<PathData, String> {
    let subpaths = parse_path(d).map_err(|e| e.to_string())?;
    let mut text = Text {
        out: String::new(),
        limits,
    };
    for sub in &subpaths {
        text.word("M");
        text.point(sub.start)?;
        for seg in &sub.segs {
            match seg {
                Segment::Line(p) => {
                    text.word("L");
                    text.point(*p)?;
                }
                Segment::Cubic(a, b, c) => {
                    text.word("C");
                    for p in [*a, *b, *c] {
                        text.point(p)?;
                    }
                }
                Segment::Arc {
                    rx,
                    ry,
                    rot,
                    large,
                    sweep,
                    end,
                } => {
                    text.word("A");
                    for n in [*rx, *ry, *rot] {
                        text.number(n)?;
                    }
                    text.word(&u8::from(*large).to_string());
                    text.word(&u8::from(*sweep).to_string());
                    text.point(*end)?;
                }
            }
        }
        if sub.closed {
            text.word("Z");
        }
    }
    PathData::parse(&text.out, limits.max_path_length()).map_err(|e| e.to_string())
}
