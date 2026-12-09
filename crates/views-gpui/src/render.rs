// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The reconciler: walks the node map and builds elements. Layout, text and control nodes
//! live here; inputs are in `widgets`, display components in `display`.

use std::hash::{DefaultHasher, Hash, Hasher};

use ui::{
    AnyElement, Context, ElementId, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    Window,
    component::{
        accordion::Accordion,
        h_flex,
        separator::Separator,
        tab::{Tab, TabBar},
        text::TextView,
        v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::{Kind, NodeId};
use views_runtime::{Chain, Frame};

use crate::{ViewPane, style};

impl ViewPane {
    /// Start the budget of a surface: its clock and its count of elements.
    pub(crate) fn start_budget(&mut self) {
        self.clock.start();
        self.built = 0;
    }

    /// Count one more element; true when the surface has built as many as it may, or ran
    /// out of time.
    fn over_budget(&mut self) -> bool {
        self.built += 1;
        let limits = self.rt.limits();
        self.built > limits.max_render_elements || self.clock.elapsed_us() > limits.max_render_us
    }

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
                (Kind::Element, "For") => {
                    let kids = n.children.clone();
                    let (frames, cut) = self.rt.for_items(id, frame);
                    for f in frames {
                        self.children_into(&kids, &f, window, cx, out);
                    }
                    // A list longer than the list limit says that it shows only part.
                    if let Some(all) = cut {
                        out.push((id, self.cut_note(id, frame, all, cx)));
                    }
                }
                (Kind::Element, "Dialog") => self.dialog_met(id, frame),
                // A timer draws nothing; naming it to the runtime keeps it running.
                (Kind::Element, "Timer") => self.rt.timer(id, frame),
                _ => out.push((id, self.element(id, frame, window, cx))),
            }
        }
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
        let bound = |prop| self.num(id, prop, frame).filter(|n| n.is_finite());
        let (a, b) = (bound("min").unwrap_or(lo), bound("max").unwrap_or(hi));
        if a > b { (b, a) } else { (a, b) }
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

    fn element(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.over_budget() {
            self.truncated = true;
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
        // `select-none` and `select-text` hold for the whole subtree.
        let outer = self.no_select;
        if let Some(on) = style::selectable(class.as_deref()) {
            self.no_select = !on;
        }
        let el = self.tagged(&n, class, &theme, frame, window, cx);
        self.no_select = outer;
        el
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
                style::apply(v_flex().w_full().gap_3().p_4(), class.as_deref(), cx)
                    .children(kids)
                    .into_any_element()
            }
            "Row" => {
                let kids = self.kids(id, frame, window, cx);
                let mut e = h_flex().w_full().gap_2().items_center();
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
                let e = style::apply(e, class.as_deref(), cx).children(kids);
                self.hovered(e, id, frame, cx)
            }
            "Col" => {
                let kids = self.kids(id, frame, window, cx);
                let mut e = v_flex().gap_2();
                e = match self.s(id, "align", frame).as_deref() {
                    Some("start") => e.items_start(),
                    Some("center") => e.items_center(),
                    Some("end") => e.items_end(),
                    _ => e,
                };
                e = justify(e, self.s(id, "justify", frame).as_deref());
                let e = style::apply(e, class.as_deref(), cx).children(kids);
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
                if let Some(t) = self.s(id, "title", frame) {
                    let mut head = v_flex().gap_0p5().child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.text_el(id, frame, 0, t, cx)),
                    );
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
                let e = style::apply(e, class.as_deref(), cx).children(kids);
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
                style::apply(v_flex().gap_2(), class.as_deref(), cx)
                    .children(kids)
                    .into_any_element()
            }
            "Heading" => {
                let clamp = self.clamp(id, frame, cx);
                let (t, body) = self.inline(id, frame, cx);
                self.note(id, frame, &t);
                let e = div().font_weight(FontWeight::SEMIBOLD).child(body);
                let e = match self.num(id, "level", frame).unwrap_or(2.0) as u8 {
                    1 => e.text_2xl().font_weight(FontWeight::BOLD),
                    2 => e.text_xl(),
                    3 => e.text_lg(),
                    _ => e.text_base(),
                };
                let e = style::apply(e, class.as_deref(), cx);
                self.clamped(id, frame, clamp, e, cx)
            }
            "Text" => {
                let clamp = self.clamp(id, frame, cx);
                let (t, body) = self.inline(id, frame, cx);
                self.note(id, frame, &t);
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
                let e = style::apply(e, class.as_deref(), cx);
                self.clamped(id, frame, clamp, e, cx)
            }
            "Markdown" => {
                let t = self.rt.text_raw(id, frame);
                self.note(id, frame, &t);
                style::apply(
                    div()
                        .w_full()
                        .child(TextView::markdown(self.eid(id, frame), t)),
                    class.as_deref(),
                    cx,
                )
                .into_any_element()
            }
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
                style::apply(e.child(body), class.as_deref(), cx).into_any_element()
            }
            "Slot" => self.slot_el(id, frame, window, cx),
            "Menu" if self.contained() => self.contained_menu(id, frame, cx),
            "Popover" if self.contained() => self.contained_popover(id, frame, window, cx),
            "Menu" => self.menu_el(id, frame, cx),
            "Popover" => self.popover_el(id, frame, cx),
            _ => self.widget(n, frame, window, cx),
        };
        el
    }

    fn tabs_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tabs: Vec<(NodeId, String, String)> = self
            .rt
            .doc()
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|c| self.rt.doc().node(*c).is_some_and(|n| n.is("Tab")))
            .map(|c| {
                let label = self.s(c, "label", frame).unwrap_or_default();
                let value = self.s(c, "value", frame).unwrap_or_else(|| label.clone());
                (c, label, value)
            })
            .collect();
        let key = self.key(id, frame);
        let bound = self
            .rt
            .has(id, "bind")
            .then(|| self.rt.eval(id, "bind", frame).to_text());
        let selected = bound
            .and_then(|b| tabs.iter().position(|t| t.2 == b))
            .or_else(|| self.tabs.get(&key).copied())
            .unwrap_or(0)
            .min(tabs.len().saturating_sub(1));
        let values: Vec<String> = tabs.iter().map(|t| t.2.clone()).collect();
        let f = frame.clone();
        let bar = TabBar::new(self.eid(id, frame))
            .selected_index(selected)
            .children(tabs.iter().map(|t| Tab::new().label(t.1.clone())))
            .on_click(cx.listener(move |this, ix: &usize, _, cx| {
                this.tabs.insert((id, f.inst.clone()), *ix);
                if let Some(v) = values.get(*ix) {
                    let v = Value::str(v);
                    if this.rt.has(id, "bind") {
                        let _ = this.rt.write_bind(id, &f, v.clone());
                    }
                    this.fire(id, "onChange", &f, v, cx);
                }
                cx.notify();
            }));
        let body = match tabs.get(selected) {
            Some((c, _, _)) => self.element(*c, frame, window, cx),
            None => div().into_any_element(),
        };
        let class = self.class(id);
        style::apply(v_flex().w_full().gap_3(), class.as_deref(), cx)
            .child(bar)
            .child(body)
            .into_any_element()
    }

    fn accordion_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sections: Vec<NodeId> = self
            .rt
            .doc()
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|c| self.rt.doc().node(*c).is_some_and(|n| n.is("Section")))
            .collect();
        let key = self.key(id, frame);
        // The sections marked `open` until the reader presses one, read on every frame, so a
        // section that streams in after the first frame opens too. Then the reader's choice.
        let open = match self.open.get(&key) {
            Some(open) => open.clone(),
            None => sections
                .iter()
                .enumerate()
                .filter(|(_, s)| self.flag(**s, "open", frame))
                .map(|(i, _)| i)
                .collect(),
        };
        // The box is drawn here, as a Card's is: a border paints over the sections, so its
        // rounded corners stay whole, and the sections show the box's surface through.
        let theme = style::tokens(cx);
        let mut acc = Accordion::new(self.eid(id, frame))
            .multiple(self.flag(id, "multiple", frame))
            .bordered(false);
        let clear = theme.clear;
        for (i, s) in sections.iter().enumerate() {
            let title = self.s(*s, "title", frame).unwrap_or_default();
            let is_open = open.contains(&i);
            let body = if is_open {
                Some(self.element(*s, frame, window, cx))
            } else {
                None
            };
            acc = acc.item(move |item| {
                let item = item.title(title).open(is_open).bg(clear);
                match body {
                    Some(b) => item.child(b),
                    None => item,
                }
            });
        }
        let k = key.clone();
        acc = acc.on_toggle_click(cx.listener(move |this, open: &[usize], _, cx| {
            this.open.insert(k.clone(), open.to_vec());
            cx.notify();
        }));
        let class = self.class(id);
        style::apply(style::accordion_box(div(), &theme), class.as_deref(), cx)
            .child(acc)
            .into_any_element()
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
