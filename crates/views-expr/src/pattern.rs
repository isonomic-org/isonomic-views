// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small pattern language for `match`, run in time bounded by the text times the pattern.
//!
//! Literal characters, `.`, classes `[a-z]` and `[^0-9]`, the escapes `\d \w \s` (and their
//! capitals for "not"), `\` before any other character for that character, anchors `^` and
//! `$`, groups `( )`, choice `|`, and the repeats `* + ?` and `{n}`, `{n,}`, `{n,m}`, each
//! made lazy by a following `?`. The pattern is compiled to a list of steps and run with
//! every possible position at once, so no pattern can take exponential time.

/// The longest pattern, in characters.
pub(crate) const MAX_PATTERN: usize = 256;
/// The most steps a compiled pattern may have; counted repeats copy their part.
const MAX_PROGRAM: usize = 2048;
/// The largest count in `{n,m}`.
const MAX_COUNT: u32 = 100;

/// One character test.
#[derive(Clone, Debug)]
enum Atom {
    Any,
    Lit(char),
    Class {
        not: bool,
        ranges: Vec<(char, char)>,
    },
}

impl Atom {
    fn test(&self, c: char) -> bool {
        match self {
            Atom::Any => c != '\n',
            Atom::Lit(l) => *l == c,
            Atom::Class { not, ranges } => {
                ranges.iter().any(|(a, b)| (*a..=*b).contains(&c)) != *not
            }
        }
    }
}

#[derive(Clone, Debug)]
enum Node {
    Atom(Atom),
    Start,
    End,
    Cat(Vec<Node>),
    Alt(Vec<Node>),
    Rep {
        node: Box<Node>,
        min: u32,
        max: Option<u32>,
        lazy: bool,
    },
}

#[derive(Clone, Debug)]
enum Step {
    Char(Atom),
    /// Try both; the first is preferred.
    Split(usize, usize),
    Jump(usize),
    Start,
    End,
    Match,
}

/// A compiled pattern.
pub(crate) struct Pattern {
    steps: Vec<Step>,
}

impl Pattern {
    /// Compile `src`, or say what is wrong with it.
    pub(crate) fn new(src: &str) -> Result<Self, String> {
        let chars: Vec<char> = src.chars().collect();
        if chars.len() > MAX_PATTERN {
            return Err(format!("pattern longer than {MAX_PATTERN} characters"));
        }
        let mut p = Parser { s: &chars, at: 0 };
        let node = p.alt()?;
        if p.at < chars.len() {
            return Err("unmatched ')' in pattern".into());
        }
        let mut steps = Vec::new();
        emit(&node, &mut steps)?;
        steps.push(Step::Match);
        Ok(Self { steps })
    }

    /// The first match in `text` as a range of character positions: leftmost, and among
    /// matches starting there the one the pattern prefers (greedy repeats take the most).
    /// `work` is told how many steps each character cost.
    pub(crate) fn find(
        &self,
        text: &[char],
        mut work: impl FnMut(usize) -> Result<(), crate::EvalError>,
    ) -> Result<Option<(usize, usize)>, crate::EvalError> {
        let n = self.steps.len();
        let mut seen = vec![usize::MAX; n];
        let mut now: Vec<(usize, usize)> = Vec::new();
        let mut next: Vec<(usize, usize)> = Vec::new();
        let mut found = None;
        for at in 0..=text.len() {
            if found.is_none() {
                self.add(&mut now, &mut seen, 0, at, at, text.len());
            }
            if now.is_empty() {
                break;
            }
            work(now.len())?;
            let after = at + 1;
            for &(pc, start) in &now {
                match &self.steps[pc] {
                    Step::Match => {
                        found = Some((start, at));
                        break;
                    }
                    Step::Char(a) if text.get(at).is_some_and(|&c| a.test(c)) => {
                        self.add(&mut next, &mut seen, pc + 1, start, after, text.len());
                    }
                    _ => {}
                }
            }
            std::mem::swap(&mut now, &mut next);
            next.clear();
        }
        Ok(found)
    }

    /// Add the thread at `pc` and every step it reaches without reading, in order of
    /// preference. `seen` marks the steps already added at position `at`.
    fn add(
        &self,
        list: &mut Vec<(usize, usize)>,
        seen: &mut [usize],
        pc: usize,
        start: usize,
        at: usize,
        len: usize,
    ) {
        let mut stack = vec![pc];
        while let Some(pc) = stack.pop() {
            if seen[pc] == at {
                continue;
            }
            seen[pc] = at;
            match self.steps[pc] {
                Step::Jump(to) => stack.push(to),
                Step::Split(a, b) => {
                    stack.push(b);
                    stack.push(a);
                }
                Step::Start if at == 0 => stack.push(pc + 1),
                Step::End if at == len => stack.push(pc + 1),
                Step::Start | Step::End => {}
                Step::Char(_) | Step::Match => list.push((pc, start)),
            }
        }
    }
}

fn emit(node: &Node, out: &mut Vec<Step>) -> Result<(), String> {
    if out.len() > MAX_PROGRAM {
        return Err("pattern too large".into());
    }
    match node {
        Node::Atom(a) => out.push(Step::Char(a.clone())),
        Node::Start => out.push(Step::Start),
        Node::End => out.push(Step::End),
        Node::Cat(parts) => {
            for p in parts {
                emit(p, out)?;
            }
        }
        Node::Alt(options) => {
            let mut jumps = Vec::new();
            for (i, o) in options.iter().enumerate() {
                let split = out.len();
                if i + 1 < options.len() {
                    out.push(Step::Split(split + 1, 0));
                }
                emit(o, out)?;
                if i + 1 < options.len() {
                    jumps.push(out.len());
                    out.push(Step::Jump(0));
                    let here = out.len();
                    out[split] = Step::Split(split + 1, here);
                }
            }
            let end = out.len();
            for j in jumps {
                out[j] = Step::Jump(end);
            }
        }
        Node::Rep {
            node,
            min,
            max,
            lazy,
        } => {
            for _ in 0..*min {
                emit(node, out)?;
            }
            let choose = |out: &mut Vec<Step>, at: usize, body: usize, past: usize| {
                out[at] = if *lazy {
                    Step::Split(past, body)
                } else {
                    Step::Split(body, past)
                };
            };
            match max {
                None => {
                    let split = out.len();
                    out.push(Step::Match);
                    emit(node, out)?;
                    out.push(Step::Jump(split));
                    let past = out.len();
                    choose(out, split, split + 1, past);
                }
                Some(max) => {
                    let mut splits = Vec::new();
                    for _ in *min..*max {
                        splits.push(out.len());
                        out.push(Step::Match);
                        emit(node, out)?;
                        if out.len() > MAX_PROGRAM {
                            return Err("pattern too large".into());
                        }
                    }
                    let past = out.len();
                    for s in splits {
                        choose(out, s, s + 1, past);
                    }
                }
            }
        }
    }
    if out.len() > MAX_PROGRAM {
        return Err("pattern too large".into());
    }
    Ok(())
}

struct Parser<'a> {
    s: &'a [char],
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.at).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        let yes = self.peek() == Some(c);
        if yes {
            self.at += 1;
        }
        yes
    }

    fn alt(&mut self) -> Result<Node, String> {
        let mut options = vec![self.cat()?];
        while self.eat('|') {
            options.push(self.cat()?);
        }
        Ok(if options.len() == 1 {
            options.remove(0)
        } else {
            Node::Alt(options)
        })
    }

    fn cat(&mut self) -> Result<Node, String> {
        let mut parts = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let atom = self.atom()?;
            parts.push(self.repeat(atom)?);
        }
        Ok(Node::Cat(parts))
    }

    fn atom(&mut self) -> Result<Node, String> {
        let c = self.peek().ok_or("pattern ends early")?;
        self.at += 1;
        Ok(match c {
            '.' => Node::Atom(Atom::Any),
            '^' => Node::Start,
            '$' => Node::End,
            '(' => {
                let inner = self.alt()?;
                if !self.eat(')') {
                    return Err("unclosed '(' in pattern".into());
                }
                inner
            }
            '[' => Node::Atom(self.class()?),
            '\\' => Node::Atom(self.escape()?),
            '*' | '+' | '?' => return Err(format!("nothing to repeat before '{c}'")),
            c => Node::Atom(Atom::Lit(c)),
        })
    }

    fn escape(&mut self) -> Result<Atom, String> {
        let c = self.peek().ok_or("pattern ends after '\\'")?;
        self.at += 1;
        let (not, ranges) = match c {
            'd' | 'D' => (c == 'D', DIGIT.to_vec()),
            'w' | 'W' => (c == 'W', WORD.to_vec()),
            's' | 'S' => (c == 'S', SPACE.to_vec()),
            'n' => return Ok(Atom::Lit('\n')),
            't' => return Ok(Atom::Lit('\t')),
            c => return Ok(Atom::Lit(c)),
        };
        Ok(Atom::Class { not, ranges })
    }

    fn class(&mut self) -> Result<Atom, String> {
        let not = self.eat('^');
        let mut ranges = Vec::new();
        let mut first = true;
        loop {
            let c = self.peek().ok_or("unclosed '[' in pattern")?;
            self.at += 1;
            if c == ']' && !first {
                break;
            }
            first = false;
            let lo = if c == '\\' {
                match self.escape()? {
                    Atom::Lit(l) => l,
                    Atom::Class {
                        not: false,
                        ranges: r,
                    } => {
                        ranges.extend(r);
                        continue;
                    }
                    _ => return Err("a negated escape cannot stand in a class".into()),
                }
            } else {
                c
            };
            if self.peek() == Some('-') && self.s.get(self.at + 1).is_some_and(|&n| n != ']') {
                self.at += 1;
                let mut hi = self.peek().ok_or("unclosed '[' in pattern")?;
                self.at += 1;
                if hi == '\\' {
                    hi = match self.escape()? {
                        Atom::Lit(l) => l,
                        _ => return Err("a class range must end in a character".into()),
                    };
                }
                if hi < lo {
                    return Err(format!("range {lo}-{hi} is backwards"));
                }
                ranges.push((lo, hi));
            } else {
                ranges.push((lo, lo));
            }
        }
        Ok(Atom::Class { not, ranges })
    }

    fn repeat(&mut self, node: Node) -> Result<Node, String> {
        let (min, max) = match self.peek() {
            Some('*') => (0, None),
            Some('+') => (1, None),
            Some('?') => (0, Some(1)),
            Some('{') => {
                let save = self.at;
                self.at += 1;
                match self.counts()? {
                    Some(c) => {
                        self.at -= 1;
                        c
                    }
                    None => {
                        self.at = save;
                        return Ok(node);
                    }
                }
            }
            _ => return Ok(node),
        };
        self.at += 1;
        if matches!(node, Node::Start | Node::End) {
            return Err("an anchor cannot repeat".into());
        }
        let lazy = self.eat('?');
        if matches!(self.peek(), Some('*' | '+' | '?')) {
            return Err("a repeat cannot repeat".into());
        }
        Ok(Node::Rep {
            node: Box::new(node),
            min,
            max,
            lazy,
        })
    }

    /// `n}`, `n,}` or `n,m}` after a `{`, leaving the position on the `}`; `None` when the
    /// brace is not a count, so it stands for itself.
    fn counts(&mut self) -> Result<Option<(u32, Option<u32>)>, String> {
        let Some(min) = self.number() else {
            return Ok(None);
        };
        let max = if self.eat(',') {
            if self.peek() == Some('}') {
                None
            } else {
                match self.number() {
                    Some(m) => Some(m),
                    None => return Ok(None),
                }
            }
        } else {
            Some(min)
        };
        if self.peek() != Some('}') {
            return Ok(None);
        }
        self.at += 1;
        if min > MAX_COUNT || max.is_some_and(|m| m > MAX_COUNT) {
            return Err(format!("a count above {MAX_COUNT} in pattern"));
        }
        if max.is_some_and(|m| m < min) {
            return Err(format!("count {{{min},{}}} is backwards", max.unwrap_or(0)));
        }
        Ok(Some((min, max)))
    }

    /// Digits as a number; a number too large for the type counts as the largest.
    fn number(&mut self) -> Option<u32> {
        let start = self.at;
        let mut n: u32 = 0;
        while let Some(d) = self.peek().and_then(|c| c.to_digit(10)) {
            n = n.saturating_mul(10).saturating_add(d);
            self.at += 1;
        }
        (self.at > start).then_some(n)
    }
}

const DIGIT: &[(char, char)] = &[('0', '9')];
const WORD: &[(char, char)] = &[('0', '9'), ('A', 'Z'), ('_', '_'), ('a', 'z')];
const SPACE: &[(char, char)] = &[(' ', ' '), ('\t', '\r')];
