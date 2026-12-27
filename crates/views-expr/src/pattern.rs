// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `match(text, pattern)`: a small pattern language read without backtracking, so no
//! pattern takes longer than the text times the pattern to check.
//!
//! A pattern is a run of pieces, each one character class with an optional `?`, `*` or `+`:
//! a plain character, `.` (any character), `\d` (a digit), `\w` (a letter, a digit or `_`),
//! `\s` (white space), `\` before any other character for that character, or a set in
//! brackets (`[a-z0-9_]`, `[^,]`). `^` at the start and `$` at the end tie the pattern to the
//! start and the end of the text; without them it matches anywhere. Groups, alternatives and
//! counted repeats are refused, and so is a pattern longer than [`MAX_PATTERN`] characters.

/// The longest pattern `match` reads, in characters.
pub const MAX_PATTERN: usize = 200;

#[derive(Clone, Debug)]
enum Class {
    Any,
    Char(char),
    Digit,
    Word,
    Space,
    Set { not: bool, items: Vec<(char, char)> },
}

impl Class {
    fn holds(&self, c: char) -> bool {
        match self {
            Class::Any => true,
            Class::Char(x) => *x == c,
            Class::Digit => c.is_ascii_digit(),
            Class::Word => c.is_alphanumeric() || c == '_',
            Class::Space => c.is_whitespace(),
            Class::Set { not, items } => items.iter().any(|(a, b)| (*a..=*b).contains(&c)) != *not,
        }
    }
}

/// One piece: a class that must occur once, may occur once, or may occur any number of times.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Times {
    One,
    Maybe,
    Many,
}

/// A read pattern.
#[derive(Debug)]
pub(crate) struct Pattern {
    pieces: Vec<(Class, Times)>,
    start: bool,
    end: bool,
}

impl Pattern {
    /// Read `src`, or say why it is not a pattern.
    pub(crate) fn read(src: &str) -> Result<Pattern, String> {
        let mut chars: Vec<char> = src.chars().collect();
        if chars.len() > MAX_PATTERN {
            return Err(format!("a pattern is at most {MAX_PATTERN} characters"));
        }
        let start = chars.first() == Some(&'^');
        if start {
            chars.remove(0);
        }
        let escaped_end = chars.len() >= 2 && chars[chars.len() - 2] == '\\';
        let end = chars.last() == Some(&'$') && !escaped_end;
        if end {
            chars.pop();
        }
        let mut pieces = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            i += 1;
            let class = match c {
                '.' => Class::Any,
                '\\' => {
                    let e = *chars.get(i).ok_or("a pattern cannot end in \\")?;
                    i += 1;
                    escape(e)
                }
                '[' => {
                    let (set, next) = set(&chars, i)?;
                    i = next;
                    set
                }
                '(' | ')' | '|' | '{' | '}' => {
                    return Err(format!(
                        "'{c}' is not part of the pattern language; write \\{c} for the character"
                    ));
                }
                '?' | '*' | '+' => return Err(format!("'{c}' must follow something to repeat")),
                '^' | '$' => {
                    return Err(format!("'{c}' only stands at the start (^) or the end ($)"));
                }
                other => Class::Char(other),
            };
            let times = match chars.get(i) {
                Some('?') => Times::Maybe,
                Some('*') => Times::Many,
                Some('+') => {
                    // `a+` is `a` then `a*`.
                    pieces.push((class.clone(), Times::One));
                    Times::Many
                }
                _ => Times::One,
            };
            if times != Times::One || chars.get(i) == Some(&'+') {
                i += 1;
            }
            if matches!(chars.get(i), Some('?' | '*' | '+')) {
                return Err("a piece repeats once: write a*, not a**".into());
            }
            pieces.push((class, times));
        }
        Ok(Pattern { pieces, start, end })
    }

    /// Whether the pattern occurs in `text`. Runs through `text` once, keeping the set of
    /// pieces it could be at.
    pub(crate) fn found(&self, text: &str) -> bool {
        let m = self.pieces.len();
        let mut now = vec![false; m + 1];
        self.enter(&mut now, 0);
        if now[m] && !self.end {
            return true;
        }
        let mut next = vec![false; m + 1];
        for c in text.chars() {
            next.iter_mut().for_each(|x| *x = false);
            for (k, (class, times)) in self.pieces.iter().enumerate() {
                if now[k] && class.holds(c) {
                    let to = if *times == Times::Many { k } else { k + 1 };
                    self.enter(&mut next, to);
                }
            }
            if !self.start {
                self.enter(&mut next, 0);
            }
            std::mem::swap(&mut now, &mut next);
            if now[m] && !self.end {
                return true;
            }
        }
        now[m]
    }

    /// Mark piece `k` and every piece reached from it by skipping ones that may be absent.
    fn enter(&self, set: &mut [bool], mut k: usize) {
        loop {
            set[k] = true;
            match self.pieces.get(k) {
                Some((_, Times::Maybe | Times::Many)) => k += 1,
                _ => return,
            }
        }
    }

    /// How much work checking `text` is, for the step budget.
    pub(crate) fn cost(&self, text: &str) -> u64 {
        (text.len() as u64).saturating_mul(self.pieces.len() as u64 + 1)
    }
}

fn escape(e: char) -> Class {
    match e {
        'd' => Class::Digit,
        'w' => Class::Word,
        's' => Class::Space,
        'n' => Class::Char('\n'),
        't' => Class::Char('\t'),
        other => Class::Char(other),
    }
}

/// A bracketed set starting after its `[` at `i`, and where reading goes on.
fn set(chars: &[char], mut i: usize) -> Result<(Class, usize), String> {
    let not = chars.get(i) == Some(&'^');
    if not {
        i += 1;
    }
    let mut items = Vec::new();
    let mut first = true;
    loop {
        let c = *chars.get(i).ok_or("a [ set has no closing ]")?;
        i += 1;
        if c == ']' && !first {
            return Ok((Class::Set { not, items }, i));
        }
        first = false;
        let lo = if c == '\\' {
            let e = *chars.get(i).ok_or("a [ set has no closing ]")?;
            i += 1;
            match escape(e) {
                Class::Char(x) => x,
                // A class inside a set: add its ASCII ranges.
                Class::Digit => {
                    items.push(('0', '9'));
                    continue;
                }
                Class::Word => {
                    items.extend([('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')]);
                    continue;
                }
                _ => {
                    items.extend([(' ', ' '), ('\t', '\r')]);
                    continue;
                }
            }
        } else {
            c
        };
        if chars.get(i) == Some(&'-') && chars.get(i + 1).is_some_and(|n| *n != ']') {
            let hi = chars[i + 1];
            if hi < lo {
                return Err(format!("the range {lo}-{hi} runs backwards"));
            }
            items.push((lo, hi));
            i += 2;
        } else {
            items.push((lo, lo));
        }
    }
}

/// `text` with the first letter of every word in upper case and the rest in lower case. A
/// word starts at the start of the text and after any character that is not a letter, a
/// digit or an apostrophe, so "o'neil-smith" is "O'neil-Smith". The case mappings are
/// Unicode's own, with no locale rules.
pub(crate) fn title(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at_start = true;
    for c in text.chars() {
        if c.is_alphanumeric() {
            if at_start {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            at_start = false;
        } else {
            out.push(c);
            at_start = !matches!(c, '\'' | '\u{2019}') && !is_mark(c);
        }
    }
    out
}

/// A combining mark, which belongs to the letter before it.
fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}
