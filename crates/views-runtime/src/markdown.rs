// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `Markdown` body while it streams in.
//!
//! The text so far often ends in the middle of something: `**bo`, `[the te`, a fence that is
//! not closed yet, half a table row. Drawn as it is, each of those shows its raw syntax for a
//! frame and then jumps. [`settle`] gives the copy of the body that is drawn instead: what the
//! end left open is closed, or held back until it is whole. Only the last block is touched
//! (everything before the last blank line outside a fence is final), and only by closers or
//! by holding back the end, so text above never moves.

/// The body of a `Markdown` node as it is drawn. A `complete` body (its closing tag has come)
/// is returned as written. While it streams, the end of the text so far is settled in a copy:
///
/// - an open fence is closed (a closing fence still being written is held back);
/// - an open `**`, `*`, `__`, `_`, `~~` or code span is closed; one with nothing after it yet
///   is held back;
/// - an open link (`[words` or `[words](tar`) shows its words as plain text, and an open
///   image is held back;
/// - a table row that is not a whole row yet is held back, and so is a table with no
///   separator row yet;
/// - a trailing backslash is held back.
///
/// Settling a settled body changes nothing, and it never adds more than the closers.
pub fn settle(text: &str, complete: bool) -> String {
    if complete {
        return text.to_string();
    }
    let (tail_start, fence) = blocks(text);
    if let Some(fence) = fence {
        let mut out = text.to_string();
        // A closing fence still being written would show as a line of code.
        let last = out.rfind('\n').map_or(0, |i| i + 1);
        if last > 0 && is_fence_part(&out[last..], &fence) {
            out.truncate(last - 1);
        }
        out.push('\n');
        out.push_str(&fence);
        return out;
    }
    let mut out = text[..tail_start].to_string();
    out.push_str(&tail(&text[tail_start..]));
    out
}

/// Where the last block starts, and the fence that is still open at the end, if any.
fn blocks(text: &str) -> (usize, Option<String>) {
    let mut start = 0;
    let mut at = 0;
    let mut fence: Option<String> = None;
    for line in text.split_inclusive('\n') {
        let end = at + line.len();
        let body = indent(line);
        match &fence {
            Some(f) => {
                let ch = f.as_bytes()[0];
                let n = body.bytes().take_while(|b| *b == ch).count();
                if n >= f.len() && body[n..].trim().is_empty() {
                    fence = None;
                    start = end;
                }
            }
            None => {
                if let Some(f) = opener(body) {
                    fence = Some(f);
                } else if line.trim().is_empty() && line.ends_with('\n') {
                    start = end;
                }
            }
        }
        at = end;
    }
    (start, fence)
}

/// A line without up to three spaces of indent.
fn indent(line: &str) -> &str {
    let n = line.bytes().take(4).take_while(|b| *b == b' ').count();
    if n < 4 { &line[n..] } else { line }
}

/// The fence a line opens: three or more backticks (with no backtick after them) or tildes.
fn opener(body: &str) -> Option<String> {
    let ch = *body.as_bytes().first()?;
    if ch != b'`' && ch != b'~' {
        return None;
    }
    let n = body.bytes().take_while(|b| *b == ch).count();
    let info = &body[n..];
    (n >= 3 && !(ch == b'`' && info.contains('`'))).then(|| body[..n].to_string())
}

/// Whether the last line, inside an open fence, is a closing fence not yet whole.
fn is_fence_part(line: &str, fence: &str) -> bool {
    let body = indent(line);
    let ch = fence.as_bytes()[0];
    !body.is_empty() && body.len() < fence.len() && body.bytes().all(|b| b == ch)
}

/// The last block, settled.
fn tail(text: &str) -> String {
    let mut t = table(text).to_string();
    // A trailing backslash escapes what comes next; alone it would show.
    let slashes = t.bytes().rev().take_while(|b| *b == b'\\').count();
    if slashes % 2 == 1 {
        t.pop();
    }
    // A line of one or two backticks may be a fence on its way.
    let last = t.rfind('\n').map_or(0, |i| i + 1);
    let line = indent(&t[last..]);
    if !line.is_empty() && line.len() < 3 && line.bytes().all(|b| b == b'`') {
        t.truncate(last.saturating_sub(1));
    }
    let mut closers = String::new();
    if let Some((at, n)) = spans(&t).1 {
        // Backticks at the end would join the closer into a longer run.
        t.truncate(t.trim_end_matches('`').len().max(at + n));
        if t[at + n..].trim().is_empty() {
            t.truncate(at);
        } else {
            closers.push_str(&"`".repeat(n));
        }
    }
    links(&mut t);
    let open = emphasis(&mut t);
    if closers.is_empty() && !open.is_empty() {
        t.truncate(t.trim_end().len());
    }
    for m in open.iter().rev() {
        closers.push_str(m);
    }
    t.push_str(&closers);
    t
}

/// The block with a table row that is not whole held back, and a table with no separator
/// row yet held back as a whole.
fn table(text: &str) -> &str {
    let mut lines: Vec<(usize, &str)> = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        lines.push((at, line));
        at += line.len();
    }
    let rows = lines
        .iter()
        .rev()
        .take_while(|(_, l)| l.trim_start().starts_with('|'))
        .count();
    if rows == 0 {
        return text;
    }
    let first = lines.len() - rows;
    let cut = |k: usize| {
        let s = &text[..lines[k].0];
        s.strip_suffix('\n').unwrap_or(s)
    };
    let cells = cells(lines[first].1);
    let whole =
        |l: &str| l.ends_with('\n') || l.trim_end().ends_with('|') && self::cells(l) == cells;
    if rows < 2 {
        return cut(first);
    }
    let sep = lines[first + 1].1;
    let is_sep = sep
        .trim()
        .bytes()
        .all(|b| matches!(b, b'|' | b'-' | b':' | b' ' | b'\t'))
        && sep.contains('-')
        && self::cells(sep) == cells;
    if !is_sep || !whole(sep) {
        return cut(first);
    }
    match lines[first + 2..].iter().position(|(_, l)| !whole(l)) {
        Some(k) => cut(first + 2 + k),
        None => text,
    }
}

/// The number of cells in a table row.
fn cells(line: &str) -> usize {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').count()
}

/// The code spans of a block, and the one still open at its end (where its backticks start,
/// and how many there are).
#[allow(clippy::type_complexity)]
fn spans(t: &str) -> (Vec<(usize, usize)>, Option<(usize, usize)>) {
    let b = t.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' {
            i += 2;
            continue;
        }
        if b[i] != b'`' {
            i += 1;
            continue;
        }
        let n = b[i..].iter().take_while(|c| **c == b'`').count();
        let mut j = i + n;
        let close = loop {
            if j >= b.len() {
                break None;
            }
            if b[j] == b'`' {
                let m = b[j..].iter().take_while(|c| **c == b'`').count();
                if m == n {
                    break Some(j + m);
                }
                j += m;
            } else {
                j += 1;
            }
        };
        match close {
            Some(end) => {
                out.push((i, end));
                i = end;
            }
            None => return (out, Some((i, n))),
        }
    }
    (out, None)
}

/// Whether byte `i` is inside a code span or escaped.
fn literal(t: &str, spans: &[(usize, usize)], open: Option<(usize, usize)>, i: usize) -> bool {
    let escaped = t.as_bytes()[..i]
        .iter()
        .rev()
        .take_while(|b| **b == b'\\')
        .count()
        % 2
        == 1;
    escaped || spans.iter().any(|(s, e)| (*s..*e).contains(&i)) || open.is_some_and(|(s, _)| i >= s)
}

/// An open link at the end shows its words; an open image is held back.
fn links(t: &mut String) {
    loop {
        let (sp, open) = spans(t);
        let Some(p) = (0..t.len())
            .rev()
            .find(|i| t.as_bytes()[*i] == b'[' && !literal(t, &sp, open, *i))
        else {
            return;
        };
        let close = t[p + 1..]
            .bytes()
            .enumerate()
            .find(|(k, b)| *b == b']' && !literal(t, &sp, open, p + 1 + k))
            .map(|(k, _)| p + 1 + k);
        let words_end = match close {
            None => t.len(),
            Some(q) => {
                let after = &t[q + 1..];
                let pending = after.is_empty() || after.starts_with('(') && !after.contains(')');
                if !pending {
                    return;
                }
                q
            }
        };
        if p > 0 && t.as_bytes()[p - 1] == b'!' {
            t.truncate(p - 1);
        } else {
            let words = t[p + 1..words_end].to_string();
            t.truncate(p);
            t.push_str(&words);
        }
    }
}

/// The emphasis markers still open at the end, in the order they opened. An opener with
/// nothing after it is held back (taken off the text).
fn emphasis(t: &mut String) -> Vec<&'static str> {
    let (sp, open_span) = spans(t);
    let b = t.as_bytes();
    let mut open: Vec<(usize, &'static str)> = Vec::new();
    let mut toggle = |at: usize, m: &'static str| match open.iter().rposition(|(_, o)| *o == m) {
        Some(k) => {
            open.remove(k);
        }
        None => open.push((at, m)),
    };
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if !matches!(c, b'*' | b'_' | b'~') || literal(t, &sp, open_span, i) {
            i += 1;
            continue;
        }
        let n = b[i..].iter().take_while(|x| **x == c).count();
        let before = i.checked_sub(1).map(|k| b[k]);
        let after = b.get(i + n).copied();
        let line_start = t[..i]
            .rsplit('\n')
            .next()
            .is_some_and(|l| l.trim().is_empty());
        let skip = match c {
            b'~' => n < 2,
            // A list item's marker.
            b'*' => n == 1 && line_start && after.is_none_or(|a| a == b' '),
            // Inside a word, as in snake_case.
            _ => {
                before.is_some_and(|x| x.is_ascii_alphanumeric())
                    && after.is_some_and(|x| x.is_ascii_alphanumeric())
            }
        };
        if !skip {
            match (c, n) {
                (b'~', _) => toggle(i, "~~"),
                (b'*', 1) => toggle(i, "*"),
                (b'_', 1) => toggle(i, "_"),
                (b'*', 2) => toggle(i, "**"),
                (b'_', 2) => toggle(i, "__"),
                (b'*', _) => {
                    toggle(i, "**");
                    toggle(i + 2, "*");
                }
                _ => {
                    toggle(i, "__");
                    toggle(i + 2, "_");
                }
            }
        }
        i += n;
    }
    // An opener with nothing after it yet is held back, from the end.
    while let Some(&(at, m)) = open.last() {
        if !t[at + m.len()..].trim().is_empty() {
            break;
        }
        t.truncate(at);
        open.pop();
    }
    open.into_iter().map(|(_, m)| m).collect()
}
