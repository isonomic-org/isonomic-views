// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `List`: a list of `items` (texts or records), or of written `Item` children that hold
//! any content, nested lists included. Each level of nesting has its own marker: bullets go
//! •, ◦, ▪; numbers go 1., a., i. A list nested past [`MAX_DEPTH`] levels keeps the deepest
//! level's marker. `start` sets the first number and `reversed` counts down. Numbers sit
//! right-aligned in a gutter as wide as the widest, in digits of one width, so every item
//! starts at one place. The list is a list for assistive technology, and each row an item
//! with its position and the size of the list; a nested list is inside its item.

use ui::{
    AnyElement, Context, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    Role, Stateful, StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{Icon, Sizable, h_flex, tag::Tag, v_flex},
    div,
};
use views_expr::Value;
use views_ir::{Kind, NodeId};
use views_runtime::{Chain, Frame};

use crate::{ViewPane, style};

/// The levels of nesting that each get their own marker.
pub(crate) const MAX_DEPTH: usize = 3;

/// `n` in letters: 1 is a, 26 is z, 27 is aa.
fn letters(mut n: i64) -> String {
    if n < 1 {
        return n.to_string();
    }
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
    }
    out.iter().rev().collect()
}

/// `n` in lower-case Roman numerals; outside 1 to 3999, in digits.
fn roman(n: i64) -> String {
    if !(1..4000).contains(&n) {
        return n.to_string();
    }
    const R: [(i64, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let (mut n, mut out) = (n, String::new());
    for (v, s) in R {
        while n >= v {
            out.push_str(s);
            n -= v;
        }
    }
    out
}

/// The marker of item number `n` of a list at nesting `depth` (0 at the top).
pub(crate) fn marker(ordered: bool, depth: usize, n: i64) -> String {
    let level = depth.min(MAX_DEPTH - 1);
    if !ordered {
        return ["•", "◦", "▪"][level].to_string();
    }
    match level {
        0 => format!("{n}."),
        1 => format!("{}.", letters(n)),
        _ => format!("{}.", roman(n)),
    }
}

/// The numbers of `count` items from `start`, counting down when `reversed`.
pub(crate) fn numbers(start: Option<i64>, reversed: bool, count: usize) -> Vec<i64> {
    let c = count as i64;
    match (start, reversed) {
        (Some(s), false) => (0..c).map(|i| s.saturating_add(i)).collect(),
        (Some(s), true) => (0..c).map(|i| s.saturating_sub(i)).collect(),
        (None, false) => (1..=c).collect(),
        (None, true) => (1..=c).rev().collect(),
    }
}

/// How a list is numbered and marked.
pub(crate) struct Marks {
    ordered: bool,
    depth: usize,
    numbers: Vec<i64>,
    gutter: Option<Pixels>,
}

impl Marks {
    fn text(&self, i: usize) -> String {
        let n = self.numbers.get(i).copied().unwrap_or(i as i64 + 1);
        marker(self.ordered, self.depth, n)
    }
}

impl ViewPane {
    /// How many lists `id` is nested in.
    fn list_depth(&self, id: NodeId) -> usize {
        let doc = self.rt.doc();
        let mut depth = 0;
        let mut up = doc.node(id).and_then(|n| n.parent);
        while let Some(p) = up.and_then(|p| doc.node(p)) {
            if p.is("List") {
                depth += 1;
            }
            up = p.parent;
        }
        depth
    }

    /// The marks of list `id` that shows `count` of its `total` items: a list cut at the
    /// list limit numbers its rows as the whole list does, counting down from the whole when
    /// reversed.
    pub(crate) fn list_marks(
        &mut self,
        id: NodeId,
        frame: &Frame,
        (count, total): (usize, usize),
        window: &mut Window,
    ) -> Marks {
        let ordered = self.flag(id, "ordered", frame);
        let start = self.rt.eval(id, "start", frame).as_num().map(|n| n as i64);
        let reversed = self.flag(id, "reversed", frame);
        let depth = self.list_depth(id);
        let mut numbers = numbers(start, reversed, total.max(count));
        numbers.truncate(count);
        let mut m = Marks {
            ordered,
            depth,
            numbers,
            gutter: None,
        };
        if ordered {
            // Letters and numerals are not all one width: the gutter fits the widest drawn.
            let widest = (0..count)
                .map(|i| style::text_width(&m.text(i), window))
                .max()
                .unwrap_or_default();
            m.gutter = Some(widest);
        }
        m
    }

    /// The marker column of row `i`: its number or bullet, and an icon when it has one. An
    /// icon takes the bullet's place; a numbered row keeps its number and shows the icon
    /// after it.
    pub(crate) fn list_mark(
        &self,
        marks: &Marks,
        i: usize,
        icon: Option<&str>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let mut mark = h_flex()
            .min_h(window.line_height())
            .gap_1p5()
            .items_center()
            .text_color(theme.muted_foreground);
        if let Some(w) = marks.gutter {
            mark = mark.child(
                div()
                    .min_w(w)
                    .text_right()
                    .font_features(style::tabular())
                    .child(marks.text(i)),
            );
        }
        match icon.and_then(style::icon) {
            Some(icon) => {
                mark = mark.child(Icon::new(icon).size_4().text_color(theme.muted_foreground));
            }
            None if !marks.ordered => mark = mark.child(marks.text(i)),
            None => {}
        }
        mark.into_any_element()
    }

    /// What a row of a list holds: marker, body and what trails it.
    pub(crate) fn list_content(parts: (AnyElement, AnyElement, Vec<AnyElement>)) -> Div {
        let (mark, body, trail) = parts;
        h_flex()
            .flex_1()
            .min_w_0()
            .gap_3()
            .items_start()
            .child(mark)
            .child(body)
            .children(trail)
    }

    /// One row of a list holding `content`, named for assistive technology with its position
    /// and the list's size.
    pub(crate) fn list_row(
        &self,
        eid: ElementId,
        marks: &Marks,
        at: (usize, usize),
        content: AnyElement,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let theme = style::tokens(cx);
        let row = h_flex()
            .id(eid)
            .items_start()
            .role(Role::ListItem)
            .aria_position_in_set(at.0 + 1)
            .aria_size_of_set(at.1)
            .child(content);
        if marks.depth == 0 {
            row.py_2().border_b_1().border_color(theme.border)
        } else {
            row.py_1()
        }
    }

    /// A list written as `Item` children, each drawn in its own frame.
    pub(crate) fn item_list(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (items, total) = self.list_items(id, frame);
        if items.is_empty() {
            let empty = (self.s(id, "empty", frame)).unwrap_or_else(|| "Nothing here yet.".into());
            self.note(id, frame, &empty);
            return self.auto_empty(id, frame, empty, "list", cx);
        }
        let max = self.rt.limits().max_list;
        let count = items.len().min(max);
        let total = total.max(items.len());
        let marks = self.list_marks(id, frame, (count, total), window);
        let mut list = v_flex()
            .id(self.eid(id, frame))
            .test_support()
            .w_full()
            .role(Role::List);
        let mut said = Vec::new();
        for (i, (item, f)) in items.iter().take(max).enumerate() {
            let (item, f) = (*item, f);
            let icon = self.s(item, "icon", f);
            let mark = self.list_mark(&marks, i, icon.as_deref(), window, cx);
            let (text, body) = self.item_body(item, f, window, cx);
            let mut trail = Vec::new();
            if let Some(t) = self.s(item, "trailing", f).filter(|t| !t.is_empty()) {
                trail.push(
                    div()
                        .flex_none()
                        .text_sm()
                        .text_color(style::tokens(cx).muted_foreground)
                        .child(t)
                        .into_any_element(),
                );
            }
            if let Some(b) = self.s(item, "badge", f).filter(|b| !b.is_empty()) {
                trail.push(Tag::secondary().small().child(b).into_any_element());
            }
            let content = Self::list_content((mark, body, trail));
            let content = self.pressable_item(item, f, &text, content, cx);
            said.push(text);
            let eid = self.eid_as("row", item, f);
            let row = self.list_row(eid, &marks, (i, total), content, cx);
            list = list.child(row.test_support());
        }
        self.note(id, frame, &said.join("\n"));
        if total > max {
            list = list.child(div().pt_2().child(self.cut_note(id, frame, total, cx)));
        }
        list.into_any_element()
    }

    /// An item's content: its text and inline tags as one paragraph, then its blocks (a
    /// nested list, a picture, a card) in order. Also the paragraph as plain text.
    fn item_body(
        &mut self,
        item: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (String, AnyElement) {
        let kids = (self.rt.doc().node(item))
            .map(|n| n.children.clone())
            .unwrap_or_default();
        let (inline, blocks): (Vec<NodeId>, Vec<NodeId>) = kids.into_iter().partition(|k| {
            (self.rt.doc().node(*k)).is_some_and(|k| {
                k.kind != Kind::Element
                    || views_runtime::INLINE_TAGS.contains(&k.tag.as_str())
                    || views_runtime::INLINE_ATOMS.contains(&k.tag.as_str())
            })
        });
        let mut body = v_flex().flex_1().min_w_0().gap_1();
        let mut text = String::new();
        if !inline.is_empty() {
            let (t, el) = self.inline(item, frame, cx);
            self.note(item, frame, &t);
            if !t.is_empty() {
                body = body.child(el);
            }
            text = t;
        }
        body = body.children(self.children_of_list(&blocks, frame, window, cx));
        (text, body.into_any_element())
    }

    /// The content of a row that runs the item's `onClick` when pressed, by pointer or by
    /// Enter or Space once it has the keyboard focus: a button inside the list item, named by
    /// the item's text, with a ring when it has the focus. A press runs this item's actions
    /// only, not those of an item it is nested in.
    fn pressable_item(
        &mut self,
        item: NodeId,
        frame: &Frame,
        text: &str,
        content: Div,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.rt.has(item, "onClick") {
            return content.into_any_element();
        }
        let t = style::tokens(cx);
        let focus = self.stop_focus(self.key(item, frame), cx).tab_stop(true);
        let f = frame.clone();
        content
            .id(self.eid_as("press", item, frame))
            .role(Role::Button)
            .aria_label(text.to_string())
            .rounded(t.radius)
            .border_2()
            .border_color(t.clear)
            .cursor_pointer()
            .test_support()
            .track_focus(&focus)
            .hover(|s| s.bg(t.muted))
            .focus(|s| s.border_color(t.ring))
            // Enter and Space on the focused button arrive as a click, once.
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.fire(item, "onClick", &f, Value::Null, cx);
            }))
            .into_any_element()
    }

    /// The `Item`s of list `id` in `frame`, each with the frame it is drawn in: those written
    /// in it and those its `If`, `Else` and `For` make. Also how many the list holds in all,
    /// which is more when a `For` is cut at the list limit (one item to each of its rows).
    pub(crate) fn list_items(
        &mut self,
        id: NodeId,
        frame: &Frame,
    ) -> (Vec<(NodeId, Frame)>, usize) {
        let kids = (self.rt.doc().node(id))
            .map(|n| n.children.clone())
            .unwrap_or_default();
        let mut out = Vec::new();
        let mut total = 0;
        self.items_into(&kids, frame, &mut out, &mut total);
        (out, total)
    }

    fn items_into(
        &mut self,
        ids: &[NodeId],
        frame: &Frame,
        out: &mut Vec<(NodeId, Frame)>,
        total: &mut usize,
    ) {
        let mut chain = Chain::default();
        for &k in ids {
            let Some(n) = self.rt.doc().node(k) else {
                continue;
            };
            let (kids, tag) = (n.children.clone(), n.tag.clone());
            if let Some(shown) = self.rt.branch(k, frame, &mut chain) {
                if shown {
                    self.items_into(&kids, frame, out, total);
                }
                continue;
            }
            match (n.kind, tag.as_str()) {
                (Kind::Element, "For") => {
                    let (frames, cut) = self.rt.for_items(k, frame);
                    for f in &frames {
                        self.items_into(&kids, f, out, total);
                    }
                    *total += cut.map_or(0, |all| all.saturating_sub(frames.len()));
                }
                (Kind::Element, "Item") => {
                    out.push((k, frame.clone()));
                    *total += 1;
                }
                _ => {}
            }
        }
    }

    /// Whether list `id` is written with `Item`s, directly or inside `If`, `Else` and `For`.
    pub(crate) fn writes_items(&self, id: NodeId) -> bool {
        let doc = self.rt.doc();
        doc.node(id)
            .is_some_and(|n| views_catalog::writes_items(doc, n))
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_level_has_its_own_marker() {
        assert_eq!(marker(false, 0, 1), "•");
        assert_eq!(marker(false, 1, 1), "◦");
        assert_eq!(marker(false, 2, 1), "▪");
        assert_eq!(marker(false, 7, 1), "▪");
        assert_eq!(marker(true, 0, 12), "12.");
        assert_eq!(marker(true, 1, 3), "c.");
        assert_eq!(marker(true, 2, 4), "iv.");
        assert_eq!(marker(true, 5, 9), "ix.");
    }

    #[test]
    fn letters_and_numerals_count_on() {
        assert_eq!(letters(26), "z");
        assert_eq!(letters(27), "aa");
        assert_eq!(letters(0), "0");
        assert_eq!(roman(1994), "mcmxciv");
        assert_eq!(roman(0), "0");
    }

    #[test]
    fn numbers_start_where_asked_and_count_down_when_reversed() {
        assert_eq!(numbers(None, false, 3), [1, 2, 3]);
        assert_eq!(numbers(None, true, 3), [3, 2, 1]);
        assert_eq!(numbers(Some(98), false, 3), [98, 99, 100]);
        assert_eq!(numbers(Some(10), true, 3), [10, 9, 8]);
        assert!(numbers(Some(5), false, 0).is_empty());
    }

    #[test]
    fn a_cut_reversed_list_counts_down_from_its_whole_length() {
        // 1,200 items shown 1,000 at a time: the first row is 1200, the last shown 201.
        let mut shown = numbers(None, true, 1200);
        shown.truncate(1000);
        assert_eq!(shown.first(), Some(&1200));
        assert_eq!(shown.last(), Some(&201));
    }
}
