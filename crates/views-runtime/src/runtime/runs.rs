// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text content as styled runs: a sentence with bold, italic, code and links inside it.

use views_expr::Value;
use views_ir::{Kind, NodeId};

use super::{Frame, Runtime};

/// Tags that style part of a sentence. They hold text, expressions and each other.
pub const INLINE_TAGS: &[&str] = &[
    "Strong",
    "Em",
    "Underline",
    "Strike",
    "Mono",
    "Link",
    "Cite",
];

/// Tags that stand in a sentence as one piece, with no text of their own inside: a formula.
pub const INLINE_ATOMS: &[&str] = &["Math"];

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
    /// The `Math` node the run stands for: its text is the formula's spoken form, and the
    /// renderer typesets the formula in its place.
    pub math: Option<NodeId>,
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
                // A citation: its text, then its number, which is a link to its source. A
                // source the view does not list gets a question mark and no link.
                Kind::Element if depth < self.limits.max_inline_depth && cn.tag == "Cite" => {
                    self.collect_runs(*c, frame, style, depth + 1, out);
                    let (mark, link) = match self.citation(*c, frame) {
                        Some((n, _)) => (format!("[{n}]"), Some(*c)),
                        None => ("[?]".to_string(), None),
                    };
                    push(out, &mark, RunStyle { link, ..style });
                }
                // A formula in the sentence: one run of its spoken form, which the renderer
                // typesets in place.
                Kind::Element if cn.tag == "Math" => {
                    let words = self.math_words(*c, frame);
                    push(
                        out,
                        &words,
                        RunStyle {
                            math: Some(*c),
                            ..style
                        },
                    );
                }
                Kind::Element
                    if depth < self.limits.max_inline_depth
                        && INLINE_TAGS.contains(&cn.tag.as_str()) =>
                {
                    self.collect_runs(*c, frame, style.inside(&cn.tag, *c), depth + 1, out);
                }
                // Deliberate fallback for a variant a later release may add.
                _ => {}
            }
        }
    }
}

impl Runtime {
    /// What a `Math` node reads as: its `label`, or the spoken form of its formula.
    pub fn math_words(&self, id: NodeId, frame: &Frame) -> String {
        let label = self.eval(id, "label", frame).to_text();
        if !label.trim().is_empty() {
            return label;
        }
        let tex = self.eval(id, "tex", frame).to_text();
        crate::math::spoken(&crate::math::parse_tex(&tex).atoms)
    }

    /// The view's `Sources`: the first in reading order.
    pub fn sources_node(&self) -> Option<NodeId> {
        let doc = &self.doc;
        (doc.preorder().into_iter()).find(|id| doc.nodes.get(id).is_some_and(|n| n.is("Sources")))
    }

    /// The items of the view's `Sources`, at most the list limit of them.
    fn source_items(&self) -> Vec<Value> {
        let Some(id) = self.sources_node() else {
            return vec![];
        };
        let items = self.eval(id, "items", &Frame::root());
        let items = items.as_list().unwrap_or(&[]);
        items.iter().take(self.limits.max_list).cloned().collect()
    }

    /// The ids of the listed sources in the order they are first cited.
    fn cited(&self, listed: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for id in self.doc.preorder() {
            if !self.doc.nodes.get(&id).is_some_and(|n| n.is("Cite")) {
                continue;
            }
            let s = self.eval(id, "source", &Frame::root()).to_text();
            if listed.contains(&s) && !out.contains(&s) {
                out.push(s);
            }
        }
        out
    }

    /// The number of a `Cite` mark and the source it points to, or None when the view's
    /// `Sources` does not list it.
    pub fn citation(&self, cite: NodeId, frame: &Frame) -> Option<(usize, Value)> {
        let want = self.eval(cite, "source", frame).to_text();
        if want.is_empty() {
            return None;
        }
        // A source cited only from inside a loop is numbered where `Sources` lists it.
        (self.sources().into_iter()).find(|(_, item)| item.field("id").to_text() == want)
    }

    /// The items of `Sources` as they are listed: cited ones first, by their numbers, then
    /// the others in their own order, each with its number.
    pub fn sources(&self) -> Vec<(usize, Value)> {
        let items = self.source_items();
        let ids: Vec<String> = items.iter().map(|i| i.field("id").to_text()).collect();
        let cited = self.cited(&ids);
        let mut order: Vec<usize> = (cited.iter())
            .filter_map(|c| ids.iter().position(|i| i == c))
            .collect();
        let rest: Vec<usize> = (0..items.len()).filter(|i| !order.contains(i)).collect();
        order.extend(rest);
        (order.into_iter().enumerate())
            .map(|(n, i)| (n + 1, items[i].clone()))
            .collect()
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
