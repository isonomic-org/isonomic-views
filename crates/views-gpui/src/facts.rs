// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Facts` and its `Fact` rows, and `Sources` with what a `Cite` mark opens.

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{h_flex, link::Link, v_flex},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, navs::field, style};

/// What an empty value shows.
const DASH: &str = "\u{2014}";

impl ViewPane {
    pub(crate) fn facts(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let spacious = self.s(id, "density", frame).as_deref() == Some("spacious");
        let items = self.listed(id, "items", frame);
        let mut words = vec![];
        let mut rows = vec![];
        for (i, it) in items.iter().enumerate() {
            let (label, value) = (field(it, "label"), it.field("value"));
            let value = shown(&value);
            words.push(format!("{label}: {value}"));
            let v = div().child(value.clone()).into_any_element();
            rows.push(self.fact_row(id, frame, i, label, Some(value), v, cx));
        }
        self.note(id, frame, &words.join("\n"));
        let kids = self.kids(id, frame, window, cx);
        v_flex()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::List)
            .w_full()
            .gap(style::fact_gap(spacious))
            .children(rows)
            .children(kids)
            .into_any_element()
    }

    pub(crate) fn fact(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = self.s(id, "label", frame).unwrap_or_default();
        let has_kids = self
            .rt
            .doc()
            .node(id)
            .is_some_and(|n| !n.children.is_empty());
        let (said, value) = if has_kids {
            let kids = self.kids(id, frame, window, cx);
            let el = h_flex()
                .flex_wrap()
                .gap_2()
                .children(kids)
                .into_any_element();
            (None, el)
        } else {
            let v = shown(&self.rt.eval(id, "value", frame));
            (Some(v.clone()), div().child(v).into_any_element())
        };
        self.note(
            id,
            frame,
            &format!("{label}: {}", said.as_deref().unwrap_or("")),
        );
        self.fact_row(id, frame, 0, label, said, value, cx)
    }

    /// One row: the label in its column, tied to the value beside it.
    #[allow(clippy::too_many_arguments)]
    fn fact_row(
        &self,
        id: NodeId,
        frame: &Frame,
        i: usize,
        label: String,
        said: Option<String>,
        value: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let mut v = div()
            .id(self.eid_as(&format!("fv{i}-"), id, frame))
            .test_support()
            .role(Role::Definition)
            .flex_1()
            .min_w_0()
            .child(value);
        if let Some(s) = said {
            v = v.aria_label(s);
        }
        h_flex()
            .id(self.eid_as(&format!("fr{i}-"), id, frame))
            .test_support()
            .role(Role::ListItem)
            .w_full()
            .items_start()
            .gap_3()
            .child(
                div()
                    .id(self.eid_as(&format!("fl{i}-"), id, frame))
                    .test_support()
                    .role(Role::Term)
                    .aria_label(label.clone())
                    .w(style::fact_labels())
                    .flex_shrink_0()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(label),
            )
            .child(v)
            .into_any_element()
    }

    pub(crate) fn sources_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Only the view's first `Sources` is drawn: the marks number its items.
        if self.rt.sources_node() != Some(id) {
            return div().into_any_element();
        }
        let theme = style::tokens(cx);
        let title = self
            .s(id, "title", frame)
            .unwrap_or_else(|| "Sources".into());
        let mut words = vec![];
        let mut list = v_flex().gap_1().w_full();
        for (n, it) in self.rt.sources() {
            let title = field(&it, "title");
            let title = if title.is_empty() {
                field(&it, "id")
            } else {
                title
            };
            words.push(format!("{n}. {title}"));
            let to = field(&it, "to");
            let name: ui::AnyElement = if to.is_empty() {
                div().child(title.clone()).into_any_element()
            } else {
                Link::new(self.eid_as(&format!("src{n}-"), id, frame))
                    .child(title.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let effects = this.rt.open_link(id, "items", &to);
                        this.took(effects, cx);
                    }))
                    .into_any_element()
            };
            let mut line = h_flex()
                .gap_2()
                .items_start()
                .text_sm()
                .child(
                    div()
                        .text_color(theme.muted_foreground)
                        .font_features(style::tabular())
                        .child(format!("{n}.")),
                )
                .child(name);
            if let Some(m) = Some(field(&it, "meta")).filter(|m| !m.is_empty()) {
                line = line.child(div().text_color(theme.muted_foreground).child(m));
            }
            list = list.child(line);
        }
        self.note(id, frame, &words.join("\n"));
        v_flex()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::List)
            .aria_label(title.clone())
            .gap_2()
            .w_full()
            .child(
                div()
                    .text_sm()
                    .font_weight(ui::FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(list)
            .into_any_element()
    }

    /// The Tab stop of a link inside a paragraph, named by its source's title when the link is
    /// a `Cite` mark.
    pub(crate) fn cite_named(
        &self,
        link: NodeId,
        frame: &Frame,
        stop: ui::Stateful<ui::Div>,
    ) -> ui::Stateful<ui::Div> {
        let Some((n, item)) = (self.rt.doc().node(link))
            .filter(|n| n.is("Cite"))
            .and_then(|_| self.rt.citation(link, frame))
        else {
            return stop;
        };
        let title = field(&item, "title");
        let name = if title.is_empty() {
            format!("Source {n}")
        } else {
            title
        };
        stop.role(Role::Link).aria_label(name)
    }

    /// A press on a `Cite` mark: its source's `to`, opened through the host.
    pub(crate) fn follow_cite(&mut self, cite: NodeId, frame: &Frame, cx: &mut Context<Self>) {
        let Some((_, item)) = self.rt.citation(cite, frame) else {
            return;
        };
        let to = field(&item, "to");
        if let Some(s) = self.rt.sources_node().filter(|_| !to.is_empty()) {
            let effects = self.rt.open_link(s, "items", &to);
            self.took(effects, cx);
        }
    }
}

/// A value as a fact shows it: a dash when it is null or empty.
fn shown(v: &Value) -> String {
    match v {
        Value::Null => DASH.into(),
        v => Some(v.to_text())
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| DASH.into()),
    }
}
