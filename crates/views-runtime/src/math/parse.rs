// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reads the subset of TeX that `Math` takes into a tree. Reading never fails: a command it
//! does not know is kept as its source text, and the problem is reported.

use super::symbols::{self, Class};

/// More than this many characters of source are not read.
pub const MAX_TEX: usize = 4_000;
/// Groups nested deeper than this are read as plain text.
const MAX_DEPTH: usize = 32;

/// One part of a formula.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Atom {
    /// A letter, number, operator or symbol; `italic` for a single Latin letter.
    Sym {
        text: String,
        class: Class,
        italic: bool,
        spoken: String,
    },
    /// An upright word such as `sin`, which takes limits below in display form when `limits`.
    Func {
        name: String,
        limits: bool,
    },
    Group(Vec<Atom>),
    Scripts {
        base: Box<Atom>,
        sup: Option<Box<Atom>>,
        sub: Option<Box<Atom>>,
    },
    Frac(Box<Atom>, Box<Atom>),
    Sqrt {
        body: Box<Atom>,
        index: Option<Box<Atom>>,
    },
    /// Upright text from `\text{..}`.
    Text(String),
    /// A space this many em wide.
    Space(f64),
    /// Brackets that grow to what they hold, from `\left( .. \right)`.
    Fenced {
        open: String,
        body: Vec<Atom>,
        close: String,
    },
    /// Bold or upright letters.
    Font {
        bold: bool,
        body: Box<Atom>,
    },
    /// A line over what it holds, or an accent.
    Over {
        body: Box<Atom>,
        mark: String,
    },
    /// Source that could not be read, drawn as it was written.
    Source(String),
}

/// A formula read from TeX, with the problems found on the way.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Formula {
    pub atoms: Vec<Atom>,
    pub problems: Vec<String>,
}

struct Reader<'a> {
    chars: Vec<char>,
    at: usize,
    problems: &'a mut Vec<String>,
}

/// Reads `tex`.
pub fn parse_tex(tex: &str) -> Formula {
    let mut problems = vec![];
    let mut src: String = tex.chars().take(MAX_TEX).collect();
    if src.len() < tex.len() {
        problems.push(format!(
            "the formula is longer than {MAX_TEX} characters; the rest is left out"
        ));
        // A cut in the middle of a command reads as the command's start.
        src.push(' ');
    }
    let mut r = Reader {
        chars: src.chars().collect(),
        at: 0,
        problems: &mut problems,
    };
    let mut atoms = r.list(0, false);
    while r.at < r.chars.len() {
        // A stray closing brace or `\right`.
        r.problem(format!("unmatched '{}'", r.chars[r.at]));
        r.at += 1;
        atoms.extend(r.list(0, false));
    }
    Formula { atoms, problems }
}

impl Reader<'_> {
    fn problem(&mut self, p: String) {
        if !self.problems.contains(&p) {
            self.problems.push(p);
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    /// Atoms up to a `}` (left in place) or the end; stops at `\right` when `fenced`.
    fn list(&mut self, depth: usize, fenced: bool) -> Vec<Atom> {
        let mut out: Vec<Atom> = vec![];
        loop {
            self.skip_space();
            let Some(c) = self.peek() else { break };
            if c == '}' {
                break;
            }
            if fenced && self.at_word("\\right") {
                break;
            }
            if c == '^' || c == '_' {
                self.at += 1;
                let arg = self.argument(depth + 1);
                let base = out.pop().unwrap_or(Atom::Group(vec![]));
                out.push(attach(base, c == '^', arg, self));
                continue;
            }
            if c == '\'' {
                self.at += 1;
                let base = out.pop().unwrap_or(Atom::Group(vec![]));
                let prime = sym("′", Class::Ord, false, "prime");
                out.push(attach(base, true, prime, self));
                continue;
            }
            if let Some(a) = self.atom(depth) {
                out.push(a);
            }
        }
        out
    }

    fn at_word(&self, w: &str) -> bool {
        let w: Vec<char> = w.chars().collect();
        self.chars.get(self.at..self.at + w.len()) == Some(&w[..])
            && !self
                .chars
                .get(self.at + w.len())
                .is_some_and(|c| c.is_ascii_alphabetic())
    }

    /// The argument of `^`, `_` or a command: a group or one atom.
    fn argument(&mut self, depth: usize) -> Atom {
        self.skip_space();
        if depth > MAX_DEPTH {
            return self.too_deep();
        }
        match self.peek() {
            None => Atom::Group(vec![]),
            Some('{') => self.group(depth),
            Some(c) if c.is_ascii_digit() => {
                self.at += 1;
                sym(&c.to_string(), Class::Ord, false, &c.to_string())
            }
            Some('}') => Atom::Group(vec![]),
            Some(_) => self.atom(depth).unwrap_or(Atom::Group(vec![])),
        }
    }

    fn group(&mut self, depth: usize) -> Atom {
        self.at += 1;
        if depth >= MAX_DEPTH {
            self.problem(format!("groups nest deeper than {MAX_DEPTH}"));
            let start = self.at;
            let mut open = 1;
            while let Some(c) = self.peek() {
                self.at += 1;
                open += (c == '{') as i32 - (c == '}') as i32;
                if open == 0 {
                    break;
                }
            }
            return Atom::Source(self.chars[start..self.at].iter().collect());
        }
        let inner = self.list(depth + 1, false);
        if self.peek() == Some('}') {
            self.at += 1;
        }
        Atom::Group(inner)
    }

    /// The raw text of a `{..}` argument, for `\text`.
    fn raw(&mut self) -> String {
        self.skip_space();
        if self.peek() != Some('{') {
            return self
                .peek()
                .map(|c| {
                    self.at += 1;
                    c.to_string()
                })
                .unwrap_or_default();
        }
        self.at += 1;
        let mut open = 1;
        let mut s = String::new();
        while let Some(c) = self.peek() {
            self.at += 1;
            open += (c == '{') as i32 - (c == '}') as i32;
            if open == 0 {
                break;
            }
            s.push(c);
        }
        s
    }

    fn atom(&mut self, depth: usize) -> Option<Atom> {
        let c = self.peek()?;
        if depth > MAX_DEPTH {
            return Some(self.too_deep());
        }
        if c == '{' {
            return Some(self.group(depth));
        }
        if c == '\\' {
            return self.command(depth);
        }
        self.at += 1;
        if c.is_ascii_digit() || c == '.' {
            let mut s = c.to_string();
            while let Some(d) = self.peek().filter(|d| d.is_ascii_digit() || *d == '.') {
                s.push(d);
                self.at += 1;
            }
            return Some(sym(&s, Class::Ord, false, &s));
        }
        if c == '~' {
            return Some(Atom::Space(0.25));
        }
        if c == '&' {
            self.problem("'&' (alignment) is not supported".into());
            return Some(Atom::Source("&".into()));
        }
        let class = symbols::char_class(c);
        let text = if c == '-' {
            "−".to_string()
        } else if c == '*' {
            "∗".to_string()
        } else {
            c.to_string()
        };
        let spoken = symbols::char_spoken(c)
            .map(str::to_string)
            .unwrap_or_else(|| c.to_string());
        Some(sym(&text, class, c.is_alphabetic(), &spoken))
    }

    fn command(&mut self, depth: usize) -> Option<Atom> {
        self.at += 1;
        let start = self.at;
        match self.peek() {
            None => {
                self.problem("a lone '\\' at the end".into());
                return Some(Atom::Source("\\".into()));
            }
            Some(c) if !c.is_ascii_alphabetic() => self.at += 1,
            Some(_) => {
                while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                    self.at += 1;
                }
            }
        }
        let name: String = self.chars[start..self.at].iter().collect();
        if let Some(w) = symbols::space(&name) {
            return Some(Atom::Space(w));
        }
        if name == "\\" {
            self.problem("line breaks (\\\\) are not supported; write one formula per Math".into());
            return Some(Atom::Space(1.0));
        }
        if let Some(s) = symbols::symbol(&name) {
            return Some(sym(s.text, s.class, false, s.spoken));
        }
        if symbols::FUNCTIONS.contains(&name.as_str()) {
            return Some(Atom::Func {
                limits: symbols::takes_limits(&name),
                name,
            });
        }
        Some(match name.as_str() {
            "frac" | "dfrac" | "tfrac" => {
                let a = self.argument(depth + 1);
                let b = self.argument(depth + 1);
                Atom::Frac(Box::new(a), Box::new(b))
            }
            "sqrt" => {
                self.skip_space();
                let index = (self.peek() == Some('[')).then(|| {
                    self.at += 1;
                    let mut inner = vec![];
                    while let Some(c) = self.peek() {
                        if c == ']' {
                            self.at += 1;
                            break;
                        }
                        match self.atom(depth + 1) {
                            Some(a) => inner.push(a),
                            None => break,
                        }
                    }
                    Box::new(Atom::Group(inner))
                });
                Atom::Sqrt {
                    body: Box::new(self.argument(depth + 1)),
                    index,
                }
            }
            "text" | "textrm" | "mbox" | "operatorname" => Atom::Text(self.raw()),
            "mathbf" | "boldsymbol" | "bm" => Atom::Font {
                bold: true,
                body: Box::new(self.argument(depth + 1)),
            },
            "mathrm" | "mathit" | "mathsf" | "mathtt" | "mathcal" | "mathbb" => Atom::Font {
                bold: false,
                body: Box::new(self.argument(depth + 1)),
            },
            "overline" | "bar" => self.over(depth, "‾"),
            "hat" | "widehat" => self.over(depth, "^"),
            "tilde" | "widetilde" => self.over(depth, "~"),
            "vec" => self.over(depth, "→"),
            "dot" => self.over(depth, "˙"),
            "left" => self.fenced(depth),
            "right" => {
                self.problem("'\\right' without '\\left'".into());
                let _ = self.delimiter();
                return None;
            }
            "limits" | "nolimits" | "displaystyle" | "textstyle" => return None,
            _ => {
                self.problem(format!("'\\{name}' is not supported"));
                Atom::Source(format!("\\{name}"))
            }
        })
    }

    fn over(&mut self, depth: usize, mark: &str) -> Atom {
        Atom::Over {
            body: Box::new(self.argument(depth + 1)),
            mark: mark.into(),
        }
    }

    /// Everything left, read as plain text once nesting passes `MAX_DEPTH`.
    fn too_deep(&mut self) -> Atom {
        self.problem(format!("formulas nest deeper than {MAX_DEPTH}"));
        let rest: String = self.chars[self.at..].iter().collect();
        self.at = self.chars.len();
        Atom::Source(rest)
    }

    /// The bracket after `\left` or `\right`; `.` is none.
    fn delimiter(&mut self) -> String {
        self.skip_space();
        match self.peek() {
            Some('\\') => {
                self.at += 1;
                let start = self.at;
                while self.peek().is_some_and(|c| c.is_ascii_alphabetic()) {
                    self.at += 1;
                }
                if self.at == start && self.peek().is_some() {
                    self.at += 1;
                }
                let name: String = self.chars[start..self.at].iter().collect();
                symbols::symbol(&name)
                    .map(|s| s.text.to_string())
                    .unwrap_or_default()
            }
            Some('.') => {
                self.at += 1;
                String::new()
            }
            Some(c) if c != '}' => {
                self.at += 1;
                c.to_string()
            }
            _ => String::new(),
        }
    }

    fn fenced(&mut self, depth: usize) -> Atom {
        if depth >= MAX_DEPTH {
            return self.too_deep();
        }
        let open = self.delimiter();
        let body = self.list(depth + 1, true);
        let close = if self.at_word("\\right") {
            self.at += "\\right".len();
            self.delimiter()
        } else {
            self.problem("'\\left' without '\\right'".into());
            String::new()
        };
        Atom::Fenced { open, body, close }
    }
}

fn sym(text: &str, class: Class, italic: bool, spoken: &str) -> Atom {
    Atom::Sym {
        text: text.into(),
        class,
        italic,
        spoken: spoken.into(),
    }
}

/// `base` with a script added; a second script of the same kind is a problem.
fn attach(base: Atom, up: bool, arg: Atom, r: &mut Reader) -> Atom {
    let (base, mut sup, mut sub) = match base {
        Atom::Scripts { base, sup, sub } => (base, sup, sub),
        other => (Box::new(other), None, None),
    };
    let slot = if up { &mut sup } else { &mut sub };
    if slot.is_some() {
        r.problem(format!(
            "double {}",
            if up { "superscript" } else { "subscript" }
        ));
    }
    *slot = Some(Box::new(arg));
    Atom::Scripts { base, sup, sub }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_scripts_fractions_and_roots() {
        let f = parse_tex(r"x^2 + \frac{a}{b} - \sqrt[3]{y_1}");
        assert!(f.problems.is_empty(), "{:?}", f.problems);
        assert_eq!(f.atoms.len(), 5);
        assert!(matches!(f.atoms[0], Atom::Scripts { .. }));
        assert!(matches!(f.atoms[2], Atom::Frac(..)));
        assert!(matches!(f.atoms[4], Atom::Sqrt { index: Some(_), .. }));
    }

    #[test]
    fn unknown_commands_stay_as_source() {
        let f = parse_tex(r"\foo + 1");
        assert_eq!(f.atoms[0], Atom::Source("\\foo".into()));
        assert_eq!(f.problems, vec!["'\\foo' is not supported".to_string()]);
    }

    #[test]
    fn fences_and_text() {
        let f = parse_tex(r"\left( \frac12 \right] \text{ if } x");
        assert!(f.problems.is_empty(), "{:?}", f.problems);
        assert!(
            matches!(&f.atoms[0], Atom::Fenced { open, close, .. } if open == "(" && close == "]")
        );
        assert_eq!(f.atoms[1], Atom::Text(" if ".into()));
        assert!(!parse_tex(r"\left( x").problems.is_empty());
        assert!(!parse_tex(r"x \right)").problems.is_empty());
        assert!(!parse_tex(r"x}").problems.is_empty());
    }

    #[test]
    fn deep_nesting_stops_at_the_limit() {
        for tex in [
            "\\sqrt".repeat(800) + " x",
            "\\left(".repeat(800) + "x",
            "x^{".repeat(800) + "y",
            "\\frac".repeat(800) + "ab",
            "\\hat".repeat(800) + "x",
        ] {
            let f = parse_tex(&tex);
            assert!(!f.problems.is_empty(), "{tex:.20}");
            assert!(!crate::math::spoken(&f.atoms).is_empty());
            let mut mono = |t: &str, _: bool, _: bool| t.chars().count() as f64;
            let laid = crate::math::layout_math(&f.atoms, true, &mut mono);
            assert!(laid.w.is_finite());
        }
    }

    #[test]
    fn never_panics_on_any_prefix() {
        let tex = r"\sum_{i=1}^{n} \left\{ \frac{\sqrt[n]{x_i'}}{\mathbf{v}} \right\} \le \text{max}\, \alpha^{2^{k}} \\ \bad";
        let chars: Vec<char> = tex.chars().collect();
        for i in 0..=chars.len() {
            let s: String = chars[..i].iter().collect();
            let _ = parse_tex(&s);
        }
        let deep = "{".repeat(100) + "x" + &"}".repeat(100);
        assert!(!parse_tex(&deep).problems.is_empty());
        let long = "x+".repeat(MAX_TEX);
        assert!(!parse_tex(&long).problems.is_empty());
    }
}
