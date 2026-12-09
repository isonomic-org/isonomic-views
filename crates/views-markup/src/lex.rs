// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Byte classes, brace matching, whitespace and entities.

/// 1-based line and column (in characters) of a byte offset.
///
/// A line ends at `\n`, at `\r\n` (one break) or at a `\r` alone. An offset past the end is
/// the end; one inside a character is that character; one between the `\r` and the `\n` of a
/// break is the `\r`.
pub fn line_col(src: &str, offset: usize) -> (usize, usize) {
    let mut off = offset.min(src.len());
    while !src.is_char_boundary(off) {
        off -= 1;
    }
    let b = src.as_bytes();
    if off > 0 && b.get(off) == Some(&b'\n') && b[off - 1] == b'\r' {
        off -= 1;
    }
    let (mut line, mut col) = (1, 1);
    let mut after_cr = false;
    for c in src[..off].chars() {
        match c {
            '\n' if after_cr => {}
            '\n' | '\r' => {
                line += 1;
                col = 1;
            }
            _ => col += 1,
        }
        after_cr = c == '\r';
    }
    (line, col)
}

pub(crate) fn is_name_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'.' || c == b'-'
}

pub(crate) fn is_attr_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-' || c == b':'
}

/// How the expression opened by a `{` ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Brace {
    /// Index of the matching `}`.
    Closed(usize),
    /// Index of a closing bracket that does not match the innermost open one, as in `{a)}`
    /// or `{f(a]}`: no continuation can make the expression well formed.
    Wrong(usize),
    /// The input ends first.
    Open,
}

/// Find the `}` matching the `{` at `open`, skipping nested brackets and string literals.
/// `open` must be the index of a `{`.
pub(crate) fn match_brace(b: &[u8], open: usize) -> Brace {
    // The closing bracket each open one expects, innermost last.
    let mut want: Vec<u8> = Vec::new();
    let mut i = open;
    while i < b.len() {
        match b[i] {
            b'{' => want.push(b'}'),
            b'(' => want.push(b')'),
            b'[' => want.push(b']'),
            c @ (b'}' | b')' | b']') => {
                if want.pop() != Some(c) {
                    return Brace::Wrong(i);
                }
                if want.is_empty() {
                    return Brace::Closed(i);
                }
            }
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                if i >= b.len() {
                    return Brace::Open;
                }
            }
            _ => {}
        }
        i += 1;
    }
    Brace::Open
}

/// Where an expression closed by the wrong bracket at `w` ends: after a `}` that follows
/// it, spaces allowed, since that `}` was meant to close it; otherwise right after `w`.
/// `None` while the input ends before that is known.
pub(crate) fn wrong_end(b: &[u8], w: usize) -> Option<usize> {
    let j = w
        + 1
        + b[w + 1..]
            .iter()
            .take_while(|c| c.is_ascii_whitespace())
            .count();
    match b.get(j) {
        None => None,
        Some(b'}') => Some(j + 1),
        Some(_) => Some(w + 1),
    }
}

/// Line ends read as LF, as HTML reads its input: CR LF and a lone CR both become LF.
pub(crate) fn line_ends(s: String) -> String {
    if !s.contains('\r') {
        return s;
    }
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// Whitespace that collapses in text: space, tab, line feed, carriage return and form feed,
/// as in HTML. Every other space, such as a no-break space (written as `&nbsp;` or as the
/// character itself) or an ideographic space, is kept as it is.
pub(crate) fn is_space(ch: char) -> bool {
    ch.is_ascii_whitespace()
}

pub(crate) fn collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for ch in s.chars() {
        if is_space(ch) {
            space = true;
        } else {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(ch);
        }
    }
    // Keep one boundary space, as HTML does, so "Total: {x}" keeps its gap and so does text
    // that continues on the next line after an expression or an inline tag.
    if s.starts_with(is_space) {
        out.insert(0, ' ');
    }
    if s.ends_with(is_space) {
        out.push(' ');
    }
    out
}

pub(crate) fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lbrace;", "{")
        .replace("&rbrace;", "}")
        .replace("&nbsp;", "\u{a0}")
        .replace("&amp;", "&")
}
