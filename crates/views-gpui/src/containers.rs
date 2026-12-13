// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The containers that show part of their children: `Tabs` shows the panel of the selected
//! tab, `Accordion` the bodies of its open sections. Which tab is selected (when not bound)
//! and which sections are open are renderer state per instance. Also the view's title, which
//! names the view for the host and for assistive technology.

use ui::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, TestSupportExt, Window,
    component::{
        accordion::Accordion,
        tab::{Tab, TabBar},
        v_flex,
    },
    div, px,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// What the renderer keeps for one `Tabs` instance.
#[derive(Default)]
pub(crate) struct TabsState {
    /// The tab the reader last pressed, by node, and where it stood then.
    picked: Option<(NodeId, usize)>,
    /// The scroll of the tab bar, and the tab last brought into sight.
    scroll: ScrollHandle,
    revealed: Option<usize>,
    tries: u8,
}

/// Scroll the bar the least that shows tab `ix` whole, once its bounds are known. Child
/// bounds are laid out unscrolled: content at x is on screen at x plus the offset.
fn reveal(scroll: &ScrollHandle, ix: usize) -> Option<()> {
    let tab = scroll.bounds_for_item(ix)?;
    let view = scroll.bounds();
    let mut off = scroll.offset();
    if tab.right() + off.x > view.right() {
        off.x = view.right() - tab.right();
    }
    if tab.left() + off.x < view.left() {
        off.x = view.left() - tab.left();
    }
    off.x = off.x.min(px(0.)).max(-scroll.max_offset().x);
    scroll.set_offset(off);
    Some(())
}

impl ViewPane {
    /// The view's title: the root `View`'s `title` as text, trimmed; `None` when there is
    /// none or it is blank. A title written as a formula follows the state. The title is not
    /// drawn inside the view: the host names the view by it (a tab, a window, an entry in a
    /// list), and it is the accessible name of the view's root.
    pub fn title(&self) -> Option<String> {
        let root = self.rt.doc().root?;
        if !self.rt.doc().node(root)?.is("View") {
            return None;
        }
        self.s(root, "title", &Frame::root())
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    }

    pub(crate) fn tabs_el(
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
        // A bound value that matches no tab leaves the selection to the reader's last press,
        // kept by the tab's node so a tab added or removed before it moves nothing; if that
        // tab is gone, its place, so a neighbour shows.
        let state = self.tabs.entry(key.clone()).or_default();
        let selected = bound
            .and_then(|b| tabs.iter().position(|t| t.2 == b))
            .or_else(|| {
                let (node, ix) = state.picked?;
                let at = tabs.iter().position(|t| t.0 == node);
                if let Some(at) = at {
                    state.picked = Some((node, at));
                }
                at.or(Some(ix))
            })
            .unwrap_or(0)
            .min(tabs.len().saturating_sub(1));
        // A selected tab out of sight in an overflowing bar scrolls into it, once per change
        // of selection, so the reader can scroll the bar away from it afterwards.
        if state.revealed != Some(selected) {
            match reveal(&state.scroll, selected) {
                Some(()) => state.revealed = Some(selected),
                // Not laid out yet: the next frame has its bounds.
                None if state.tries < 3 && !tabs.is_empty() => {
                    state.tries += 1;
                    cx.notify();
                }
                None => {}
            }
        }
        let scroll = state.scroll.clone();
        for (i, t) in tabs.iter().enumerate() {
            if i != selected {
                self.hidden_tabs.push((t.0, frame.inst.clone()));
            }
        }
        let values: Vec<String> = tabs.iter().map(|t| t.2.clone()).collect();
        let nodes: Vec<NodeId> = tabs.iter().map(|t| t.0).collect();
        let f = frame.clone();
        let bar = TabBar::new(self.eid(id, frame))
            .track_scroll(&scroll)
            .selected_index(selected)
            .children(tabs.iter().map(|t| Tab::new().label(t.1.clone())))
            .on_click(cx.listener(move |this, ix: &usize, _, cx| {
                let (Some(v), Some(node)) = (values.get(*ix), nodes.get(*ix)) else {
                    return;
                };
                // A press on the tab already selected changes nothing: the bound value, or
                // the tab shown when the value is not bound.
                let bound = this.rt.has(id, "bind");
                let same = if bound {
                    this.rt.eval(id, "bind", &f).to_text() == *v
                } else {
                    *ix == selected
                };
                let state = this.tabs.entry((id, f.inst.clone())).or_default();
                state.picked = Some((*node, *ix));
                if !same {
                    let v = Value::str(v);
                    if bound {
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
        // The bar is held to the width of the box, so tabs past it scroll inside the bar
        // instead of widening the view.
        self.classed(v_flex().w_full().min_w_0().gap_3(), class.as_deref(), cx)
            .child(div().w_full().min_w_0().overflow_hidden().child(bar))
            .child(body)
            .into_any_element()
    }

    pub(crate) fn accordion_el(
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
        // The sections marked `open` until the reader opens or closes one, read on every
        // frame, so a section that streams in after the first frame opens too. Then the
        // reader's choice, kept by section, so a section added or removed before an open one
        // leaves it open.
        let open: Vec<NodeId> = match self.open.get(&key) {
            Some(open) => open.clone(),
            None => sections
                .iter()
                .copied()
                .filter(|s| self.flag(*s, "open", frame))
                .collect(),
        };
        let multiple = self.flag(id, "multiple", frame);
        // The box is drawn here, as a Card's is: a border paints over the sections, so its
        // rounded corners stay whole, and the sections show the box's surface through.
        let theme = style::tokens(cx);
        let mut acc = Accordion::new(self.eid(id, frame))
            .multiple(multiple)
            .bordered(false);
        let clear = theme.clear;
        for s in &sections {
            let s = *s;
            let title = self.s(s, "title", frame).unwrap_or_default();
            let is_open = open.contains(&s);
            let body = is_open.then(|| self.element(s, frame, window, cx));
            // The header's title takes the keyboard focus: Enter or Space on it opens or
            // closes its section, as a press on the header does.
            let (k, was) = (key.clone(), open.clone());
            let focus = (self.heads)
                .entry(self.key(s, frame))
                .or_insert_with(|| cx.focus_handle().tab_stop(true))
                .clone();
            let head = style::accordion_head(
                div()
                    .id(self.eid_as("head", s, frame))
                    .test_support()
                    .track_focus(&focus),
                &theme,
            )
            .child(title.clone())
            .on_click(cx.listener(move |this, ev: &ClickEvent, _, cx| {
                if !matches!(ev, ClickEvent::Keyboard(_)) {
                    return;
                }
                let next = if was.contains(&s) {
                    was.iter().copied().filter(|o| *o != s).collect()
                } else if multiple {
                    was.iter().copied().chain([s]).collect()
                } else {
                    vec![s]
                };
                this.open.insert(k.clone(), next);
                cx.notify();
            }));
            acc = acc.item(move |item| {
                let item = item
                    .title(head)
                    .accessibility_label(title)
                    .open(is_open)
                    .bg(clear);
                match body {
                    Some(b) => item.child(b),
                    None => item,
                }
            });
        }
        let (k, all) = (key.clone(), sections.clone());
        acc = acc.on_toggle_click(cx.listener(move |this, open: &[usize], _, cx| {
            let open = open.iter().filter_map(|i| all.get(*i).copied()).collect();
            this.open.insert(k.clone(), open);
            cx.notify();
        }));
        let class = self.class(id);
        self.classed(style::accordion_box(div(), &theme), class.as_deref(), cx)
            .child(acc)
            .into_any_element()
    }
}
