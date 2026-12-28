// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A radio group and a star rating. Both are the library's controls, so they bring the
//! pointing hand, the hover and the pressed look, the focus ring and the arrow keys.

use ui::{
    AnyElement, Axis, Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt,
    component::{
        radio::{Radio, RadioGroup},
        rating::Rating,
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use super::options;
use crate::ViewPane;

/// The most stars a `Rating` draws.
const MOST_STARS: f64 = 10.0;

impl ViewPane {
    pub(super) fn radio_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let list = self.rt.eval(id, "options", frame);
        let (labels, values) = options(&list);
        let helps: Vec<Option<String>> = list
            .as_list()
            .unwrap_or(&[])
            .iter()
            .map(|o| match o {
                Value::Map(_) => Some(o.field("description").to_text()).filter(|t| !t.is_empty()),
                _ => None,
            })
            .collect();
        let cur = self.rt.eval(id, "bind", frame);
        let sel = values
            .iter()
            .position(|v| *v == cur || (!cur.is_null() && v.to_text() == cur.to_text()));
        self.note(
            id,
            frame,
            &sel.and_then(|i| labels.get(i).cloned()).unwrap_or_default(),
        );
        let layout = match self.s(id, "direction", frame).as_deref() {
            Some("horizontal") => Axis::Horizontal,
            _ => Axis::Vertical,
        };
        let muted = crate::style::tokens(cx).muted_foreground;
        let read_only = self.read_only_note(id, frame);
        let radios = labels.into_iter().enumerate().map(|(i, l)| {
            // The group scopes each radio's ID under its own and numbers them by index; the
            // help sits under its radio, so `help` is unique within the group.
            let mut r = Radio::new(ui::ElementId::from(i)).label(l);
            if let Some(d) = read_only {
                r = r.aria_description(d);
            }
            match helps.get(i).cloned().flatten() {
                Some(h) => r.child(
                    div()
                        .id(ui::ElementId::Name("help".into()))
                        .test_support()
                        .text_sm()
                        .text_color(muted)
                        .child(h),
                ),
                None => r,
            }
        });
        let f = frame.clone();
        let mut group = RadioGroup::new(self.eid(id, frame));
        if let Some(name) = self.name(id, frame) {
            group = group.accessibility_label(name);
        }
        group
            .layout(layout)
            .gap_3()
            .selected_index(sel)
            .disabled(self.flag(id, "disabled", frame))
            .children(radios.collect::<Vec<_>>())
            .on_change(cx.listener(move |this, ix: &usize, _, cx| {
                let (_, values) = options(&this.rt.eval(id, "options", &f));
                if let Some(v) = values.get(*ix).cloned()
                    && this.rt.eval(id, "bind", &f) != v
                {
                    let _ = this.rt.write_bind(id, &f, v.clone());
                    this.fire(id, "onChange", &f, v, cx);
                }
                cx.notify();
            }))
            .into_any_element()
    }

    pub(super) fn rating_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let max = self
            .num(id, "max", frame)
            .filter(|n| n.is_finite())
            .unwrap_or(5.0)
            .round()
            .clamp(1.0, MOST_STARS);
        let cur = self
            .rt
            .eval(id, "bind", frame)
            .as_num()
            .filter(|n| n.is_finite())
            .unwrap_or(0.0)
            .round()
            .clamp(0.0, max);
        self.note(id, frame, &views_expr::fmt_num(cur));
        let f = frame.clone();
        let disabled = self.flag(id, "disabled", frame);
        let mut rating = Rating::new(self.eid(id, frame));
        if let Some(name) = self.name(id, frame) {
            rating = rating.accessibility_label(name);
        }
        let rating = rating
            .max(max as usize)
            .value(cur as usize)
            .disabled(disabled)
            .on_click(cx.listener(move |this, n: &usize, _, cx| {
                this.rate(id, &f, *n as f64, cx);
            }));
        // The library takes the arrows, Home and End; a digit sets that many stars, at most
        // `max`, and 0 clears the rating.
        let f = frame.clone();
        div()
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
                let k = &ev.keystroke;
                let digit = k.key.parse::<u8>().ok().filter(|_| k.key.len() == 1);
                if let Some(d) = digit.filter(|_| !disabled && !k.modifiers.modified()) {
                    cx.stop_propagation();
                    this.rate(id, &f, f64::from(d).min(max), cx);
                }
            }))
            .child(rating)
            .into_any_element()
    }

    /// Store `n` stars as the rating of `id`, and run its `onChange` when that changed it.
    fn rate(&mut self, id: NodeId, f: &Frame, n: f64, cx: &mut Context<Self>) {
        let v = Value::Num(n);
        if self.rt.eval(id, "bind", f) != v {
            let _ = self.rt.write_bind(id, f, v.clone());
            self.fire(id, "onChange", f, v, cx);
        }
        cx.notify();
    }
}
