// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `TimePicker`: a time of day, typed or chosen from columns of hours and minutes. The
//! bound value is text on the 24-hour clock ("09:30"), whichever clock the field shows.

use chrono::{NaiveTime, Timelike};
use ui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Window,
    component::{
        Disableable,
        time_field::{HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision},
        time_picker::{TimePicker, TimePickerEvent, TimePickerState},
    },
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, format_time, parse_time};

use crate::{
    ViewPane,
    pane::{Held, Slot},
};

/// What a time picker was built from. It is built again when one of these changes.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Clock {
    /// Every so many minutes are listed.
    step: u32,
    /// A 12-hour clock with AM and PM.
    twelve: bool,
}

/// Minutes since midnight as the picker's time.
fn to_time(minutes: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(minutes / 60 % 24, minutes % 60, 0).unwrap_or(NaiveTime::MIN)
}

impl ViewPane {
    pub(super) fn time_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.contained() {
            return self.contained_time(id, frame, window, cx);
        }
        let key = self.key(id, frame);
        let cur = self
            .rt
            .eval(id, "bind", frame)
            .as_str()
            .and_then(parse_time);
        let clock = Clock {
            step: self
                .num(id, "step", frame)
                .filter(|n| n.is_finite())
                .map_or(1, |n| n.round().clamp(1.0, 30.0) as u32),
            twelve: self.s(id, "hours", frame).as_deref() == Some("12"),
        };
        let stale = match self.held.get(&key) {
            Some(Held {
                slot: Slot::Time(_, was),
                ..
            }) => *was != clock,
            _ => true,
        };
        if stale {
            let state = cx.new(|cx| {
                TimePickerState::new(window, cx)
                    .minute_step(clock.step)
                    .hour_cycle(if clock.twelve {
                        HourCycle::H12
                    } else {
                        HourCycle::H23
                    })
            });
            let f = frame.clone();
            let sub = cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &TimePickerEvent, _, cx| {
                    let TimePickerEvent::Change(t) = ev;
                    let v = Value::str(format_time(t.hour() * 60 + t.minute()));
                    if this.rt.eval(id, "bind", &f) != v {
                        let _ = this.rt.write_bind(id, &f, v.clone());
                        this.fire(id, "onChange", &f, v, cx);
                    }
                    cx.notify();
                },
            );
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Time(state, clock),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Time(state, _),
            ..
        }) = self.held.get(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        // A field that holds no time shows midnight; so does one after a reset to none.
        let want = to_time(cur.unwrap_or(0));
        if state.read(cx).time() != want {
            state.update(cx, |s, cx| s.set_time(want, window, cx));
        }
        self.note(id, frame, &cur.map(format_time).unwrap_or_default());
        let mut e = TimePicker::new(&state)
            .disabled(self.flag(id, "disabled", frame))
            .invalid(self.field_error(id, frame).is_some());
        if let Some(label) = self.s(id, "label", frame) {
            e = e.aria_label(label);
        }
        ui::TestSupportExt::test_support(ui::InteractiveElement::id(div(), self.eid(id, frame)))
            .child(e)
            .into_any_element()
    }
}

impl ViewPane {
    /// A `TimePicker` in a contained pane: the typed field alone, with no list to open, so
    /// nothing is drawn outside the pane. The time is typed hour and minute.
    fn contained_time(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let cur = self
            .rt
            .eval(id, "bind", frame)
            .as_str()
            .and_then(parse_time);
        let twelve = self.s(id, "hours", frame).as_deref() == Some("12");
        if self
            .contain
            .times
            .get(&key)
            .is_none_or(|t| t.twelve != twelve)
        {
            let field = cx.new(|cx| {
                TimeFieldState::new(window, cx)
                    .precision(TimePrecision::Minute)
                    .hour_cycle(if twelve {
                        HourCycle::H12
                    } else {
                        HourCycle::H23
                    })
            });
            let f = frame.clone();
            let sub = cx.subscribe_in(
                &field,
                window,
                move |this, _, ev: &TimeFieldEvent, _, cx| {
                    let TimeFieldEvent::Change(t) = ev;
                    let v = Value::str(format_time(t.hour() * 60 + t.minute()));
                    if this.rt.eval(id, "bind", &f) != v {
                        let _ = this.rt.write_bind(id, &f, v.clone());
                        this.fire(id, "onChange", &f, v, cx);
                    }
                    cx.notify();
                },
            );
            self.contain.times.insert(
                key.clone(),
                crate::contain::TimeHeld {
                    field,
                    twelve,
                    _sub: sub,
                },
            );
        }
        let Some(held) = self.contain.times.get(&key) else {
            return div().into_any_element();
        };
        let field = held.field.clone();
        let want = to_time(cur.unwrap_or(0));
        let typing = ui::Focusable::focus_handle(field.read(cx), cx).is_focused(window);
        if field.read(cx).time() != want && !typing {
            field.update(cx, |s, cx| s.set_time(want, window, cx));
        }
        self.note(id, frame, &cur.map(format_time).unwrap_or_default());
        let mut e = TimeField::new(&field)
            .disabled(self.flag(id, "disabled", frame))
            .invalid(self.field_error(id, frame).is_some());
        if let Some(label) = self.s(id, "label", frame) {
            e = e.aria_label(label);
        }
        e.into_any_element()
    }
}
