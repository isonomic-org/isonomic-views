// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text content as styled runs: a sentence with bold, italic, code and links inside it.

use views_ir::{Kind, NodeId};

use super::{Frame, Runtime};

/// Tags that style part of a sentence. They hold text, expressions and each other.
pub const INLINE_TAGS: &[&str] = &["Strong", "Em", "Underline", "Strike", "Mono", "Link"];

/// How a run of text is drawn. More styles may be added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RunStyle {
    pub strong: bool,
    pub em: bool,
    pub underline: bool,
    pub strike: bool,
    pub mono: bool,
    /// The innermost `Link` node the run is inside.
    pub link: Option<NodeId>,
}

impl RunStyle {
    fn inside(mut self, tag: &str, id: NodeId) -> Self {
        match tag {
            "Strong" => self.strong = true,
            "Em" => self.em = true,
            "Underline" => self.underline = true,
            "Strike" => self.strike = true,
            "Mono" => self.mono = true,
            "Link" => self.link = Some(id),
            _ => {}
        }
        self
    }
}

/// A stretch of text in one style.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Run {
    pub text: String,
    pub style: RunStyle,
}

/// Inline tags nested deeper than this are ignored.
const MAX_INLINE_DEPTH: usize = 16;

impl Runtime {
    /// The text of a node as styled runs: its text and `{expression}` children, and those of
    /// the inline tags inside it. Neighbouring runs never share a style, the whole is trimmed,
    /// and its length is bounded by the text limit.
    pub fn runs(&self, id: NodeId, frame: &Frame) -> Vec<Run> {
        let mut out = Vec::new();
        self.collect_runs(id, frame, RunStyle::default(), 0, &mut out);
        while let Some(first) = out.first_mut() {
            let kept = first
                .text
                .trim_start_matches(|c: char| c.is_ascii_whitespace())
                .len();
            let cut = first.text.len() - kept;
            first.text.drain(..cut);
            if kept > 0 {
                break;
            }
            out.remove(0);
        }
        let mut room = self.limits.max_text;
        out.retain_mut(|r| {
            if r.text.len() > room {
                let mut cut = room;
                while !r.text.is_char_boundary(cut) {
                    cut -= 1;
                }
                r.text.truncate(cut);
            }
            room -= r.text.len();
            !r.text.is_empty()
        });
        while let Some(last) = out.last_mut() {
            let kept = last
                .text
                .trim_end_matches(|c: char| c.is_ascii_whitespace())
                .len();
            last.text.truncate(kept);
            if kept > 0 {
                break;
            }
            out.pop();
        }
        out
    }

    fn collect_runs(
        &self,
        id: NodeId,
        frame: &Frame,
        style: RunStyle,
        depth: usize,
        out: &mut Vec<Run>,
    ) {
        let Some(n) = self.doc.nodes.get(&id) else {
            return;
        };
        let mut previous: Option<(usize, Kind)> = None;
        for c in &n.children {
            let Some(cn) = self.doc.nodes.get(c) else {
                continue;
            };
            // Whitespace alone between two children leaves no text node, only a gap in the
            // source between them. It still separates words, as it does in HTML. Whitespace
            // beside text belongs to that text (comments inside text are skipped), and a
            // comment right after a node belongs to its span, so a gap is whitespace only.
            if let Some((end, kind)) = previous
                && cn.span.start > end
                && kind != Kind::Text
                && cn.kind != Kind::Text
                && !out.last().is_some_and(|r| r.text.ends_with(' '))
            {
                push(out, " ", style);
            }
            previous = Some((cn.span.end, cn.kind));
            match cn.kind {
                Kind::Text => {
                    // Two boundary spaces that meet (around a comment, say) read as one.
                    let t = match cn.text.strip_prefix(' ') {
                        Some(rest) if out.last().is_some_and(|r| r.text.ends_with(' ')) => rest,
                        _ => cn.text.as_str(),
                    };
                    push(out, t, style);
                }
                Kind::Expr => push(out, &self.eval(*c, "value", frame).to_text(), style),
                Kind::Element
                    if depth < MAX_INLINE_DEPTH && INLINE_TAGS.contains(&cn.tag.as_str()) =>
                {
                    self.collect_runs(*c, frame, style.inside(&cn.tag, *c), depth + 1, out);
                }
                // Deliberate fallback for a variant a later release may add.
                _ => {}
            }
        }
    }
}

fn push(out: &mut Vec<Run>, text: &str, style: RunStyle) {
    if text.is_empty() {
        return;
    }
    match out.last_mut() {
        Some(last) if last.style == style => last.text.push_str(text),
        _ => out.push(Run {
            text: text.to_string(),
            style,
        }),
    }
}
