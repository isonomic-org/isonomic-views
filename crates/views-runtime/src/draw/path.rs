// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Path data for a drawing's `Path`: the commands of SVG path data, without arcs. Parsing
//! never fails: what comes before a mistake is kept and the mistake is reported.

/// A point in the drawing's own units.
pub type Pt = (f64, f64);

/// One step of a path, in absolute coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Seg {
    Move(Pt),
    Line(Pt),
    /// A quadratic curve: control point, end.
    Quad(Pt, Pt),
    /// A cubic curve: two control points, end.
    Cubic(Pt, Pt, Pt),
    Close,
}

/// More steps than this in one path are left out, with a problem.
pub const MAX_SEGMENTS: usize = 4_000;

/// A parsed path and, when part of it could not be read, what went wrong.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathData {
    pub segs: Vec<Seg>,
    pub problem: Option<String>,
}

impl PathData {
    /// The smallest box holding every point the path names: (min x, min y, max x, max y).
    pub fn bounds(&self) -> Option<(f64, f64, f64, f64)> {
        let mut b: Option<(f64, f64, f64, f64)> = None;
        let mut add = |(x, y): Pt| {
            b = Some(match b {
                None => (x, y, x, y),
                Some((a, c, d, e)) => (a.min(x), c.min(y), d.max(x), e.max(y)),
            });
        };
        for s in &self.segs {
            match *s {
                Seg::Move(p) | Seg::Line(p) => add(p),
                Seg::Quad(c, p) => {
                    add(c);
                    add(p)
                }
                Seg::Cubic(c, d, p) => {
                    add(c);
                    add(d);
                    add(p)
                }
                Seg::Close => {}
            }
        }
        b
    }
}

struct Reader<'a> {
    s: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.at < self.s.len()
            && (self.s[self.at].is_ascii_whitespace() || self.s[self.at] == b',')
        {
            self.at += 1;
        }
    }

    fn command(&mut self) -> Option<u8> {
        self.skip();
        let c = *self.s.get(self.at)?;
        c.is_ascii_alphabetic().then(|| {
            self.at += 1;
            c
        })
    }

    fn number(&mut self) -> Option<f64> {
        self.skip();
        let start = self.at;
        let mut end = start;
        let s = self.s;
        if end < s.len() && (s[end] == b'-' || s[end] == b'+') {
            end += 1;
        }
        let mut dot = false;
        let mut digits = false;
        while end < s.len() && (s[end].is_ascii_digit() || (s[end] == b'.' && !dot)) {
            dot |= s[end] == b'.';
            digits |= s[end].is_ascii_digit();
            end += 1;
        }
        if digits && end < s.len() && (s[end] == b'e' || s[end] == b'E') {
            let mut e = end + 1;
            if e < s.len() && (s[e] == b'-' || s[e] == b'+') {
                e += 1;
            }
            if e < s.len() && s[e].is_ascii_digit() {
                while e < s.len() && s[e].is_ascii_digit() {
                    e += 1;
                }
                end = e;
            }
        }
        if !digits {
            return None;
        }
        let n: f64 = std::str::from_utf8(&s[start..end]).ok()?.parse().ok()?;
        self.at = end;
        n.is_finite().then_some(n)
    }

    fn more(&mut self) -> bool {
        self.skip();
        self.s
            .get(self.at)
            .is_some_and(|c| c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.'))
    }
}

/// Reads SVG-style path data: `M L H V C S Q T Z`, upper case absolute and lower case
/// relative. Arcs (`A`) are not read.
pub fn parse_path(d: &str) -> PathData {
    let mut r = Reader {
        s: d.as_bytes(),
        at: 0,
    };
    let mut out = PathData::default();
    let mut cur: Pt = (0.0, 0.0);
    let mut start: Pt = (0.0, 0.0);
    // The last control point, for the smooth curves S and T.
    let mut last_cubic: Option<Pt> = None;
    let mut last_quad: Option<Pt> = None;
    let mut cmd: Option<u8> = None;
    loop {
        if out.segs.len() >= MAX_SEGMENTS {
            out.problem = Some(format!(
                "the path has more than {MAX_SEGMENTS} steps; the rest is left out"
            ));
            break;
        }
        let c = match r.command() {
            Some(c) => c,
            None if r.at >= r.s.len() => break,
            // Numbers after a command repeat it; after M they are lines.
            None => match cmd {
                Some(b'M') => b'L',
                Some(b'm') => b'l',
                Some(c) if !matches!(c, b'Z' | b'z') && r.more() => c,
                _ => {
                    out.problem = Some(format!(
                        "unexpected '{}' at {}",
                        d[r.at..].chars().next().unwrap_or(' '),
                        r.at
                    ));
                    break;
                }
            },
        };
        if out.segs.is_empty() && !matches!(c, b'M' | b'm') {
            out.problem = Some("path data starts with M (move to)".into());
            break;
        }
        let rel = c.is_ascii_lowercase();
        let base = if rel { cur } else { (0.0, 0.0) };
        let pt =
            |r: &mut Reader| -> Option<Pt> { Some((r.number()? + base.0, r.number()? + base.1)) };
        let at = r.at;
        let seg = match c.to_ascii_uppercase() {
            b'M' => pt(&mut r).map(|p| {
                start = p;
                Seg::Move(p)
            }),
            b'L' => pt(&mut r).map(Seg::Line),
            b'H' => r.number().map(|x| Seg::Line((x + base.0, cur.1))),
            b'V' => r.number().map(|y| Seg::Line((cur.0, y + base.1))),
            b'C' => (|| Some(Seg::Cubic(pt(&mut r)?, pt(&mut r)?, pt(&mut r)?)))(),
            b'S' => (|| {
                let c1 = last_cubic.map_or(cur, |c| (2.0 * cur.0 - c.0, 2.0 * cur.1 - c.1));
                Some(Seg::Cubic(c1, pt(&mut r)?, pt(&mut r)?))
            })(),
            b'Q' => (|| Some(Seg::Quad(pt(&mut r)?, pt(&mut r)?)))(),
            b'T' => {
                let c1 = last_quad.map_or(cur, |c| (2.0 * cur.0 - c.0, 2.0 * cur.1 - c.1));
                pt(&mut r).map(|p| Seg::Quad(c1, p))
            }
            b'Z' => Some(Seg::Close),
            b'A' => {
                out.problem = Some("arcs (A) are not drawn; use C or Q curves".into());
                break;
            }
            other => {
                out.problem = Some(format!("'{}' is not a path command", other as char));
                break;
            }
        };
        let Some(seg) = seg else {
            out.problem = Some(format!("'{}' at {at} needs more numbers", c as char));
            break;
        };
        last_cubic = None;
        last_quad = None;
        cur = match seg {
            Seg::Move(p) | Seg::Line(p) => p,
            Seg::Quad(q, p) => {
                last_quad = Some(q);
                p
            }
            Seg::Cubic(_, q, p) => {
                last_cubic = Some(q);
                p
            }
            Seg::Close => start,
        };
        cmd = Some(c);
        out.segs.push(seg);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_absolute_and_relative() {
        let p = parse_path("M10 10 h 5 v5 l-5 0 z");
        assert_eq!(p.problem, None);
        assert_eq!(
            p.segs,
            vec![
                Seg::Move((10., 10.)),
                Seg::Line((15., 10.)),
                Seg::Line((15., 15.)),
                Seg::Line((10., 15.)),
                Seg::Close
            ]
        );
        assert_eq!(p.bounds(), Some((10., 10., 15., 15.)));
    }

    #[test]
    fn repeats_and_curves() {
        let p = parse_path("M0,0 10,0 20,0 Q 25 5 30 0 T 40 0 C1 1 2 2 3 3 S 5 5 6 6");
        assert_eq!(p.problem, None);
        assert_eq!(p.segs.len(), 7);
        assert_eq!(p.segs[4], Seg::Quad((35., -5.), (40., 0.)));
    }

    #[test]
    fn keeps_what_comes_before_a_mistake() {
        let p = parse_path("M0 0 L10 10 L 5");
        assert_eq!(p.segs.len(), 2);
        assert!(p.problem.is_some());
        assert!(parse_path("L 1 1").problem.is_some());
        assert!(parse_path("M0 0 A 1 1 0 0 0 2 2").problem.is_some());
        assert!(parse_path("M0 0 X").problem.is_some());
        assert_eq!(parse_path("").segs, vec![]);
        assert_eq!(parse_path("").problem, None);
    }

    #[test]
    fn never_panics_on_any_prefix() {
        let d = "M 1e2,-3.5e-1 c.5.5-1-1 2 2 s3,3 4,4 q1 1 2 2 t 3 3 z m 1 1 H 9 V 9 Z";
        for i in 0..=d.len() {
            let _ = parse_path(&d[..i]);
        }
    }
}
