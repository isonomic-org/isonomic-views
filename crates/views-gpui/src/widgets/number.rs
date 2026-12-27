// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The number field: text that is read as a number, with step buttons.

use ui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Styled, Window,
    component::{
        Disableable,
        input::{
            Input, InputEvent, InputState, MaskPattern, NumberInput, NumberInputEvent, StepAction,
        },
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    pane::{Held, Slot},
};

impl ViewPane {
    pub(super) fn number_input(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        // Read the bounds as drawn, so bounds that cross are told while the field is shown.
        let _ = self.drawn_range(id, frame, f64::MIN, f64::MAX);
        let cur = self.rt.eval(id, "bind", frame).as_num();
        let want = cur.map(views_expr::fmt_num).unwrap_or_default();
        if !self.held.contains_key(&key) {
            let w = want.clone();
            let state = cx.new(|cx| {
                // The field takes what can be a number while it is typed: ASCII digits, a
                // sign first, one point, and commas between the digits before it, which
                // are dropped when the text is read ("1,000" is 1000).
                let mut s = InputState::new(window, cx)
                    .default_value(w)
                    .mask_pattern(MaskPattern::None)
                    .validate(|t, _| number_text(t));
                // The library steps the text by 1 itself unless it is told not to; leave the
                // step to the pane, which reads `step`, `min` and `max`.
                s.set_step(None, window, cx);
                s
            });
            let f = frame.clone();
            let change = cx.subscribe_in(
                &state,
                window,
                move |this, st, ev: &InputEvent, window, cx| {
                    let text = st.read(cx).value().replace(',', "");
                    let n = text.trim().parse::<f64>().ok();
                    match (ev, n) {
                        (InputEvent::Change, Some(n)) => this.set_number(id, &f, n, cx),
                        (InputEvent::PressEnter { .. }, _)
                            if super::text::composing(st, window, cx) => {}
                        (InputEvent::PressEnter { .. }, n) => this.number_entered(id, &f, n, cx),
                        (InputEvent::Focus | InputEvent::Blur, _) => {
                            let v = this.rt.eval(id, "bind", &f);
                            this.focused(id, &f, matches!(ev, InputEvent::Focus), v, cx);
                        }
                        _ => {}
                    }
                },
            );
            let f = frame.clone();
            let step = cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &NumberInputEvent, _, cx| {
                    let NumberInputEvent::Step(a) = ev;
                    if this.flag(id, "disabled", &f) || this.flag(id, "readOnly", &f) {
                        return;
                    }
                    // A step that is not a positive finite number is 1, as on a slider.
                    let s = (this.num(id, "step", &f))
                        .filter(|s| s.is_finite() && *s > 0.0)
                        .unwrap_or(1.0);
                    let cur = (this.rt.eval(id, "bind", &f).as_num())
                        .filter(|n| n.is_finite())
                        .unwrap_or(0.0);
                    let next = if *a == StepAction::Increment {
                        cur + s
                    } else {
                        cur - s
                    };
                    // Rounded to the decimals of the step, or of the value when it has more
                    // (ten at most), so a value with binary noise in it (0.1 + 0.2) comes back
                    // to the step's decimals; a step finer than ten decimals is added as it is.
                    let next = match places(s) {
                        Some(a) => to_places(next, a.max(places(cur).unwrap_or(0))),
                        None => next,
                    };
                    this.set_number(id, &f, next, cx);
                },
            );
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Number(state),
                    _subs: vec![change, step],
                },
            );
        }
        let Some(Held {
            slot: Slot::Number(state),
            ..
        }) = self.held.get(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        let shown = state.read(cx).value().replace(',', "");
        let typed = shown.trim().parse::<f64>().ok();
        // Text that is not a number yet ("-", ".") stays while the reader is typing it.
        let typing =
            typed.is_none() && ui::Focusable::focus_handle(state.read(cx), cx).is_focused(window);
        // The text is replaced only when it differs from the value's text too: a value finer
        // than the ten decimals shown reads back as another number but is shown as it stands.
        if typed != cur
            && shown != want
            && !(cur.is_none() && shown.is_empty())
            && !typing
            && !super::text::marked(&state, window, cx)
        {
            state.update(cx, |s, cx| s.set_value(want.clone(), window, cx));
        }
        self.note(id, frame, &want);
        self.menu_inside(&state, cx);
        let muted = crate::style::tokens(cx).muted_foreground;
        let prefix = (self.s(id, "prefix", frame)).map(|p| div().text_color(muted).child(p));
        let suffix = (self.s(id, "suffix", frame)).map(|sx| div().text_color(muted).child(sx));
        let name = self.name(id, frame);
        let disabled = self.flag(id, "disabled", frame);
        let invalid = self.invalid(id, frame);
        // A read-only number is its text in a read-only field, without step buttons: it can
        // be selected and copied but not changed.
        if self.flag(id, "readOnly", frame) {
            let mut e = Input::new(&state)
                .readonly(true)
                .disabled(disabled)
                .invalid(invalid);
            if let Some(name) = name {
                e = e.accessibility_label(name);
            }
            if let Some(d) = self.described(id, frame) {
                e = e.description(d);
            }
            if let Some(p) = prefix {
                e = e.prefix(p);
            }
            if let Some(sx) = suffix {
                e = e.suffix(sx);
            }
            return e.into_any_element();
        }
        let mut e = NumberInput::new(&state);
        if let Some(name) = name {
            e = e.accessibility_label(name);
        }
        if let Some(p) = prefix {
            e = e.prefix(p);
        }
        if let Some(sx) = suffix {
            e = e.suffix(sx);
        }
        e.disabled(disabled).invalid(invalid).into_any_element()
    }

    /// Enter in a number field: store the number, then run `onSubmit` with it, or submit the
    /// form around a field that has none. A field that holds nothing that reads as a number
    /// is like an empty text field: it stores null and the form decides, so a required
    /// field says so. Its own `onSubmit` does not run without a number.
    fn number_entered(&mut self, id: NodeId, f: &Frame, n: Option<f64>, cx: &mut Context<Self>) {
        if self.flag(id, "disabled", f) {
            return;
        }
        let own = self.rt.has(id, "onSubmit");
        match n {
            Some(n) => self.set_number(id, f, n, cx),
            None if own || !self.form_of.contains_key(&self.key(id, f)) => return,
            None => {
                if !self.rt.eval(id, "bind", f).is_null() {
                    let _ = self.rt.write_bind(id, f, Value::Null);
                    self.fire(id, "onChange", f, Value::Null, cx);
                }
            }
        }
        if own {
            let n = self.rt.eval(id, "bind", f);
            self.fire(id, "onSubmit", f, n, cx);
        } else {
            self.submit_form(id, f, cx);
        }
    }

    fn set_number(&mut self, id: NodeId, f: &Frame, n: f64, cx: &mut Context<Self>) {
        let (lo, hi) = self.range(id, f, f64::MIN, f64::MAX);
        let v = Value::Num(n.clamp(lo, hi));
        if self.rt.eval(id, "bind", f) != v {
            let _ = self.rt.write_bind(id, f, v.clone());
            self.fire(id, "onChange", f, v, cx);
        }
    }
}

/// Whether `t` can be a number while it is typed: an optional sign first, then ASCII digits
/// with commas between them and at most one point, after which come digits only.
pub(crate) fn number_text(t: &str) -> bool {
    let body = t.strip_prefix(['-', '+']).unwrap_or(t);
    let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
    whole.chars().all(|c| c.is_ascii_digit() || c == ',')
        && frac.chars().all(|c| c.is_ascii_digit())
}

/// How many decimals `n` is written with, if it is written exactly in ten or fewer: 0.1 has
/// one, 1/3 and 1e-11 have none that hold.
pub(crate) fn places(n: f64) -> Option<usize> {
    let t = views_expr::fmt_num(n);
    let p = t.find('.').map_or(0, |p| t.len() - p - 1);
    (t.parse::<f64>().ok() == Some(n)).then_some(p)
}

/// `n` rounded to `places` decimals, so that steps of 0.1 add up to 0.3 and not to
/// 0.30000000000000004.
pub(crate) fn to_places(n: f64, places: usize) -> f64 {
    if !n.is_finite() {
        return n;
    }
    format!("{n:.places$}").parse().unwrap_or(n)
}
