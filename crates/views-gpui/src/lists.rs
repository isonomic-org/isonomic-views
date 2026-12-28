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
    AnyElement, Context, Div, ElementId, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, Role, Stateful, StatefulInteractiveElement, Styled, TestSupportExt,
    Window,
    component::{Icon, Sizable, h_flex, tag::Tag, v_flex},
    div,
};
use views_expr::Value;
use views_ir::{Kind, NodeId};
use views_runtime::Frame;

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

    /// The marks of list `id` with `count` items.
    pub(crate) fn list_marks(
        &mut self,
        id: NodeId,
        frame: &Frame,
        count: usize,
        window: &mut Window,
    ) -> Marks {
        let ordered = self.flag(id, "ordered", frame);
        let start = self.rt.eval(id, "start", frame).as_num().map(|n| n as i64);
        let reversed = self.flag(id, "reversed", frame);
        let depth = self.list_depth(id);
        let numbers = numbers(start, reversed, count);
        let mut m = Marks {
            ordered,
            depth,
            numbers,
            gutter: None,
        };
        if ordered {
            let widest = (0..count)
                .map(|i| m.text(i))
                .max_by_key(|t| t.chars().count())
                .unwrap_or_default();
            m.gutter = Some(style::text_width(&widest, window));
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

    /// One row of a list: marker, body and what trails it, named for assistive technology
    /// with its position and the list's size.
    pub(crate) fn list_row(
        &self,
        eid: ElementId,
        marks: &Marks,
        at: (usize, usize),
        parts: (AnyElement, AnyElement, Vec<AnyElement>),
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let theme = style::tokens(cx);
        let (mark, body, trail) = parts;
        let row = h_flex()
            .id(eid)
            .gap_3()
            .items_start()
            .role(Role::ListItem)
            .aria_position_in_set(at.0 + 1)
            .aria_size_of_set(at.1)
            .child(mark)
            .child(body)
            .children(trail);
        if marks.depth == 0 {
            row.py_2().border_b_1().border_color(theme.border)
        } else {
            row.py_1()
        }
    }

    /// A list written as `Item` children.
    pub(crate) fn item_list(
        &mut self,
        id: NodeId,
        items: &[NodeId],
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let max = self.rt.limits().max_list;
        let count = items.len().min(max);
        let marks = self.list_marks(id, frame, count, window);
        let mut list = v_flex()
            .id(self.eid(id, frame))
            .test_support()
            .w_full()
            .role(Role::List);
        let mut said = Vec::new();
        for (i, &item) in items.iter().take(max).enumerate() {
            let icon = self.s(item, "icon", frame);
            let mark = self.list_mark(&marks, i, icon.as_deref(), window, cx);
            let (text, body) = self.item_body(item, frame, window, cx);
            said.push(text);
            let mut trail = Vec::new();
            if let Some(t) = self.s(item, "trailing", frame).filter(|t| !t.is_empty()) {
                trail.push(
                    div()
                        .flex_none()
                        .text_sm()
                        .text_color(style::tokens(cx).muted_foreground)
                        .child(t)
                        .into_any_element(),
                );
            }
            if let Some(b) = self.s(item, "badge", frame).filter(|b| !b.is_empty()) {
                trail.push(Tag::secondary().small().child(b).into_any_element());
            }
            let eid = self.eid_as("row", item, frame);
            let row = self.list_row(eid, &marks, (i, count), (mark, body, trail), cx);
            list = list.child(self.pressable_item(item, frame, row, cx));
        }
        self.note(id, frame, &said.join("\n"));
        if items.len() > max {
            list = list.child(
                div()
                    .pt_2()
                    .child(self.cut_note(id, frame, items.len(), cx)),
            );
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

    /// A row that runs the item's `onClick` when pressed, by pointer or by Enter or Space
    /// once it has the keyboard focus.
    fn pressable_item(
        &mut self,
        item: NodeId,
        frame: &Frame,
        row: Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.rt.has(item, "onClick") {
            return row.test_support().into_any_element();
        }
        let t = style::tokens(cx);
        let focus = self.stop_focus(self.key(item, frame), cx).tab_stop(true);
        let (fk, f) = (frame.clone(), frame.clone());
        row.cursor_pointer()
            .track_focus(&focus)
            .hover(|s| s.bg(t.muted))
            .focus(|s| s.border_color(t.ring))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
                let m = ev.keystroke.modifiers;
                if !(m.control || m.alt || m.platform || m.shift)
                    && matches!(ev.keystroke.key.as_str(), "enter" | "space")
                {
                    cx.stop_propagation();
                    this.fire(item, "onClick", &fk, Value::Null, cx);
                }
            }))
            .on_click(
                cx.listener(move |this, _, _, cx| this.fire(item, "onClick", &f, Value::Null, cx)),
            )
            .test_support()
            .into_any_element()
    }

    /// The `Item` children of list `id`, when it is written with them.
    pub(crate) fn list_items(&self, id: NodeId) -> Vec<NodeId> {
        let doc = self.rt.doc();
        doc.node(id)
            .map(|n| {
                (n.children.iter())
                    .copied()
                    .filter(|k| doc.node(*k).is_some_and(|k| k.is("Item")))
                    .collect()
            })
            .unwrap_or_default()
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
}
