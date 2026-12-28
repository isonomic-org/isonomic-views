// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Slider`: one number in a range, or with `range` a first and a last number, each on the
//! grid of `step`; marks on the track, and the value beside it (under it when `vertical`)
//! unless `showValue` is false.

use ui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Styled, Window,
    component::slider::{Slider, SliderEvent, SliderMark, SliderState, SliderValue},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use super::choice::on_grid;
use crate::{
    ViewPane,
    pane::{Held, Slot},
};

/// At most this many marks are drawn; the rest are dropped.
const MAX_MARKS: usize = 40;

/// A number of `v` that is not NaN.
fn num(v: &Value) -> Option<f64> {
    v.as_num().filter(|n| !n.is_nan())
}

/// What a slider shows for the bound value `v`, held to `lo` to `hi`: one number, or with
/// `range` a first and a last (`{start, end}`; a missing end is the range's own end, and
/// ends that cross are swapped).
fn shown(v: &Value, range: bool, lo: f64, hi: f64) -> (f64, Option<f64>) {
    if !range {
        return (num(v).unwrap_or(lo).clamp(lo, hi), None);
    }
    let a = num(&v.field("start")).unwrap_or(lo).clamp(lo, hi);
    let b = num(&v.field("end")).unwrap_or(hi).clamp(lo, hi);
    (a.min(b), Some(a.max(b)))
}

/// The marks of a `marks` prop: numbers, or records `{value, label}`, inside `lo` to `hi`.
fn marks(v: &Value, lo: f64, hi: f64) -> Vec<SliderMark> {
    let mut out = Vec::new();
    for m in v.as_list().unwrap_or(&[]).iter().take(MAX_MARKS) {
        let (at, label) = match m {
            Value::Map(_) => (num(&m.field("value")), m.field("label")),
            _ => (num(m), Value::Null),
        };
        let Some(at) = at.filter(|n| *n >= lo && *n <= hi) else {
            continue;
        };
        let mark = SliderMark::new(at as f32);
        out.push(match label {
            Value::Null => mark,
            l => mark.label(l.to_text()),
        });
    }
    out
}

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
        let range = self.flag(id, "range", frame);
        let (a, b) = shown(&self.rt.eval(id, "bind", frame), range, lo, hi);
        let want = match b {
            Some(b) => SliderValue::Range(a as f32, b as f32),
            None => SliderValue::Single(a as f32),
        };
        if !self.held.contains_key(&key) {
            let state = cx.new(|_| {
                SliderState::new()
                    .min(lo as f32)
                    .max(hi as f32)
                    .step(step as f32)
                    .default_value(want)
            });
            let f = frame.clone();
            let sub = cx.subscribe_in(&state, window, move |this, _, ev: &SliderEvent, _, cx| {
                let (SliderEvent::Change(v) | SliderEvent::Release(v)) = ev;
                let (lo, hi) = this.range(id, &f, 0.0, 100.0);
                let step = (this.num(id, "step", &f))
                    .filter(|s| s.is_finite() && *s > 0.0)
                    .unwrap_or(1.0);
                let at = |n: f32| Value::Num(on_grid(n as f64, lo, hi, step));
                let v = if this.flag(id, "range", &f) {
                    Value::map(
                        [
                            ("start".to_string(), at(v.start())),
                            ("end".to_string(), at(v.end())),
                        ]
                        .into_iter()
                        .collect(),
                    )
                } else {
                    at(v.start())
                };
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
        if state.read(cx).value() != want {
            state.update(cx, |s, cx| s.set_value(want, window, cx));
        }
        let text = match b {
            Some(b) => format!("{} – {}", views_expr::fmt_num(a), views_expr::fmt_num(b)),
            None => views_expr::fmt_num(a),
        };
        self.note(id, frame, &text);
        let mut slider =
            Slider::new(&state).marks(marks(&self.rt.eval(id, "marks", frame), lo, hi));
        if let Some(name) = self.name(id, frame) {
            slider = slider.accessibility_label(name);
        }
        let vertical = self.flag(id, "vertical", frame);
        let slider = slider.disabled(self.flag(id, "disabled", frame));
        // A vertical slider stands at a fixed height, its value under the track.
        let (row, track) = if vertical {
            let track = div()
                .h(crate::style::vertical_slider_height())
                .child(slider.vertical().h_full());
            (ui::component::v_flex().items_center().gap_2(), track)
        } else {
            (
                ui::component::h_flex().w_full().gap_3(),
                div().flex_1().child(slider),
            )
        };
        let row = row.child(track);
        // The value beside the track, unless the view says not to show it.
        if matches!(self.rt.eval(id, "showValue", frame), Value::Bool(false)) {
            return row.into_any_element();
        }
        let value = div()
            .text_sm()
            .text_color(crate::style::tokens(cx).muted_foreground)
            .child(text);
        let value = if vertical {
            value
        } else {
            value.min_w(crate::style::slider_value_width()).text_right()
        };
        row.child(value).into_any_element()
    }
}
