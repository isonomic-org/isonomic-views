// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Finding views in a message that mixes prose and views, while it streams.
//!
//! A view starts at a line that opens a fence marked `view` (```` ```view ````), at a fence
//! with any other mark (or none) whose first line that is not blank starts with `<View`, or
//! at a line that starts with `<View` outside any fence. A fenced view ends at the fence's
//! closing line; a bare one right after `</View>`. The fence lines are neither prose nor
//! view, so a fence a model put around a view is stripped. Inside any other fenced code
//! block nothing starts a view. A view still open when the message ends is closed by it.
//!
//! [`Envelope`] takes the message in chunks of any size and gives each piece as soon as it
//! is certain: a line that could still turn out to open or close a view is held back until
//! its end arrives.

/// A piece of a message. More kinds may be added, so a `match` needs a `_` arm.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Piece {
    /// Text outside every view.
    Prose(String),
    /// A view starts.
    Open,
    /// Source of the open view.
    View(String),
    /// The open view ends; `closed` is false when the message ended first.
    Close { closed: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Fence {
    mark: char,
    len: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum State {
    /// Prose, inside a code block that is not a view when `code` is set.
    #[default]
    Prose,
    Code(Fence),
    /// A fence opened with no `view` mark: held until its first line that is not blank.
    Maybe(Fence, String),
    Fenced(Fence),
    Bare,
}

/// Splits a streaming message into prose and views. See the module documentation.
#[derive(Clone, Debug, Default)]
pub struct Envelope {
    state: State,
    buf: String,
    /// The start of `buf` is inside a line already decided (not a line start).
    mid_line: bool,
    /// How far the opening tag of a bare view has been read.
    head: Head,
}

/// The reading of a bare view's opening tag, to find where it ends and whether it closes
/// itself (`<View />`). Quotes and `{…}` formulas may hold a `>`.
#[derive(Clone, Debug, Default)]
struct Head {
    /// Bytes of `buf` already read.
    pos: usize,
    quote: Option<char>,
    depth: usize,
    slash: bool,
    done: bool,
}

impl Head {
    /// Read `buf` from `pos`: the byte index of the `>` that ends the tag, and whether a `/`
    /// came right before it.
    fn read(&mut self, buf: &str) -> Option<(usize, bool)> {
        for (i, c) in buf[self.pos..].char_indices() {
            let i = self.pos + i;
            match (self.quote, c) {
                (Some(q), c) if c == q => self.quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'') => self.quote = Some(c),
                (None, '{') => self.depth += 1,
                (None, '}') => self.depth = self.depth.saturating_sub(1),
                (None, '>') if self.depth == 0 => {
                    self.done = true;
                    return Some((i, self.slash));
                }
                _ => {}
            }
            self.slash = self.quote.is_none() && self.depth == 0 && c == '/';
        }
        self.pos = buf.len();
        None
    }
}

const OPEN_TAG: &str = "<View";
const CLOSE_TAG: &str = "</View>";

/// The fence `line` opens, and its mark (info string).
fn fence_open(line: &str) -> Option<(Fence, &str)> {
    let t = indent_ok(line)?;
    let mark = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let len = t.chars().take_while(|c| *c == mark).count();
    let info = t[len..].trim();
    (len >= 3 && !(mark == '`' && info.contains('`'))).then_some((Fence { mark, len }, info))
}

/// `line` without up to three spaces of indentation; none when it is indented more.
fn indent_ok(line: &str) -> Option<&str> {
    let t = line.trim_start_matches(' ');
    (line.len() - t.len() <= 3).then_some(t)
}

fn closes(f: &Fence, line: &str) -> bool {
    indent_ok(line).is_some_and(|t| {
        let n = t.chars().take_while(|c| *c == f.mark).count();
        n >= f.len && t[n..].trim().is_empty()
    })
}

/// Whether `head`, the start of a line not yet whole, could still be a fence line.
fn may_be_fence(head: &str) -> bool {
    indent_ok(head).is_some_and(|t| {
        t.is_empty()
            || t.starts_with("```")
            || t.starts_with("~~~")
            || "```".starts_with(t)
            || "~~~".starts_with(t)
    })
}

/// Whether `head` starts a bare view: `<View` then a space, `>` or `/`.
fn opens_view(head: &str) -> bool {
    let t = head.trim_start();
    t.strip_prefix(OPEN_TAG)
        .and_then(|r| r.chars().next())
        .is_some_and(|c| c.is_whitespace() || c == '>' || c == '/')
}

/// Whether `head` could still become the start of a bare view.
fn may_open_view(head: &str) -> bool {
    let t = head.trim_start();
    t.len() <= OPEN_TAG.len() && OPEN_TAG.starts_with(t)
}

impl Envelope {
    pub fn new() -> Envelope {
        Envelope::default()
    }

    /// Whether a view is open.
    pub fn in_view(&self) -> bool {
        matches!(self.state, State::Fenced(_) | State::Bare)
    }

    /// Take `chunk` and give the pieces now certain.
    pub fn push(&mut self, chunk: &str) -> Vec<Piece> {
        self.buf.push_str(chunk);
        let mut out = Vec::new();
        while self.step(&mut out, false) {}
        merge(out)
    }

    /// The message has ended: give everything held back, closing an open view.
    pub fn finish(&mut self) -> Vec<Piece> {
        let mut out = Vec::new();
        while self.step(&mut out, true) {}
        if let State::Maybe(_, held) = &mut self.state {
            out.push(Piece::Prose(std::mem::take(held)));
        }
        let rest = std::mem::take(&mut self.buf);
        match self.state {
            State::Fenced(_) | State::Bare => {
                out.push(Piece::View(rest));
                out.push(Piece::Close { closed: false });
            }
            _ => out.push(Piece::Prose(rest)),
        }
        self.state = State::Prose;
        self.mid_line = false;
        self.head = Head::default();
        merge(out)
    }

    /// Take the next certain piece of `buf`; false when nothing more is certain. At the end
    /// of the message (`end`) a line not yet whole is whole.
    fn step(&mut self, out: &mut Vec<Piece>, end: bool) -> bool {
        if self.buf.is_empty() {
            return false;
        }
        if self.state == State::Bare {
            return self.bare(out, end);
        }
        let nl = self.buf.find('\n');
        let whole = nl.is_some() || end;
        let line_end = nl.map_or(self.buf.len(), |i| i + 1);
        if self.mid_line {
            let piece = self.take(line_end);
            self.mid_line = nl.is_none();
            out.push(match self.state {
                State::Fenced(_) => Piece::View(piece),
                _ => Piece::Prose(piece),
            });
            return true;
        }
        let head = self.buf[..line_end].to_string();
        let line = head.trim_end_matches(['\n', '\r']);
        match std::mem::take(&mut self.state) {
            State::Prose => {
                if whole && let Some((f, info)) = fence_open(line) {
                    self.take(line_end);
                    if info == "view" {
                        out.push(Piece::Open);
                        self.state = State::Fenced(f);
                    } else {
                        self.state = State::Maybe(f, head);
                    }
                } else if opens_view(line) {
                    let lead = self.buf.len() - self.buf.trim_start().len();
                    out.push(Piece::Prose(self.take(lead)));
                    out.push(Piece::Open);
                    self.state = State::Bare;
                } else if !whole && (may_be_fence(line) || may_open_view(line)) {
                    return false;
                } else {
                    self.mid_line = true;
                }
            }
            State::Code(f) => {
                if whole && closes(&f, line) {
                    out.push(Piece::Prose(self.take(line_end)));
                    return true;
                }
                self.state = State::Code(f.clone());
                if !whole && may_be_fence(line) {
                    return false;
                }
                self.mid_line = true;
            }
            State::Maybe(f, mut held) => {
                if !whole {
                    self.state = State::Maybe(f, held);
                    return false;
                }
                if line.trim().is_empty() {
                    held.push_str(&self.take(line_end));
                    self.state = State::Maybe(f, held);
                } else if line.trim_start().starts_with(OPEN_TAG) {
                    out.push(Piece::Open);
                    self.state = State::Fenced(f);
                } else if closes(&f, line) {
                    held.push_str(&self.take(line_end));
                    out.push(Piece::Prose(held));
                } else {
                    out.push(Piece::Prose(held));
                    self.state = State::Code(f);
                }
            }
            State::Fenced(f) => {
                if whole && closes(&f, line) {
                    self.take(line_end);
                    out.push(Piece::Close { closed: true });
                    return true;
                }
                self.state = State::Fenced(f.clone());
                if !whole && may_be_fence(line) {
                    return false;
                }
                self.mid_line = true;
            }
            State::Bare => unreachable!("handled above"),
        }
        true
    }

    /// In a bare view: give the source up to `</View>` and close, or all but what could
    /// still be the start of `</View>`.
    fn bare(&mut self, out: &mut Vec<Piece>, end: bool) -> bool {
        if !self.head.done
            && let Some((i, true)) = self.head.read(&self.buf)
        {
            out.push(Piece::View(self.take(i + 1)));
            out.push(Piece::Close { closed: true });
            self.state = State::Prose;
            self.mid_line = true;
            self.head = Head::default();
            return true;
        }
        if let Some(i) = self.buf.find(CLOSE_TAG) {
            self.head = Head::default();
            out.push(Piece::View(self.take(i + CLOSE_TAG.len())));
            out.push(Piece::Close { closed: true });
            self.state = State::Prose;
            self.mid_line = true;
            return true;
        }
        let keep = if end {
            0
        } else {
            (1..CLOSE_TAG.len())
                .rev()
                .find(|k| self.buf.ends_with(&CLOSE_TAG[..*k]))
                .unwrap_or(0)
        };
        let cut = self.buf.len() - keep;
        if cut == 0 || end {
            return false;
        }
        out.push(Piece::View(self.take(cut)));
        self.head.pos = self.head.pos.saturating_sub(cut);
        false
    }

    fn take(&mut self, n: usize) -> String {
        let rest = self.buf.split_off(n);
        std::mem::replace(&mut self.buf, rest)
    }
}

/// `pieces` with empty text dropped and neighbours of one kind joined.
fn merge(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::with_capacity(pieces.len());
    for p in pieces {
        match (out.last_mut(), p) {
            (_, Piece::Prose(s) | Piece::View(s)) if s.is_empty() => {}
            (Some(Piece::Prose(a)), Piece::Prose(b)) | (Some(Piece::View(a)), Piece::View(b)) => {
                a.push_str(&b)
            }
            (_, p) => out.push(p),
        }
    }
    out
}

/// The pieces of a whole message, in order.
pub fn split(message: &str) -> Vec<Piece> {
    let mut e = Envelope::new();
    let mut out = e.push(message);
    out.extend(e.finish());
    merge(out)
}

/// The source of each view in a whole message, in order.
pub fn views_in(message: &str) -> Vec<String> {
    let mut views = Vec::new();
    for p in split(message) {
        match p {
            Piece::Open => views.push(String::new()),
            Piece::View(s) => views.last_mut().map_or((), |v| v.push_str(&s)),
            _ => {}
        }
    }
    views
}
