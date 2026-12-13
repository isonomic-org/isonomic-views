// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Choice inputs: sliders, selects and option lists.

use ui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, SharedString, Styled, Window,
    component::{
        IndexPath,
        searchable_list::SearchableVec,
        select::{Select, SelectEvent, SelectState},
        slider::{Slider, SliderEvent, SliderState},
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use super::number::{places, to_places};
use crate::{
    ViewPane,
    pane::{Held, Slot},
};

impl ViewPane {
    pub(super) fn slider_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let (lo, hi) = self.drawn_range(id, frame, 0.0, 100.0);
        let step = (self.num(id, "step", frame))
            .filter(|s| s.is_finite() && *s > 0.0)
            .unwrap_or(1.0);
        let cur = self
            .rt
            .eval(id, "bind", frame)
            .as_num()
            .filter(|n| !n.is_nan())
            .unwrap_or(lo)
            .clamp(lo, hi);
        if !self.held.contains_key(&key) {
            let state = cx.new(|_| {
                SliderState::new()
                    .min(lo as f32)
                    .max(hi as f32)
                    .step(step as f32)
                    .default_value(cur as f32)
            });
            let f = frame.clone();
            let sub = cx.subscribe_in(&state, window, move |this, _, ev: &SliderEvent, _, cx| {
                let (SliderEvent::Change(v) | SliderEvent::Release(v)) = ev;
                let (lo, hi) = this.range(id, &f, 0.0, 100.0);
                let step = (this.num(id, "step", &f))
                    .filter(|s| s.is_finite() && *s > 0.0)
                    .unwrap_or(1.0);
                let v = Value::Num(on_grid(v.start() as f64, lo, hi, step));
                if this.rt.eval(id, "bind", &f) != v {
                    let _ = this.rt.write_bind(id, &f, v.clone());
                    this.fire(id, "onChange", &f, v, cx);
                }
            });
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Slider(state),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Slider(state),
            ..
        }) = self.held.get(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        if state.read(cx).value().start() != cur as f32 {
            state.update(cx, |s, cx| s.set_value(cur as f32, window, cx));
        }
        let text = views_expr::fmt_num(cur);
        self.note(id, frame, &text);
        let mut slider = Slider::new(&state);
        if let Some(name) = self.name(id, frame) {
            slider = slider.accessibility_label(name);
        }
        ui::component::h_flex()
            .w_full()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .child(slider.disabled(self.flag(id, "disabled", frame))),
            )
            .child(
                div()
                    .min_w(crate::style::slider_value_width())
                    .text_sm()
                    .text_right()
                    .text_color(crate::style::tokens(cx).muted_foreground)
                    .child(text),
            )
            .into_any_element()
    }

    pub(super) fn select_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.contained() {
            return self.contained_select(id, frame, cx);
        }
        let key = self.key(id, frame);
        let (labels, values) = options(&self.rt.eval(id, "options", frame));
        let cur = self.rt.eval(id, "bind", frame);
        let sel = values.iter().position(|v| same_choice(v, &cur));
        let stale = match self.held.get(&key) {
            Some(Held {
                slot: Slot::Select(_, v),
                ..
            }) => *v != values,
            _ => true,
        };
        if stale {
            let items = SearchableVec::new(
                labels
                    .iter()
                    .map(|l| SharedString::from(l.clone()))
                    .collect::<Vec<_>>(),
            );
            let state = cx.new(|cx| SelectState::new(items, sel.map(IndexPath::new), window, cx));
            let f = frame.clone();
            let sub = cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &SelectEvent<SearchableVec<SharedString>>, _, cx| {
                    let SelectEvent::Confirm(choice) = ev;
                    let (labels, values) = options(&this.rt.eval(id, "options", &f));
                    let v = choice
                        .as_ref()
                        .and_then(|c| labels.iter().position(|l| l.as_str() == c.as_ref()))
                        .and_then(|i| values.get(i).cloned())
                        .unwrap_or_default();
                    // Confirming the option already chosen changes nothing.
                    if !same_choice(&v, &this.rt.eval(id, "bind", &f)) {
                        let _ = this.rt.write_bind(id, &f, v.clone());
                        this.fire(id, "onChange", &f, v, cx);
                    }
                },
            );
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Select(state, values.clone()),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Select(state, _),
            ..
        }) = self.held.get(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        // Follow the state when it no longer matches the choice the select holds (its
        // confirmed choice, not the row the keys highlight in the open list): a value that is
        // none of the options, null too, leaves nothing chosen.
        let want = sel
            .and_then(|i| labels.get(i))
            .map(|l| SharedString::from(l.clone()));
        if state.read(cx).selected_value() != want.as_ref() {
            state.update(cx, |s, cx| {
                s.set_selected_index(sel.map(IndexPath::new), window, cx)
            });
        }
        self.note(
            id,
            frame,
            &sel.and_then(|i| labels.get(i).cloned()).unwrap_or_default(),
        );
        let mut e = Select::new(&state)
            .disabled(self.flag(id, "disabled", frame))
            .invalid(self.invalid(id, frame));
        if let Some(name) = self.name(id, frame) {
            e = e.accessibility_label(name);
        }
        if let Some(p) = self.s(id, "placeholder", frame) {
            e = e.placeholder(p);
        }
        e.into_any_element()
    }
}

/// Whether the option value `v` is the bound value `cur`: equal, or written alike (the
/// option 2 is the text "2"). The choice shown and the check for a change both use it.
pub(crate) fn same_choice(v: &Value, cur: &Value) -> bool {
    v == cur || v.to_text() == cur.to_text()
}

/// Labels and values of an `options` prop: texts, or records with label and value.
pub(crate) fn options(v: &Value) -> (Vec<String>, Vec<Value>) {
    let mut labels = Vec::new();
    let mut values = Vec::new();
    for o in v.as_list().unwrap_or(&[]) {
        match o {
            Value::Map(_) => {
                let val = o.field("value");
                let label = o.field("label");
                labels.push(if label.is_null() {
                    val.to_text()
                } else {
                    label.to_text()
                });
                values.push(if val.is_null() { label } else { val });
            }
            other => {
                labels.push(other.to_text());
                values.push(other.clone());
            }
        }
    }
    (labels, values)
}

/// A value the library's slider sends, which holds 32-bit numbers, put back on the step grid
/// counted from `lo` in 64 bits: `lo + k * step`, or an end of the range, rounded to the
/// decimals the step and `lo` are written in (so a step of 0.1 stores 0.3, not
/// 0.30000001192092896). Past ten decimals no rounding is done.
pub(crate) fn on_grid(v: f64, lo: f64, hi: f64, step: f64) -> f64 {
    // A 32-bit number keeps about seven significant digits.
    let tol = ((hi - lo).abs().max(lo.abs()).max(1.0) * 1e-6).min(step / 4.0);
    let near = |a: f64, b: f64| (a - b).abs() <= tol;
    if near(v, hi) {
        return hi;
    }
    if near(v, lo) {
        return lo;
    }
    let k = ((v - lo) / step).round();
    let n = lo + k * step;
    let n = match (places(step), places(lo)) {
        (Some(a), Some(b)) => to_places(n, a.max(b)),
        _ => n,
    };
    n.clamp(lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::number::places;

    #[test]
    fn places_hold_only_for_numbers_written_exactly() {
        assert_eq!(places(0.1), Some(1));
        assert_eq!(places(2.0), Some(0));
        assert_eq!(places(0.25), Some(2));
        assert_eq!(places(1.0 / 3.0), None);
        assert_eq!(places(1e-11), None);
    }

    #[test]
    fn a_slider_value_goes_back_on_its_grid() {
        assert_eq!(on_grid(0.3_f32 as f64, 0.0, 1.0, 0.1), 0.3);
        assert_eq!(on_grid(1.0_f32 as f64, 0.0, 1.0, 0.1), 1.0);
        // A bound with no exact decimals: the grid counted from it, in 64 bits.
        let third = 1.0 / 3.0;
        assert_eq!(
            on_grid((third + 1.0) as f32 as f64, third, 10.0, 1.0),
            third + 1.0
        );
        assert_eq!(on_grid(10.0, third, 10.0, 1.0), 10.0);
        // The end of a range that is no multiple of the step.
        assert_eq!(on_grid(10.0, 0.0, 10.0, 3.0), 10.0);
        assert_eq!(on_grid(9.0, 0.0, 10.0, 3.0), 9.0);
    }

    #[test]
    fn a_choice_is_the_same_when_it_is_written_alike() {
        assert!(same_choice(&Value::Num(2.0), &Value::str("2")));
        assert!(same_choice(&Value::str("a"), &Value::str("a")));
        assert!(!same_choice(&Value::str("a"), &Value::Null));
        assert!(same_choice(&Value::str(""), &Value::Null));
    }
}
