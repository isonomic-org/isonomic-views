// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A sentence with bold, italic, code and links inside it: the runtime's styled runs drawn
//! as one paragraph that wraps as a whole. Links inside it take clicks, show the pointer and
//! have a hover and a pressed look.

use std::ops::Range;

use ui::{
    AnyElement, Context, FocusHandle, FontStyle, FontWeight, HighlightStyle, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, SharedString, StatefulInteractiveElement, StrikethroughStyle,
    Styled, StyledText, TestSupportExt, TextLayout, UnderlineStyle, base::TextSelection, div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, Run, RunStyle};

use crate::{ViewPane, math, pane::StateKey, style};

/// A link inside one rendered paragraph: the paragraph's instance and the `Link` node.
pub(crate) type LinkAt = (StateKey, NodeId);

/// How a link inside a paragraph is drawn: the library's own three steps of a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkLook {
    Rest,
    /// The pointer is over it: lighter text, a solid underline, the pointing hand.
    Hover,
    /// Pressed and the pointer still over it: lighter still.
    Pressed,
}

impl LinkLook {
    pub(crate) fn of(hover: bool, down: bool) -> Self {
        match (hover, down) {
            (true, true) => Self::Pressed,
            (true, false) => Self::Hover,
            _ => Self::Rest,
        }
    }
}

impl ViewPane {
    /// The text content of a node as an element, and the same content as plain text. Text
    /// without inline tags is a plain string, exactly as before they existed.
    pub(crate) fn inline(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> (String, AnyElement) {
        self.inline_as(id, frame, true, cx)
    }

    /// As [`Self::inline`]; without `links` a `Link` inside is drawn as the text around it,
    /// for a label that takes style tags only.
    pub(crate) fn inline_as(
        &mut self,
        id: NodeId,
        frame: &Frame,
        links: bool,
        cx: &mut Context<Self>,
    ) -> (String, AnyElement) {
        let runs = self.rt.runs(id, frame);
        let text: String = runs.iter().map(|r| r.text.as_str()).collect();
        // A `Link` drawn through here is itself the link of all its text.
        let own = self
            .rt
            .doc()
            .node(id)
            .filter(|n| links && n.is("Link"))
            .map(|_| id);
        if own.is_none() && runs.iter().all(|r| plain(r.style, links)) {
            let plain = self.text_el(id, frame, 0, text.clone(), cx);
            return (text, plain);
        }
        let (runs, formulas) = self.formulas_in(frame, runs, cx);
        let (shared, styled, links) = self.styled_runs(id, frame, &runs, own, links, cx);
        let layout = styled.layout().clone();
        let ink = style::tokens(cx).foreground;
        // A formula's room copies as the formula's words.
        self.sel.next_swaps = (formulas.iter())
            .map(|f| (f.at.clone(), f.words.clone().into()))
            .collect();
        let said = (self.eid_as("said", id, frame), text.clone());
        if links.is_empty() {
            let el = self.styled_el(id, frame, 0, shared, styled, vec![], cx);
            return (text, math::with_formulas(el, layout, formulas, ink, said));
        }
        let ranges = links.iter().map(|l| l.0.clone()).collect();
        let key = self.key(id, frame);
        self.sel.next_links = (links.iter())
            .map(|(r, l)| (r.clone(), self.link_focus(&key, *l, cx)))
            .collect();
        let body = self.styled_el(id, frame, 0, shared, styled, ranges, cx);
        let body = self.linked(id, frame, body, layout.clone(), links, cx);
        (text, math::with_formulas(body, layout, formulas, ink, said))
    }

    /// The runs with each formula's spoken words replaced by the room it keeps in the
    /// paragraph, and the formulas placed there.
    fn formulas_in(
        &self,
        frame: &Frame,
        mut runs: Vec<Run>,
        cx: &Context<Self>,
    ) -> (Vec<Run>, Vec<math::InSentence>) {
        let mut formulas = Vec::new();
        let mut at = 0;
        for r in &mut runs {
            if let Some(node) = r.style.math {
                let (laid, room) = self.in_sentence(node, frame, r.style.mono, cx);
                let words = std::mem::replace(&mut r.text, room);
                formulas.push(math::InSentence {
                    at: at..at + r.text.len(),
                    laid,
                    words,
                });
            }
            at += r.text.len();
        }
        (runs, formulas)
    }

    /// The plain text of a control's label, such as a button's or a badge's, which is also
    /// its name; and, when style tags style part of it, the label styled as `inline` styles
    /// it, never selectable and never a link.
    pub(crate) fn label_text(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> (String, Option<StyledText>) {
        let runs = self.rt.runs(id, frame);
        let text: String = runs.iter().map(|r| r.text.as_str()).collect();
        if runs.iter().all(|r| plain(r.style, false)) {
            return (text, None);
        }
        let (_, styled, _) = self.styled_runs(id, frame, &runs, None, false, cx);
        (text, Some(styled))
    }

    /// The runs of a node as styled text, and the ranges of its links when `links` holds.
    fn styled_runs(
        &self,
        id: NodeId,
        frame: &Frame,
        runs: &[Run],
        own: Option<NodeId>,
        links_on: bool,
        cx: &Context<Self>,
    ) -> (SharedString, StyledText, Vec<(Range<usize>, NodeId)>) {
        let text: String = runs.iter().map(|r| r.text.as_str()).collect();
        let theme = style::tokens(cx);
        let key = self.key(id, frame);
        let over = |at: &Option<LinkAt>| at.as_ref().filter(|a| a.0 == key).map(|a| a.1);
        let (hover, down) = (over(&self.link_hover), over(&self.link_down));
        let line = |color| UnderlineStyle {
            thickness: style::hairline(),
            color,
            wavy: false,
        };
        let mut highlights = Vec::new();
        let mut mono = Vec::new();
        let mut links: Vec<(Range<usize>, NodeId)> = Vec::new();
        let mut at = 0;
        for r in runs {
            let range = at..at + r.text.len();
            at = range.end;
            let s = r.style;
            let link = s.link.filter(|_| links_on).or(own);
            let mut h = HighlightStyle::default();
            if s.strong {
                h.font_weight = Some(FontWeight::BOLD);
            }
            if s.em {
                h.font_style = Some(FontStyle::Italic);
            }
            if s.underline {
                h.underline = Some(line(None));
            }
            if s.strike {
                h.strikethrough = Some(StrikethroughStyle {
                    thickness: style::hairline(),
                    color: None,
                });
            }
            if s.mono {
                mono.push((range.clone(), theme.mono_font_family.clone()));
            }
            if let Some(l) = link {
                let (color, rule) = match LinkLook::of(hover == Some(l), down == Some(l)) {
                    LinkLook::Pressed => (theme.link_pressed, theme.link),
                    LinkLook::Hover => (theme.link_hover, theme.link),
                    LinkLook::Rest => (theme.link, theme.link_rule),
                };
                h.color = Some(color);
                h.underline = Some(line(Some(rule)));
                match links.last_mut() {
                    Some((prev, pl)) if *pl == l && prev.end == range.start => {
                        prev.end = range.end;
                    }
                    _ => links.push((range.clone(), l)),
                }
            }
            if h != HighlightStyle::default() || s.mono {
                highlights.push((range, h));
            }
        }
        let shared = SharedString::from(text);
        let styled = StyledText::new(shared.clone())
            .with_highlights(highlights)
            .with_font_family_overrides(mono);
        (shared, styled, links)
    }

    /// Styled text whose link ranges react to the pointer. A press and a release on the same
    /// link follow it, unless the pointer selected text on the way.
    fn linked(
        &mut self,
        id: NodeId,
        frame: &Frame,
        body: AnyElement,
        layout: TextLayout,
        links: Vec<(Range<usize>, NodeId)>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let hits = links.clone();
        let at = move |layout: &TextLayout, p: Point<Pixels>| {
            let ix = layout.index_for_position(p).ok()?;
            hits.iter().find(|l| l.0.contains(&ix)).map(|l| l.1)
        };
        // The text asks for the hand over a link as it paints; the paragraph asks too while
        // one of its links is under the pointer, so the hand holds over the gaps in a link.
        let over = self.link_hover.as_ref().is_some_and(|h| h.0 == key);
        let (k_move, k_leave, k_down, k_up) = (key.clone(), key.clone(), key.clone(), key.clone());
        let (l_move, l_down, l_up) = (layout.clone(), layout.clone(), layout);
        let (at_move, at_down, at_up) = (at.clone(), at.clone(), at);
        let f = frame.clone();
        let mut el = div().id(self.eid(id, frame)).test_support();
        if over {
            el = el.cursor_pointer();
        }
        // One Tab stop for each link, in the order they are read; Enter follows it.
        for (i, (_, l)) in links.iter().enumerate() {
            let (l, f) = (*l, frame.clone());
            let focus = self.link_focus(&key, l, cx);
            el = el.child(
                self.cite_named(
                    l,
                    frame,
                    div().id(self.eid_as(&format!("lk{i}-"), id, frame)),
                )
                .absolute()
                .size_0()
                .track_focus(&focus)
                .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
                    let m = ev.keystroke.modifiers;
                    if ev.keystroke.key == "enter" && !(m.control || m.alt || m.platform || m.shift)
                    {
                        cx.stop_propagation();
                        this.follow(l, &f, cx);
                        cx.notify();
                    }
                })),
            );
        }
        el.on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
            let now = at_move(&l_move, ev.position).map(|l| (k_move.clone(), l));
            this.set_link_hover(&k_move, now, cx);
        }))
        .on_hover(cx.listener(move |this, inside: &bool, _, cx| {
            if !*inside {
                this.set_link_hover(&k_leave, None, cx);
            }
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                if let Some(l) = at_down(&l_down, ev.position) {
                    this.link_down = Some((k_down.clone(), l));
                    cx.notify();
                }
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |this, ev: &MouseUpEvent, window, cx| {
                let Some(down) = this.link_down.take() else {
                    return;
                };
                cx.notify();
                let same = at_up(&l_up, ev.position).is_some_and(|l| down == (k_up.clone(), l));
                if same && TextSelection::selected_text(window, cx).is_empty() {
                    // A press on a link is not a press on what holds it, such as a row.
                    this.followed_at = Some((f.inst.clone(), ev.position));
                    this.follow(down.1, &f, cx);
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(move |this, _: &MouseUpEvent, _, cx| this.release_link(&key, cx)),
        )
        .child(body)
        .into_any_element()
    }

    /// The keyboard focus of the link `link` inside the paragraph `key`.
    fn link_focus(&mut self, key: &StateKey, link: NodeId, cx: &mut Context<Self>) -> FocusHandle {
        (self.sel.links)
            .entry((key.clone(), link))
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone()
    }

    fn set_link_hover(&mut self, key: &StateKey, now: Option<LinkAt>, cx: &mut Context<Self>) {
        // Only this paragraph's own hover is cleared; another paragraph may hold it by now.
        let mine = self.link_hover.as_ref().is_none_or(|h| h.0 == *key);
        if self.link_hover != now && (now.is_some() || mine) {
            self.link_hover = now;
            cx.notify();
        }
    }

    /// A release outside this paragraph lets go of a link pressed in it. A link pressed in
    /// another paragraph is that paragraph's to follow or let go, so it is kept.
    fn release_link(&mut self, key: &StateKey, cx: &mut Context<Self>) {
        if self.link_down.as_ref().is_some_and(|d| d.0 == *key) {
            self.link_down = None;
            cx.notify();
        }
    }

    /// What a click on a link does: its `onClick` actions, or else the host opens `to`
    /// as the `open(to)` action would, a refusal included.
    pub(crate) fn follow(&mut self, link: NodeId, frame: &Frame, cx: &mut Context<Self>) {
        if self.rt.doc().node(link).is_some_and(|n| n.is("Cite")) {
            self.follow_cite(link, frame, cx);
        } else if self.rt.has(link, "onClick") {
            self.fire(link, "onClick", frame, Value::Null, cx);
        } else if let Some(to) = self.s(link, "to", frame) {
            let effects = self.rt.open_link(link, "to", &to);
            self.took(effects, cx);
        }
    }
}

/// Whether a run is drawn as plain text: no style, and no link unless links are drawn.
fn plain(s: RunStyle, links: bool) -> bool {
    let mut s = s;
    if !links {
        s.link = None;
    }
    s == RunStyle::default()
}
