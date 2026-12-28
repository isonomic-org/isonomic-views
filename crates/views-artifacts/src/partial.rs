// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading a tool's JSON input while it streams. The scanner takes the text in pieces of any
//! size and reports each decoded character of the strings the view tools care about, as soon
//! as it is certain: an escape is held back until it is whole, a lone surrogate becomes
//! U+FFFD. It never fails; text that is not JSON is skipped. The finished input is decoded
//! strictly by [`crate::CreateInput`] and [`crate::UpdateInput`], not here.

/// Frames kept for real; deeper nesting is only counted. The slots sit at depths 1 and 3.
const MAX_DEPTH: usize = 8;
/// Most bytes of a key kept; a longer key matches no slot (the longest slot key has 7).
const MAX_KEY: usize = 16;

/// A string of a tool's input the scanner reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Title,
    Source,
    Id,
    Find(usize),
    Replace(usize),
}

/// What the scanner saw: a character of a slot, or the slot's closing quote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    Char(Slot, char),
    End(Slot),
}

#[derive(Clone, Debug)]
enum Frame {
    /// `key` is the last key read; `has_value` once its value began.
    Object {
        key: Option<String>,
        has_value: bool,
    },
    Array {
        index: usize,
    },
}

/// Where the characters of the string being read go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sink {
    Key,
    Slot(Slot),
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lex {
    Between,
    Str,
    Escape,
    /// Inside `\uXXXX`: the value so far and how many digits were read.
    Unicode(u32, u8),
}

/// The last key read by `f`, when it is an object.
fn key_at(f: &Frame) -> Option<&str> {
    match f {
        Frame::Object { key: Some(k), .. } => Some(k.as_str()),
        _ => None,
    }
}

/// A resumable scanner over one tool input. Its memory is bounded whatever the input: at most
/// [`MAX_DEPTH`] frames and keys of at most [`MAX_KEY`] bytes.
#[derive(Clone, Debug)]
pub(crate) struct Scanner {
    stack: Vec<Frame>,
    /// Open objects and arrays deeper than [`MAX_DEPTH`].
    extra: usize,
    lex: Lex,
    sink: Sink,
    key: String,
    /// A high surrogate waiting for its low half.
    high: Option<u32>,
    /// The outer object closed: the rest is ignored.
    closed: bool,
}

impl Default for Scanner {
    fn default() -> Scanner {
        Scanner {
            stack: Vec::new(),
            extra: 0,
            lex: Lex::Between,
            sink: Sink::Skip,
            key: String::new(),
            high: None,
            closed: false,
        }
    }
}

impl Scanner {
    /// Whether the outer object or array closed: the rest of the input is not read.
    pub(crate) fn closed(&self) -> bool {
        self.closed
    }

    /// Read the next piece of input. Answers how many of its bytes were read: all of them,
    /// unless the outer value closed in it.
    pub(crate) fn feed(&mut self, text: &str, out: &mut impl FnMut(Event)) -> usize {
        for (at, c) in text.char_indices() {
            if self.closed {
                return at;
            }
            self.step(c, out);
        }
        text.len()
    }

    fn step(&mut self, c: char, out: &mut impl FnMut(Event)) {
        match self.lex {
            Lex::Between => self.structure(c),
            Lex::Str => match c {
                '"' => self.end_string(out),
                '\\' => self.lex = Lex::Escape,
                c => self.emit(c, out),
            },
            Lex::Escape => {
                self.lex = Lex::Str;
                let plain = match c {
                    'u' => {
                        self.lex = Lex::Unicode(0, 0);
                        return;
                    }
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    'b' => '\u{8}',
                    'f' => '\u{c}',
                    c => c,
                };
                self.emit(plain, out);
            }
            Lex::Unicode(v, n) => {
                let Some(d) = c.to_digit(16) else {
                    // Not an escape after all: drop it and read on.
                    self.lex = Lex::Str;
                    return self.step(c, out);
                };
                let v = v * 16 + d;
                if n < 3 {
                    self.lex = Lex::Unicode(v, n + 1);
                    return;
                }
                self.lex = Lex::Str;
                self.code_unit(v, out);
            }
        }
    }

    fn structure(&mut self, c: char) {
        match c {
            '"' => {
                self.sink = self.string_sink();
                self.key.clear();
                self.lex = Lex::Str;
            }
            '{' | '[' if self.extra > 0 || self.stack.len() >= MAX_DEPTH => {
                if self.extra == 0 {
                    self.mark_value();
                }
                self.extra += 1;
            }
            '}' | ']' if self.extra > 0 => self.extra -= 1,
            '{' | '[' => {
                self.mark_value();
                self.stack.push(if c == '{' {
                    Frame::Object {
                        key: None,
                        has_value: false,
                    }
                } else {
                    Frame::Array { index: 0 }
                });
            }
            // A stray closer before the outer value opened is skipped.
            '}' | ']' => self.closed = self.stack.pop().is_some() && self.stack.is_empty(),
            ',' if self.extra > 0 => {}
            ',' => match self.stack.last_mut() {
                Some(Frame::Object { key, has_value }) => (*key, *has_value) = (None, false),
                Some(Frame::Array { index }) => *index += 1,
                None => {}
            },
            _ => {}
        }
    }

    /// The value of the innermost object's key began.
    fn mark_value(&mut self) {
        if let Some(Frame::Object { key, has_value }) = self.stack.last_mut()
            && key.is_some()
        {
            *has_value = true;
        }
    }

    /// Where a string that starts now goes.
    fn string_sink(&mut self) -> Sink {
        if self.extra > 0 {
            return Sink::Skip;
        }
        let Some(Frame::Object { key, has_value }) = self.stack.last() else {
            return Sink::Skip;
        };
        match (key, has_value) {
            (None, _) => return Sink::Key,
            (Some(_), true) => return Sink::Skip,
            (Some(_), false) => {}
        }
        self.mark_value();
        let here = key_at(&self.stack[self.stack.len() - 1]);
        match (self.stack.as_slice(), here) {
            ([_], Some("title")) => Sink::Slot(Slot::Title),
            ([_], Some("source")) => Sink::Slot(Slot::Source),
            ([_], Some("id")) => Sink::Slot(Slot::Id),
            ([outer, Frame::Array { index }, _], Some(k)) if key_at(outer) == Some("edits") => {
                match k {
                    "find" => Sink::Slot(Slot::Find(*index)),
                    "replace" => Sink::Slot(Slot::Replace(*index)),
                    _ => Sink::Skip,
                }
            }
            _ => Sink::Skip,
        }
    }

    fn end_string(&mut self, out: &mut impl FnMut(Event)) {
        self.lone_high(out);
        self.lex = Lex::Between;
        match self.sink {
            Sink::Key => {
                if let Some(Frame::Object { key, .. }) = self.stack.last_mut() {
                    *key = Some(std::mem::take(&mut self.key));
                }
            }
            Sink::Slot(s) => out(Event::End(s)),
            Sink::Skip => {}
        }
        self.sink = Sink::Skip;
    }

    /// One UTF-16 code unit from a `\u` escape.
    fn code_unit(&mut self, v: u32, out: &mut impl FnMut(Event)) {
        match v {
            0xD800..=0xDBFF => {
                self.lone_high(out);
                self.high = Some(v);
            }
            0xDC00..=0xDFFF => match self.high.take() {
                Some(h) => {
                    let c = 0x10000 + ((h - 0xD800) << 10) + (v - 0xDC00);
                    self.put(char::from_u32(c).unwrap_or('\u{FFFD}'), out);
                }
                None => self.put('\u{FFFD}', out),
            },
            v => self.emit(char::from_u32(v).unwrap_or('\u{FFFD}'), out),
        }
    }

    /// A decoded character other than half of a pair.
    fn emit(&mut self, c: char, out: &mut impl FnMut(Event)) {
        self.lone_high(out);
        self.put(c, out);
    }

    fn lone_high(&mut self, out: &mut impl FnMut(Event)) {
        if self.high.take().is_some() {
            self.put('\u{FFFD}', out);
        }
    }

    fn put(&mut self, c: char, out: &mut impl FnMut(Event)) {
        match self.sink {
            Sink::Key if self.key.len() + c.len_utf8() <= MAX_KEY => self.key.push(c),
            // Overlong: what is kept is longer than any slot key, so it matches none.
            Sink::Key => {}
            Sink::Slot(s) => out(Event::Char(s, c)),
            Sink::Skip => {}
        }
    }
}

#[cfg(test)]
#[path = "partial_tests.rs"]
mod tests;
