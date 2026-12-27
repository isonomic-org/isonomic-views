// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The reconciler: walks the node map and builds elements. Layout, text and control nodes
//! live here; inputs are in `widgets`, display components in `display`.

use std::hash::{DefaultHasher, Hash, Hasher};

use ui::{
    AnyElement, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{h_flex, separator::Separator, v_flex},
    div,
};
use views_expr::Value;
use views_ir::{Kind, NodeId};
use views_runtime::{Chain, Frame};

use crate::{ViewPane, style};

impl ViewPane {
    /// Elements for a list of sibling nodes. `If`, `Else` and `For` expand in place.
    pub(crate) fn children_of_list(
        &mut self,
        ids: &[NodeId],
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut out = Vec::new();
        self.children_into(ids, frame, window, cx, &mut out);
        out.into_iter().map(|(_, e)| e).collect()
    }

    /// The elements of `ids` as `children_of_list` makes them, each with its node.
    pub(crate) fn children_into(
        &mut self,
        ids: &[NodeId],
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
        out: &mut Vec<(NodeId, AnyElement)>,
    ) {
        let mut chain = Chain::default();
        for &id in ids {
            let Some(n) = self.rt.doc().node(id) else {
                continue;
            };
            if let Some(shown) = self.rt.branch(id, frame, &mut chain) {
                if shown {
                    let kids = n.children.clone();
                    self.children_into(&kids, frame, window, cx, out);
                }
                continue;
            }
            match (n.kind, n.tag.as_str()) {
                (Kind::Element, "For") => self.for_into(id, frame, window, cx, out),
                (Kind::Element, "Dialog" | "Sheet") => self.dialog_met(id, frame),
                // Drawn by the component they are part of, in place of a prop. A watcher
                // draws nothing: the runtime looks at it each frame.
                (Kind::Element, "Title" | "Label" | "DialogFooter" | "Watch") => {}
                // A template draws nothing where it is declared, only where it is used.
                (Kind::Element, "Define") => {}
                // A timer draws nothing; naming it to the runtime keeps it running.
                (Kind::Element, "Timer") => self.rt.timer(id, frame),
                _ => out.push((id, self.element(id, frame, window, cx))),
            }
        }
    }

    /// The first child of `id` that is a `tag` element: the `Title` or `Label` a component
    /// draws in place of a plain text prop.
    pub(crate) fn part(&self, id: NodeId, tag: &str) -> Option<NodeId> {
        let doc = self.rt.doc();
        let n = doc.node(id)?;
        n.children
            .iter()
            .copied()
            .find(|k| doc.node(*k).is_some_and(|k| k.is(tag)))
    }

    /// Whether `id` has a child other than blank text: a `List` or a `Column` whose children
    /// draw each item.
    pub(crate) fn written(&self, id: NodeId) -> bool {
        let doc = self.rt.doc();
        doc.node(id).is_some_and(|n| {
            n.children.iter().any(|k| {
                doc.node(*k)
                    .is_some_and(|k| k.kind != Kind::Text || !k.text.trim().is_empty())
            })
        })
    }

    pub(crate) fn kids(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let kids = self
            .rt
            .doc()
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default();
        self.children_of_list(&kids, frame, window, cx)
    }

    /// A unique element ID for one instance of a node.
    pub(crate) fn eid(&self, id: NodeId, frame: &Frame) -> ElementId {
        self.eid_as("v", id, frame)
    }

    /// A second element ID for the same instance, for a part of it that needs its own.
    pub(crate) fn eid_as(&self, part: &str, id: NodeId, frame: &Frame) -> ElementId {
        let mut h = DefaultHasher::new();
        frame.inst.hash(&mut h);
        ElementId::Name(SharedString::from(format!("{part}{id}-{:x}", h.finish())))
    }

    pub(crate) fn key(&self, id: NodeId, frame: &Frame) -> crate::pane::StateKey {
        (id, frame.inst.clone())
    }

    /// A prop as text; None when missing or null.
    pub(crate) fn s(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<String> {
        match self.rt.eval(id, prop, frame) {
            Value::Null => None,
            v => Some(v.to_text()),
        }
    }

    pub(crate) fn num(&self, id: NodeId, prop: &str, frame: &Frame) -> Option<f64> {
        match self.rt.eval(id, prop, frame) {
            Value::Num(n) => Some(n),
            // Text is a literal: the words the float parser also reads are no number.
            Value::Str(s) => s.trim().parse().ok().filter(|n: &f64| n.is_finite()),
            _ => None,
        }
    }

    /// The `min` and `max` of a numeric control, low first. A bound that is not a finite
    /// number is no bound (`lo` or `hi` stands in), and crossed bounds are swapped, so the
    /// range is always one a value can be clamped to.
    pub(crate) fn range(&self, id: NodeId, frame: &Frame, lo: f64, hi: f64) -> (f64, f64) {
        let (min, max) = self.bounds(id, frame);
        let (a, b) = (min.unwrap_or(lo), max.unwrap_or(hi));
        if a > b { (b, a) } else { (a, b) }
    }

    /// The same while the control is drawn: computed bounds that cross are told to the
    /// writer as a warning; constant ones the validator reports. Event handlers use
    /// [`ViewPane::range`], so only a drawn control keeps its warning.
    pub(crate) fn drawn_range(&self, id: NodeId, frame: &Frame, lo: f64, hi: f64) -> (f64, f64) {
        let (min, max) = self.bounds(id, frame);
        self.rt.checked_bounds(id, frame, min, max);
        self.range(id, frame, lo, hi)
    }

    /// `min` and `max` as written, each a finite number or None.
    fn bounds(&self, id: NodeId, frame: &Frame) -> (Option<f64>, Option<f64>) {
        let bound = |prop| self.num(id, prop, frame).filter(|n| n.is_finite());
        (bound("min"), bound("max"))
    }

    pub(crate) fn flag(&self, id: NodeId, prop: &str, frame: &Frame) -> bool {
        match self.rt.eval(id, prop, frame) {
            Value::Str(s) => &*s == "true",
            v => v.truthy(),
        }
    }

    /// The node's class words that hold at the pane's width, without their prefixes.
    pub(crate) fn class(&self, id: NodeId) -> Option<String> {
        self.rt
            .doc()
            .node(id)
            .and_then(|n| n.prop("class"))
            .map(|c| views_catalog::resolve_class(c, self.width))
    }

    /// Whether `id` lays out in a row: the nearest parent that draws a box is a `Row` or a
    /// `Stack`. `If`, `Else` and `For` draw no box of their own.
    pub(crate) fn in_a_row(&self, id: NodeId) -> bool {
        let doc = self.rt.doc();
        let mut at = doc.node(id).and_then(|n| n.parent);
        while let Some(p) = at.and_then(|p| doc.node(p)) {
            match p.tag.as_str() {
                "If" | "Else" | "For" => at = p.parent,
                t => return matches!(t, "Row" | "Stack"),
            }
        }
        false
    }

    /// The class words applied to `e` (see [`style::apply`]), with a capped box held to its
    /// height in a column (see [`style::hold`]).
    /// Text is aligned to the start of the line: the right in a subtree that reads right to
    /// left. A class that aligns text wins.
    pub(crate) fn classed<E: Styled>(&self, e: E, class: Option<&str>, cx: &ui::App) -> E {
        let e = match (style::rtl(), style::aligned()) {
            (true, _) => e.text_right(),
            (false, true) => e.text_left(),
            _ => e,
        };
        style::hold(style::apply(e, class, cx), self.in_row)
    }

    pub(crate) fn note(&mut self, id: NodeId, frame: &Frame, text: &str) {
        if frame.inst.0.is_empty() || !self.shown.contains_key(&id) {
            self.shown.insert(id, text.to_string());
        }
    }

    /// Run an event prop's actions and redraw.
    pub(crate) fn fire(
        &mut self,
        id: NodeId,
        prop: &str,
        frame: &Frame,
        event: Value,
        cx: &mut Context<Self>,
    ) {
        if self.rt.has(id, prop) {
            let effects = self.rt.dispatch(id, prop, frame, event);
            self.took(effects, cx);
        }
        cx.notify();
    }

    pub(crate) fn element(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.over_budget(id) {
            return div().into_any_element();
        }
        self.seen.insert(self.key(id, frame));
        let Some(n) = self.rt.doc().node(id).cloned() else {
            return div().into_any_element();
        };
        if n.kind != Kind::Element {
            // Bare text inside a container: show it as body text.
            let t = match n.kind {
                Kind::Expr => self.rt.eval(id, "value", frame).to_text(),
                _ => n.text.trim().to_string(),
            };
            return div()
                .child(self.text_el(id, frame, 0, t, cx))
                .into_any_element();
        }
        let class = self.class(id);
        let theme = style::tokens(cx);
        // `dir` holds for the whole subtree; the root starts from the app's direction.
        let dir = if self.rt.doc().root == Some(id) {
            style::begin_dir(window, cx)
        } else {
            style::enter_dir(None)
        };
        let own = n.prop("dir").and_then(style::Direction::parse);
        style::enter_dir(own.map(style::Direction::is_rtl));
        // `select-none` and `select-text` hold for the whole subtree.
        // `truncate` keeps the text of the whole subtree to one line.
        let outer = (self.no_select, self.one_line);
        if let Some(on) = style::selectable(class.as_deref()) {
            self.no_select = !on;
        }
        self.one_line |= style::truncates(class.as_deref());
        // Whether this element lays out in a row holds for it alone.
        let outer = (outer.0, outer.1, self.in_row);
        self.in_row = self.in_a_row(id);
        let el = self.tagged(&n, class, &theme, frame, window, cx);
        (self.no_select, self.one_line, self.in_row) = outer;
        style::restore_dir(dir);
        self.revealed(id, el, cx)
    }

    fn tagged(
        &mut self,
        n: &views_ir::Node,
        class: Option<String>,
        theme: &style::Tokens,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = n.id;
        let el: AnyElement = match n.tag.as_str() {
            "View" => {
                let kids = self.kids(id, frame, window, cx);
                let mut e = self.classed(v_flex().w_full().gap_3().p_4(), class.as_deref(), cx);
                // At a text scale of 1 text keeps the window's size, so a view wraps and cuts
                // its text as it does without a scale.
                if style::scaled() {
                    e = e.text_size(theme.text);
                }
                let e = e.id(self.eid(id, frame)).test_support().children(kids);
                // The title is not drawn: it is the accessible name of the view's root. The
                // root keeps its element ID either way, so a title that comes and goes moves
                // no state below it.
                match self.title().filter(|_| self.rt.doc().root == Some(id)) {
                    Some(t) => e.role(ui::Role::Group).aria_label(t).into_any_element(),
                    None => e.into_any_element(),
                }
            }
            "Row" => {
                let kids = self.kids(id, frame, window, cx);
                let mut e = h_flex().w_full().gap_2().items_center();
                // Right to left, the first child stands at the right.
                if style::rtl() {
                    e = e.flex_row_reverse();
                }
                e = match self.s(id, "align", frame).as_deref() {
                    Some("start") => e.items_start(),
                    Some("end") => e.items_end(),
                    Some("stretch") => e.items_stretch(),
                    _ => e,
                };
                e = justify(e, self.s(id, "justify", frame).as_deref());
                if self.flag(id, "wrap", frame) {
                    e = e.flex_wrap();
                }
                let e = self.classed(e, class.as_deref(), cx).children(kids);
                self.hovered(e, id, frame, cx)
            }
            "Col" => {
                let kids = self.kids(id, frame, window, cx);
                let mut e = v_flex().gap_2();
                // Start and end are the right and the left, right to left.
                let flip = style::rtl();
                e = match self.s(id, "align", frame).as_deref() {
                    Some("start") if flip => e.items_end(),
                    Some("start") => e.items_start(),
                    Some("center") => e.items_center(),
                    Some("end") if flip => e.items_start(),
                    Some("end") => e.items_end(),
                    _ => e,
                };
                e = justify(e, self.s(id, "justify", frame).as_deref());
                let e = self.classed(e, class.as_deref(), cx).children(kids);
                self.hovered(e, id, frame, cx)
            }
            "Form" => self.form_el(id, frame, class.as_deref(), window, cx),
            "Grid" => self.grid_el(id, frame, class.as_deref(), window, cx),
            "Stack" => self.stack_el(id, frame, class.as_deref(), window, cx),
            "Card" => {
                let kids = self.kids(id, frame, window, cx);
                let mut e = v_flex()
                    .gap_3()
                    .p_4()
                    .border_1()
                    .border_color(theme.border)
                    .rounded(theme.radius_lg)
                    .bg(theme.background);
                // A `Title` takes the place of `title`, with its inline tags.
                let title = match self.part(id, "Title") {
                    Some(t) => {
                        let (text, el) = self.inline(t, frame, cx);
                        self.note(t, frame, &text);
                        Some(el)
                    }
                    None => (self.s(id, "title", frame)).map(|t| self.text_el(id, frame, 0, t, cx)),
                };
                if let Some(t) = title {
                    let mut head = v_flex()
                        .gap_0p5()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(t));
                    if let Some(d) = self.s(id, "description", frame) {
                        head = head.child(
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(self.text_el(id, frame, 1, d, cx)),
                        );
                    }
                    e = e.child(head);
                }
                let e = self.classed(e, class.as_deref(), cx).children(kids);
                self.hovered(e, id, frame, cx)
            }
            "Tabs" => self.tabs_el(id, frame, window, cx),
            "Accordion" => self.accordion_el(id, frame, window, cx),
            "Tab" | "Section" => {
                let kids = self.kids(id, frame, window, cx);
                v_flex().gap_2().children(kids).into_any_element()
            }
            "Divider" => if self.flag(id, "vertical", frame) {
                Separator::vertical()
            } else {
                Separator::horizontal()
            }
            .into_any_element(),
            "Spacer" => div().flex_1().into_any_element(),
            "ScrollArea" => self.scroll_el(id, frame, class.as_deref(), window, cx),
            "Sticky" => {
                let kids = self.kids(id, frame, window, cx);
                self.classed(v_flex().gap_2(), class.as_deref(), cx)
                    .children(kids)
                    .into_any_element()
            }
            "Heading" => {
                let clamp = self.clamp(id, frame, cx);
                let (t, body) = self.inline(id, frame, cx);
                self.note(id, frame, &t);
                if t.is_empty() {
                    return self.empty_text();
                }
                let e = div().font_weight(FontWeight::SEMIBOLD).child(body);
                let e = match views_catalog::heading_level(self.num(id, "level", frame)) {
                    1 => e.text_2xl().font_weight(FontWeight::BOLD),
                    2 => e.text_xl(),
                    3 => e.text_lg(),
                    _ => e.text_base(),
                };
                let e = self.classed(e, class.as_deref(), cx);
                self.clamped(id, frame, clamp, e, cx)
            }
            "Text" => {
                let clamp = self.clamp(id, frame, cx);
                let (t, body) = self.inline(id, frame, cx);
                self.note(id, frame, &t);
                if t.is_empty() {
                    return self.empty_text();
                }
                let mut e = div().child(body);
                if let Some(tn) = self.s(id, "tone", frame).filter(|t| t != "default") {
                    e = e.text_color(style::tone(theme, &tn));
                }
                if let Some(sz) = self.s(id, "size", frame) {
                    e = style::text_size(e, &sz);
                }
                if let Some(w) = self.s(id, "weight", frame) {
                    e = style::weight(e, &w);
                }
                let e = self.classed(e, class.as_deref(), cx);
                self.clamped(id, frame, clamp, e, cx)
            }
            "Markdown" => self.markdown_el(id, frame, class.as_deref(), cx),
            "Code" => {
                let t = self.rt.text_raw(id, frame);
                self.note(id, frame, &t);
                let mut e = v_flex()
                    .w_full()
                    .gap_1()
                    .p_3()
                    .rounded(theme.radius)
                    .bg(theme.muted)
                    .text_sm()
                    .font_family(theme.mono_font_family.clone());
                if let Some(l) = self.s(id, "lang", frame) {
                    e = e.child(div().text_xs().text_color(theme.muted_foreground).child(l));
                }
                let body = self.text_el(id, frame, 0, t, cx);
                self.classed(e.child(body), class.as_deref(), cx)
                    .into_any_element()
            }
            "Slot" => self.slot_el(id, frame, window, cx),
            "Menu" => {
                let el = if self.contained() {
                    self.contained_menu(id, frame, cx)
                } else {
                    self.menu_el(id, frame, cx)
                };
                self.natural(id, el)
            }
            "ContextMenu" => {
                let content = self.context_content(id);
                let content = self.children_of_list(&content, frame, window, cx);
                if self.contained() {
                    self.contained_context(id, frame, content, cx)
                } else {
                    self.context_el(id, frame, content, cx)
                }
            }
            "Popover" => {
                let el = if self.contained() {
                    self.contained_popover(id, frame, window, cx)
                } else {
                    self.popover_el(id, frame, cx)
                };
                self.natural(id, el)
            }
            _ => self.widget(n, frame, window, cx),
        };
        el
    }
}

fn justify<E: Styled>(e: E, j: Option<&str>) -> E {
    match j {
        Some("center") => e.justify_center(),
        Some("end") => e.justify_end(),
        Some("between") => e.justify_between(),
        _ => e,
    }
}
