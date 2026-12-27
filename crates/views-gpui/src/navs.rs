// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Pagination`, `Steps` and `Breadcrumb`, drawn with the library's components. Each stores
//! where the reader is through `write_bind`, and runs its event with the new place.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        Disableable, Icon,
        breadcrumb::{Breadcrumb, BreadcrumbItem},
        pagination::Pagination,
        stepper::{Stepper, StepperItem},
        v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::{Node, NodeId};
use views_runtime::Frame;

use crate::{ViewPane, style};

/// The tags drawn here and in `facts.rs` and `tree.rs`.
pub(crate) const NAV_TAGS: &[&str] = &[
    "Pagination",
    "Steps",
    "Breadcrumb",
    "Tree",
    "Facts",
    "Sources",
];

/// The most pages a `Pagination` counts.
const MAX_PAGES: f64 = 1_000_000.0;

/// Past this many items a breadcrumb folds the middle ones.
const CRUMBS: usize = 4;

/// A record's field as text; a text item is its own `title` or `label`.
pub(crate) fn field(item: &Value, key: &str) -> String {
    match item {
        Value::Map(_) => item.field(key).to_text(),
        Value::Str(s) if matches!(key, "title" | "label") => s.to_string(),
        Value::Num(_) | Value::Bool(_) if matches!(key, "title" | "label") => item.to_text(),
        _ => String::new(),
    }
}

impl ViewPane {
    pub(crate) fn nav(
        &mut self,
        n: &Node,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = n.id;
        match n.tag.as_str() {
            "Pagination" => self.pagination(id, frame, cx),
            "Steps" => self.steps(id, frame, cx),
            "Breadcrumb" => self.breadcrumb(id, frame, cx),
            "Tree" => self.tree_el(id, frame, window, cx),
            "Facts" => self.facts(id, frame, window, cx),
            _ => self.sources_el(id, frame, cx),
        }
    }

    /// A list prop's items, at most the list limit of them.
    pub(crate) fn listed(&self, id: NodeId, prop: &str, frame: &Frame) -> Vec<Value> {
        let max = self.rt.limits().max_list;
        let items = self.rt.eval(id, prop, frame);
        (items.as_list().unwrap_or(&[]).iter())
            .take(max)
            .cloned()
            .collect()
    }

    /// The bound place, from 1, held to `1..=count`.
    fn bound_place(&self, id: NodeId, frame: &Frame, count: usize) -> usize {
        let at = self.num(id, "bind", frame).filter(|n| n.is_finite());
        at.map_or(1, |n| n.floor().clamp(1.0, count.max(1) as f64) as usize)
    }

    /// Store a new place and run `onChange` with it, unless it is already the place.
    fn move_to(&mut self, id: NodeId, frame: &Frame, to: usize, cx: &mut Context<Self>) {
        let v = Value::Num(to as f64);
        if self.rt.eval(id, "bind", frame) != v {
            let _ = self.rt.write_bind(id, frame, v.clone());
            self.fire(id, "onChange", frame, v, cx);
        }
    }

    /// `el` in a navigation region named `name`.
    fn region(&self, id: NodeId, frame: &Frame, name: String, el: AnyElement) -> AnyElement {
        div()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Navigation)
            .aria_label(name)
            .child(el)
            .into_any_element()
    }

    fn pagination(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let total = (self.num(id, "total", frame).filter(|t| t.is_finite()))
            .map_or(1, |t| t.floor().clamp(1.0, MAX_PAGES) as usize);
        let page = self.bound_place(id, frame, total);
        self.note(id, frame, &format!("Page {page} of {total}"));
        let f = frame.clone();
        let mut p = Pagination::new(self.eid_as("pages", id, frame))
            .current_page(page)
            .total_pages(total)
            .disabled(self.flag(id, "disabled", frame))
            .on_click(cx.listener(move |this, to: &usize, _, cx| {
                if !this.flag(id, "disabled", &f) {
                    this.move_to(id, &f, *to, cx);
                }
            }));
        if self.flag(id, "compact", frame) {
            p = p.compact();
        }
        let name = self.name(id, frame).unwrap_or_else(|| "Pages".into());
        let el = self.region(id, frame, name, p.into_any_element());
        self.natural(id, el)
    }

    fn steps(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let steps = self.listed(id, "steps", frame);
        if steps.is_empty() {
            return div().into_any_element();
        }
        let at = self.bound_place(id, frame, steps.len()) - 1;
        let clickable = self.flag(id, "clickable", frame);
        let vertical = self.flag(id, "vertical", frame);
        let theme = style::tokens(cx);
        let (done_mark, failed_mark) = style::step_marks();
        let mut words = vec![];
        let items = steps.iter().enumerate().map(|(i, s)| {
            let title = field(s, "title");
            let state = match field(s, "state").as_str() {
                w @ ("done" | "current" | "upcoming" | "error") => w.to_string(),
                _ if i < at => "done".into(),
                _ if i == at => "current".into(),
                _ => "upcoming".into(),
            };
            let said = match state.as_str() {
                "current" => format!("{title}, current step"),
                "error" => format!("{title}, failed"),
                "done" => format!("{title}, done"),
                _ => title.clone(),
            };
            words.push(said.clone());
            let mut text = v_flex()
                .id(self.eid_as(&format!("st{i}-"), id, frame))
                .test_support()
                .role(Role::Label)
                .aria_label(said)
                .child(title);
            // Side by side, a title keeps its words whole and the lines between steps give way.
            text = if vertical {
                text.min_w_0()
            } else {
                text.flex_none().whitespace_nowrap()
            };
            if let Some(d) = Some(field(s, "description")).filter(|d| !d.is_empty()) {
                text = text.child(div().text_xs().text_color(theme.muted_foreground).child(d));
            }
            if state == "error" {
                text = text.text_color(theme.danger);
            }
            let mut item = StepperItem::new().disabled(!clickable).child(text);
            item = match state.as_str() {
                "error" => item.icon(Icon::new(failed_mark).text_color(theme.danger)),
                "done" => item.icon(Icon::new(done_mark)),
                _ => item,
            };
            item
        });
        let items: Vec<StepperItem> = items.collect();
        self.note(id, frame, &words.join("\n"));
        let f = frame.clone();
        let mut s = Stepper::new(self.eid(id, frame))
            .selected_index(at)
            .items(items)
            .on_click(cx.listener(move |this, ix: &usize, _, cx| {
                if this.flag(id, "clickable", &f) {
                    this.move_to(id, &f, ix + 1, cx);
                }
            }));
        if vertical {
            s = s.vertical();
        } else {
            // A step with a description is taller; every step keeps its mark on one line.
            s = s.items_start();
        }
        let el = s.into_any_element();
        match self.name(id, frame) {
            Some(name) => div()
                .id(self.eid_as("name", id, frame))
                .test_support()
                .role(Role::List)
                .aria_label(name)
                .w_full()
                .child(el)
                .into_any_element(),
            None => el,
        }
    }

    fn breadcrumb(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let items = self.listed(id, "items", frame);
        let labels: Vec<String> = items.iter().map(|i| field(i, "label")).collect();
        self.note(id, frame, &labels.join(" / "));
        let key = self.key(id, frame);
        let folded = items.len() > CRUMBS && !self.expanded.contains(&key);
        let width = style::crumb_width();
        let last = items.len().saturating_sub(1);
        let mut crumbs = vec![];
        for (i, label) in labels.iter().enumerate() {
            if folded && i == 1 {
                let k = key.clone();
                crumbs.push(BreadcrumbItem::new("\u{2026}").on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.expanded.insert(k.clone());
                        cx.notify();
                    },
                )));
            }
            if folded && (1..last - 1).contains(&i) {
                continue;
            }
            let mut c = BreadcrumbItem::new(label.clone()).max_w(width).truncate();
            if i < last {
                let f = frame.clone();
                c = c.on_click(cx.listener(move |this, _, _, cx| this.crumb(id, &f, i, cx)));
            }
            crumbs.push(c);
        }
        let el = Breadcrumb::new().children(crumbs).into_any_element();
        let el = self.region(id, frame, "Breadcrumb".into(), el);
        self.natural(id, el)
    }

    #[doc(hidden)]
    /// Press item `at` of a breadcrumb (first instance), or with None the item that shows the
    /// folded ones. For tests: the library's items are not registered for lookup.
    pub fn press_crumb(&mut self, id: NodeId, at: Option<usize>, cx: &mut Context<Self>) {
        let frame = Frame::root();
        match at {
            Some(at) => self.crumb(id, &frame, at, cx),
            None => {
                self.expanded.insert(self.key(id, &frame));
                cx.notify();
            }
        }
    }

    /// A press on a breadcrumb item: `onSelect` with the item, or else its `to` opened.
    fn crumb(&mut self, id: NodeId, frame: &Frame, at: usize, cx: &mut Context<Self>) {
        let Some(item) = self.listed(id, "items", frame).get(at).cloned() else {
            return;
        };
        if self.rt.has(id, "onSelect") {
            self.fire(id, "onSelect", frame, item, cx);
        } else if let Some(to) = Some(field(&item, "to")).filter(|t| !t.is_empty()) {
            let effects = self.rt.open_link(id, "items", &to);
            self.took(effects, cx);
        }
    }
}
