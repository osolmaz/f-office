//! VML path commands (`v:shape @path` / `v:path @v`, ECMA-376 Part 4, 14.1.2.14 and 14.1.2.19):
//! parses straight, cubic Bézier, elliptical quadrant, bounding-box arc, and angle-ellipse
//! commands (`m`, `l`, `t`, `r`, `c`, `v`, `qx`, `qy`, `at`, `ar`, `wa`, `wr`, `ae`, `al`, `x`,
//! `e`, `nf`, `ns`), substitutes `@N` formula and `#N` adjust references, handles VML's
//! omitted-zero comma syntax, and translates every point relative to `coordorigin`.

/// One path step in coordinates translated by `-coordorigin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Starts a new contour at `[x, y]`.
    Move([i64; 2]),
    /// Straight segment to `[x, y]`.
    Line([i64; 2]),
    /// Cubic Bézier segment through two controls to an end point.
    Cubic([[i64; 2]; 3]),
    /// Elliptical quadrant starting horizontally tangent from the pen to `[x, y]` (`qx`).
    QuadX([i64; 2]),
    /// Elliptical quadrant starting vertically tangent from the pen to `[x, y]` (`qy`).
    QuadY([i64; 2]),
    /// Bounding-box elliptical arc (`at`, `ar`, `wa`, `wr`).
    BoxArc {
        /// Bounding box `[left, top, right, bottom]` translated by `-coordorigin`.
        bounds: [i64; 4],
        /// Ray point `[x, y]` giving the start angle on the ellipse.
        start: [i64; 2],
        /// Ray point `[x, y]` giving the end angle on the ellipse.
        end: [i64; 2],
        /// Whether the arc sweeps clockwise (`wa`/`wr`) or counterclockwise (`at`/`ar`).
        clockwise: bool,
        /// Whether to start with a move (`ar`/`wr`) rather than a line (`at`/`wa`).
        move_to_start: bool,
    },
    /// Center/radii/angle ellipse arc (`ae`, `al`), with angles in 65,536ths of a degree CCW.
    AngleEllipse {
        /// Center `[cx, cy]` translated by `-coordorigin`.
        center: [i64; 2],
        /// Radii `[rx, ry]`.
        radii: [i64; 2],
        /// Start angle in 65,536ths of a degree (0 at +x, positive counterclockwise).
        start_fd: i64,
        /// Sweep angle in 65,536ths of a degree (positive counterclockwise).
        sweep_fd: i64,
        /// Whether to start with a move (`al`) rather than a line (`ae`).
        move_to_start: bool,
    },
    /// Closes the current contour.
    Close,
}

/// One subpath parsed from a VML path string, with its fill and stroke flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subpath {
    /// Steps in coordinates translated by `-coordorigin`.
    pub steps: Vec<Step>,
    /// Whether this subpath may be filled (`false` when `nf` appears in it).
    pub filled: bool,
    /// Whether this subpath may be stroked (`false` when `ns` appears in it).
    pub stroked: bool,
}

/// One VML path command keyword recognized by [`parse_with`].
#[derive(Clone, Copy)]
enum Command {
    Move,
    RelMove,
    Line,
    RelLine,
    Cubic,
    RelCubic,
    QuadX,
    QuadY,
    Arc {
        clockwise: bool,
        move_to_start: bool,
    },
    AngleEllipse {
        move_to_start: bool,
    },
    Close,
    NoFill,
    NoStroke,
    End,
}

/// Parses a VML path string `path` into one or more [`Subpath`]s whose coordinates have `origin`
/// (`coordorigin`) subtracted. Returns `None` when the path is empty, malformed, contains an
/// unsupported command or formula reference, or overflows `i64`.
#[must_use]
pub fn parse(path: &str, origin: (i64, i64)) -> Option<Vec<Subpath>> {
    parse_with(path, origin, &[], &[])
}

/// Parses a VML path string `path` with evaluated `v:formulas` values (`@N`) and adjust values
/// (`#N`), subtracting `origin` (`coordorigin`) from every point.
#[must_use]
pub fn parse_with(
    path: &str,
    origin: (i64, i64),
    formulas: &[i64],
    adjust: &[i64],
) -> Option<Vec<Subpath>> {
    let mut state = Parser {
        bytes: path.as_bytes(),
        pos: 0,
        origin,
        formulas,
        adjust,
        cursor: [0, 0],
        steps: Vec::new(),
        filled: true,
        stroked: true,
        out: Vec::new(),
    };
    state.run()?;
    (!state.out.is_empty()).then_some(state.out)
}

/// Mutable state while parsing a VML path string.
struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    origin: (i64, i64),
    formulas: &'a [i64],
    adjust: &'a [i64],
    cursor: [i64; 2],
    steps: Vec<Step>,
    filled: bool,
    stroked: bool,
    out: Vec<Subpath>,
}

impl Parser<'_> {
    fn run(&mut self) -> Option<()> {
        while self.skip_space() {
            let cmd = self.read_command()?;
            self.apply(cmd)?;
        }
        self.flush();
        Some(())
    }

    fn skip_space(&mut self) -> bool {
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                return true;
            }
        }
        false
    }

    fn read_command(&mut self) -> Option<Command> {
        let &first = self.bytes.get(self.pos)?;
        self.pos += 1;
        match first {
            b'm' => Some(Command::Move),
            b't' => Some(Command::RelMove),
            b'l' => Some(Command::Line),
            b'r' => Some(Command::RelLine),
            b'c' => Some(Command::Cubic),
            b'v' => Some(Command::RelCubic),
            b'x' => Some(Command::Close),
            b'e' => Some(Command::End),
            b'n' | b'q' | b'a' | b'w' => self.read_two_letter(first),
            _ => None,
        }
    }

    fn read_two_letter(&mut self, first: u8) -> Option<Command> {
        let &second = self.bytes.get(self.pos)?;
        self.pos += 1;
        match (first, second) {
            (b'n', b'f') => Some(Command::NoFill),
            (b'n', b's') => Some(Command::NoStroke),
            (b'q', b'x') => Some(Command::QuadX),
            (b'q', b'y') => Some(Command::QuadY),
            (b'a', b't') => Some(Command::Arc {
                clockwise: false,
                move_to_start: false,
            }),
            (b'a', b'r') => Some(Command::Arc {
                clockwise: false,
                move_to_start: true,
            }),
            (b'w', b'a') => Some(Command::Arc {
                clockwise: true,
                move_to_start: false,
            }),
            (b'w', b'r') => Some(Command::Arc {
                clockwise: true,
                move_to_start: true,
            }),
            (b'a', b'e') => Some(Command::AngleEllipse {
                move_to_start: false,
            }),
            (b'a', b'l') => Some(Command::AngleEllipse {
                move_to_start: true,
            }),
            _ => None,
        }
    }

    fn read_args(&mut self) -> Option<Vec<i64>> {
        let start = self.pos;
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_alphabetic() {
                break;
            }
            self.pos += 1;
        }
        let slice = std::str::from_utf8(self.bytes.get(start..self.pos)?).ok()?;
        parse_numbers_with(slice, self.formulas, self.adjust)
    }

    fn shift(&self, x: i64, y: i64) -> Option<[i64; 2]> {
        Some([x.checked_sub(self.origin.0)?, y.checked_sub(self.origin.1)?])
    }

    fn apply(&mut self, cmd: Command) -> Option<()> {
        match cmd {
            Command::Close => self.steps.push(Step::Close),
            Command::NoFill => self.filled = false,
            Command::NoStroke => self.stroked = false,
            Command::End => self.flush(),
            other => {
                let args = self.read_args()?;
                self.apply_with_args(other, &args)?;
            }
        }
        Some(())
    }

    fn apply_with_args(&mut self, cmd: Command, args: &[i64]) -> Option<()> {
        match cmd {
            Command::Move => self.apply_pairs(args, false, true),
            Command::RelMove => self.apply_pairs(args, true, true),
            Command::Line => self.apply_pairs(args, false, false),
            Command::RelLine => self.apply_pairs(args, true, false),
            Command::Cubic => self.apply_cubics(args, false),
            Command::RelCubic => self.apply_cubics(args, true),
            Command::QuadX => self.apply_quads(args, true),
            Command::QuadY => self.apply_quads(args, false),
            Command::Arc {
                clockwise,
                move_to_start,
            } => self.apply_box_arcs(args, clockwise, move_to_start),
            Command::AngleEllipse { move_to_start } => {
                self.apply_angle_ellipses(args, move_to_start)
            }
            Command::Close | Command::NoFill | Command::NoStroke | Command::End => Some(()),
        }
    }

    fn apply_pairs(&mut self, args: &[i64], relative: bool, first_moves: bool) -> Option<()> {
        if args.is_empty() || !args.len().is_multiple_of(2) {
            return None;
        }
        for (idx, pair) in args.as_chunks::<2>().0.iter().enumerate() {
            let next = if relative {
                [
                    self.cursor[0].checked_add(pair[0])?,
                    self.cursor[1].checked_add(pair[1])?,
                ]
            } else {
                *pair
            };
            self.cursor = next;
            let shifted = self.shift(next[0], next[1])?;
            let step = if first_moves && idx == 0 {
                Step::Move(shifted)
            } else {
                Step::Line(shifted)
            };
            self.steps.push(step);
        }
        Some(())
    }

    fn apply_cubics(&mut self, args: &[i64], relative: bool) -> Option<()> {
        if args.is_empty() || !args.len().is_multiple_of(6) {
            return None;
        }
        for chunk in args.as_chunks::<6>().0 {
            let base = if relative { self.cursor } else { [0, 0] };
            let point = |x: i64, y: i64| -> Option<[i64; 2]> {
                self.shift(base[0].checked_add(x)?, base[1].checked_add(y)?)
            };
            let p1 = point(chunk[0], chunk[1])?;
            let p2 = point(chunk[2], chunk[3])?;
            let p3 = point(chunk[4], chunk[5])?;
            self.cursor = [
                base[0].checked_add(chunk[4])?,
                base[1].checked_add(chunk[5])?,
            ];
            self.steps.push(Step::Cubic([p1, p2, p3]));
        }
        Some(())
    }

    fn apply_quads(&mut self, args: &[i64], horizontal_first: bool) -> Option<()> {
        if args.is_empty() || !args.len().is_multiple_of(2) {
            return None;
        }
        for pair in args.as_chunks::<2>().0 {
            self.cursor = *pair;
            let shifted = self.shift(pair[0], pair[1])?;
            self.steps.push(if horizontal_first {
                Step::QuadX(shifted)
            } else {
                Step::QuadY(shifted)
            });
        }
        Some(())
    }

    fn apply_box_arcs(&mut self, args: &[i64], clockwise: bool, move_to_start: bool) -> Option<()> {
        if args.is_empty() || !args.len().is_multiple_of(8) {
            return None;
        }
        for chunk in args.as_chunks::<8>().0 {
            let tl = self.shift(chunk[0], chunk[1])?;
            let br = self.shift(chunk[2], chunk[3])?;
            let start = self.shift(chunk[4], chunk[5])?;
            let end = self.shift(chunk[6], chunk[7])?;
            self.cursor = [chunk[6], chunk[7]];
            self.steps.push(Step::BoxArc {
                bounds: [tl[0], tl[1], br[0], br[1]],
                start,
                end,
                clockwise,
                move_to_start,
            });
        }
        Some(())
    }

    fn apply_angle_ellipses(&mut self, args: &[i64], move_to_start: bool) -> Option<()> {
        if args.is_empty() || !args.len().is_multiple_of(6) {
            return None;
        }
        for chunk in args.as_chunks::<6>().0 {
            let center = self.shift(chunk[0], chunk[1])?;
            self.steps.push(Step::AngleEllipse {
                center,
                radii: [chunk[2], chunk[3]],
                start_fd: chunk[4],
                sweep_fd: chunk[5],
                move_to_start,
            });
        }
        Some(())
    }

    fn flush(&mut self) {
        if !self.steps.is_empty() {
            self.out.push(Subpath {
                steps: std::mem::take(&mut self.steps),
                filled: self.filled,
                stroked: self.stroked,
            });
        }
        self.filled = true;
        self.stroked = true;
    }
}

/// Parses a VML argument list supporting omitted comma slots (`0`), whitespace separation, and
/// adjacent formula (`@N`), adjust (`#N`), or signed integer tokens (such as `0@2@0@2@0`).
fn parse_numbers_with(text: &str, formulas: &[i64], adjust: &[i64]) -> Option<Vec<i64>> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Some(Vec::new());
    }
    let mut out = Vec::new();
    for segment in trimmed.split(',') {
        let piece = segment.trim();
        if piece.is_empty() {
            out.push(0);
            continue;
        }
        parse_segment_tokens(piece, formulas, adjust, &mut out)?;
    }
    Some(out)
}

/// Reads one or more adjacent tokens inside a single comma-separated segment.
fn parse_segment_tokens(
    piece: &str,
    formulas: &[i64],
    adjust: &[i64],
    out: &mut Vec<i64>,
) -> Option<()> {
    let bytes = piece.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let (value, next) = read_one_token(bytes, i, formulas, adjust)?;
        out.push(value);
        i = next;
    }
    Some(())
}

/// Reads a single `@N`, `#N`, or signed integer token starting at `start`.
fn read_one_token(
    bytes: &[u8],
    start: usize,
    formulas: &[i64],
    adjust: &[i64],
) -> Option<(i64, usize)> {
    match *bytes.get(start)? {
        b'@' => {
            let (idx, end) = read_uint(bytes, start + 1)?;
            Some((*formulas.get(idx)?, end))
        }
        b'#' => {
            let (idx, end) = read_uint(bytes, start + 1)?;
            Some((adjust.get(idx).copied().unwrap_or(0), end))
        }
        b'-' | b'+' | b'0'..=b'9' => read_int(bytes, start),
        _ => None,
    }
}

fn read_uint(bytes: &[u8], start: usize) -> Option<(usize, usize)> {
    let mut end = start;
    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
    }
    if end == start {
        return None;
    }
    let text = std::str::from_utf8(bytes.get(start..end)?).ok()?;
    Some((text.parse::<usize>().ok()?, end))
}

fn read_int(bytes: &[u8], start: usize) -> Option<(i64, usize)> {
    let mut end = start;
    if matches!(bytes.get(end), Some(b'-' | b'+')) {
        end += 1;
    }
    let digits_start = end;
    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
    }
    if end == digits_start {
        return None;
    }
    let text = std::str::from_utf8(bytes.get(start..end)?).ok()?;
    Some((text.parse::<i64>().ok()?, end))
}

#[cfg(test)]
mod tests {
    use super::{Step, Subpath, parse, parse_with};

    #[test]
    fn parses_omitted_zeros_relative_lines_and_repeated_pairs() {
        let paths = parse("m,l120,r,80l,80,,e", (0, 0)).unwrap();
        assert_eq!(
            paths,
            vec![Subpath {
                steps: vec![
                    Step::Move([0, 0]),
                    Step::Line([120, 0]),
                    Step::Line([120, 80]),
                    Step::Line([0, 80]),
                    Step::Line([0, 0]),
                ],
                filled: true,
                stroked: true,
            }]
        );
    }

    #[test]
    fn translates_coordorigin_and_handles_cubics_and_subpath_flags() {
        let paths = parse(
            "m100,200c110,190,130,190,140,200xem100,220nfr40,e",
            (100, 200),
        )
        .unwrap();
        assert_eq!(paths.len(), 2);
        assert_eq!(
            paths[0],
            Subpath {
                steps: vec![
                    Step::Move([0, 0]),
                    Step::Cubic([[10, -10], [30, -10], [40, 0]]),
                    Step::Close,
                ],
                filled: true,
                stroked: true,
            }
        );
        assert_eq!(
            paths[1],
            Subpath {
                steps: vec![Step::Move([0, 20]), Step::Line([40, 20])],
                filled: false,
                stroked: true,
            }
        );
    }

    #[test]
    fn parses_adjacent_formula_tokens() {
        let formulas = [16200, 5400, 16200];
        let arrow = parse_with(
            "m@0,l@0@1,0@1,0@2@0@2@0,21600,21600,10800xe",
            (0, 0),
            &formulas,
            &[],
        )
        .unwrap();
        assert_eq!(
            arrow[0].steps,
            vec![
                Step::Move([16200, 0]),
                Step::Line([16200, 5400]),
                Step::Line([0, 5400]),
                Step::Line([0, 16200]),
                Step::Line([16200, 16200]),
                Step::Line([16200, 21600]),
                Step::Line([21600, 10800]),
                Step::Close,
            ]
        );
    }

    #[test]
    fn parses_arc_and_quadrant_commands() {
        let curved = parse_with(
            "m50,0qx0,50qy50,100wa0,0,100,100,50,100,50,0ae50,50,50,50,0,5898240xe",
            (0, 0),
            &[],
            &[],
        )
        .unwrap();
        assert_eq!(
            curved[0].steps,
            vec![
                Step::Move([50, 0]),
                Step::QuadX([0, 50]),
                Step::QuadY([50, 100]),
                Step::BoxArc {
                    bounds: [0, 0, 100, 100],
                    start: [50, 100],
                    end: [50, 0],
                    clockwise: true,
                    move_to_start: false,
                },
                Step::AngleEllipse {
                    center: [50, 50],
                    radii: [50, 50],
                    start_fd: 0,
                    sweep_fd: 5_898_240,
                    move_to_start: false,
                },
                Step::Close,
            ]
        );
    }

    #[test]
    fn rejects_unknown_commands_and_odd_pair_counts() {
        assert_eq!(parse("m0,0qb10,10e", (0, 0)), None);
        assert_eq!(parse("m10e", (0, 0)), None);
        assert_eq!(parse("", (0, 0)), None);
    }
}
