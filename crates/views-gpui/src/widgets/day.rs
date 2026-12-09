// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `DatePicker` in a contained pane: a button that shows the day and opens a calendar in the
//! pane's own layer, so nothing is drawn outside the pane. A picker with `time` has a typed
//! time field under the calendar; one with `range` shows two months and takes a first and a
//! last day.

use chrono::{NaiveTime, Timelike};
use ui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Styled, Window,
    component::{
        Disableable,
        button::Button,
        calendar::{Calendar, CalendarEvent, CalendarState, Date},
        date_picker::DateTime,
        time_field::{HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision},
        v_flex,
    },
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::{Frame, day_of, moment_of};

use crate::{ViewPane, contain::DayHeld, dates, pane::StateKey, style};

/// What the button says while no day is chosen and the view gave no placeholder.
const PICK: &str = "Pick a day";

/// The height of the button, as tall as the fields beside it.
const FIELD: u16 = 8;

/// The calendar's days as the picker's, at midnight.
fn at_midnight(d: &Date) -> DateTime {
    let m = |d: Option<chrono::NaiveDate>| d.map(|d| d.and_time(NaiveTime::MIN));
    match d {
        Date::Single(a) => DateTime::Single(m(*a)),
        Date::Range(a, b) => DateTime::Range(m(*a), m(*b)),
    }
}

impl ViewPane {
    pub(super) fn contained_date(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let range = self.flag(id, "range", frame);
        let time = !range && self.flag(id, "time", frame);
        let mode = dates::Mode {
            range,
            time,
            twelve: time && self.s(id, "hours", frame).as_deref() == Some("12"),
        };
        let cur = self.rt.eval(id, "bind", frame);
        let bounds: dates::Bounds = (
            day_of(&self.rt.eval(id, "min", frame)),
            day_of(&self.rt.eval(id, "max", frame)),
        );
        if self.contain.days.get(&key).is_none_or(|d| d.mode != mode) {
            self.make_day(id, frame, &key, mode, window, cx);
        }
        let open = self.contain.list.as_ref() == Some(&key);
        let Some(held) = self.contain.days.get_mut(&key) else {
            return ui::div().into_any_element();
        };
        let (calendar, field) = (held.calendar.clone(), held.time.clone());
        if held.bounds != bounds {
            held.bounds = bounds;
            let day = |d: Option<i64>| d.and_then(dates::to_naive);
            calendar.update(cx, |s, _| s.set_bounds(day(bounds.0), day(bounds.1)));
        }
        // While the calendar is open the reader may have picked a first day only; it shows
        // the bound value again once it is closed.
        if !open {
            let want = if time {
                Date::Single(dates::to_picker_at(&cur).start().map(|t| t.date()))
            } else {
                dates::to_picker(&cur, range)
            };
            if calendar.read(cx).date() != want {
                calendar.update(cx, |s, cx| s.set_date(want, window, cx));
            }
            if let (Some(field), Some(at)) = (&field, dates::to_picker_at(&cur).start()) {
                let t = at.time();
                if field.read(cx).time() != t {
                    field.update(cx, |s, cx| s.set_time(t, window, cx));
                }
            }
        }
        let shown = super::date::shown(&cur, range, time);
        self.note(id, frame, &shown);
        let label = if shown.is_empty() {
            self.s(id, "placeholder", frame)
                .unwrap_or_else(|| PICK.to_string())
        } else {
            shown
        };
        let disabled = self.flag(id, "disabled", frame);
        let k = key.clone();
        let mut opener = Button::new(self.eid(id, frame))
            .outline()
            .w_full()
            .h(style::size(FIELD))
            .label(label)
            .dropdown_caret(true)
            .on_click(cx.listener(move |this, _, w, cx| this.list_toggle(&k, w, cx)));
        opener = opener.disabled(disabled);
        if let Some(name) = self.name(id, frame) {
            opener = opener.accessibility_label(name);
        }
        let opener = self.ringed_opener(id, frame, opener.into_any_element(), cx);
        let el = self.anchored(key.clone(), opener);
        if disabled || !open {
            return el;
        }
        let (slot, depth) = self.open_popup(&key, Self::list_close(), cx);
        let mut body = v_flex()
            .gap_2()
            .child(Calendar::new(&calendar).number_of_months(if range { 2 } else { 1 }));
        if let Some(field) = &field {
            body = body.child(TimeField::new(field));
        }
        let body = self.surface(cx).p_3().child(body).into_any_element();
        self.popup_at(
            slot,
            &key,
            |p| p.popup(None, false, false),
            body,
            (depth, ui::Role::Dialog),
            cx,
        );
        el
    }

    /// The calendar, and the time field of a picker with a time, and what they tell the view.
    fn make_day(
        &mut self,
        id: NodeId,
        frame: &Frame,
        key: &StateKey,
        mode: dates::Mode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let calendar = cx.new(|cx| CalendarState::new(window, cx));
        let time = mode.time.then(|| {
            cx.new(|cx| {
                TimeFieldState::new(window, cx)
                    .precision(TimePrecision::Minute)
                    .hour_cycle(if mode.twelve {
                        HourCycle::H12
                    } else {
                        HourCycle::H23
                    })
            })
        });
        let mut subs = Vec::new();
        let (f, k) = (frame.clone(), key.clone());
        subs.push(cx.subscribe_in(
            &calendar,
            window,
            move |this, _, ev: &CalendarEvent, _, cx| {
                let CalendarEvent::Selected(date) = ev;
                let v = if mode.time {
                    let at = this
                        .contain
                        .days
                        .get(&k)
                        .and_then(|d| d.time.as_ref())
                        .map(|t| t.read(cx).time())
                        .unwrap_or(NaiveTime::MIN);
                    match date {
                        Date::Single(Some(d)) => Some(dates::from_picker_at(&DateTime::Single(
                            Some(d.and_time(at)),
                        ))),
                        _ => Some(Value::Null),
                    }
                } else {
                    dates::from_picker(&at_midnight(date))
                };
                // A range with its first day only is no value yet: the calendar stays open.
                let Some(v) = v else {
                    return;
                };
                if this.rt.eval(id, "bind", &f) != v {
                    let _ = this.rt.write_bind(id, &f, v.clone());
                    this.fire(id, "onChange", &f, v, cx);
                }
                if !mode.time {
                    this.contain.list = None;
                }
                cx.notify();
            },
        ));
        if let Some(field) = &time {
            let f = frame.clone();
            subs.push(cx.subscribe_in(
                field,
                window,
                move |this, _, ev: &TimeFieldEvent, _, cx| {
                    let TimeFieldEvent::Change(t) = ev;
                    let cur = this.rt.eval(id, "bind", &f);
                    // A time without a day is kept in the field until a day is picked.
                    let Some((day, _)) = moment_of(&cur) else {
                        return;
                    };
                    let v = Value::str(views_expr::stamp(day, t.hour() * 60 + t.minute()));
                    if cur != v {
                        let _ = this.rt.write_bind(id, &f, v.clone());
                        this.fire(id, "onChange", &f, v, cx);
                    }
                    cx.notify();
                },
            ));
        }
        self.contain.days.insert(
            key.clone(),
            DayHeld {
                calendar,
                time,
                mode,
                bounds: (None, None),
                _subs: subs,
            },
        );
    }
}
