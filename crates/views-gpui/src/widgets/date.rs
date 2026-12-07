// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `DatePicker`: one day, or with `range` a first and a last day. The picker shows what the
//! bound value holds; `min` and `max` grey out the days outside them.

use ui::{
    AnyElement, AppContext, Context, IntoElement, Window,
    component::{
        Disableable,
        date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    },
    div,
};
use views_ir::NodeId;
use views_runtime::{Frame, day_of, span_of};

use crate::{
    ViewPane, dates,
    pane::{Held, Slot},
};

/// The months a picker of a first and a last day shows side by side.
const RANGE_MONTHS: usize = 2;

impl ViewPane {
    pub(super) fn date_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let range = self.flag(id, "range", frame);
        let cur = self.rt.eval(id, "bind", frame);
        let bounds: dates::Bounds = (
            day_of(&self.rt.eval(id, "min", frame)),
            day_of(&self.rt.eval(id, "max", frame)),
        );
        let stale = match self.held.get(&key) {
            Some(Held {
                slot: Slot::Date(_, was, _),
                ..
            }) => *was != range,
            _ => true,
        };
        if stale {
            let state = cx.new(|cx| {
                if range {
                    DatePickerState::range(window, cx)
                } else {
                    DatePickerState::new(window, cx)
                }
            });
            let f = frame.clone();
            let sub = cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &DatePickerEvent, _, cx| {
                    let DatePickerEvent::Change(dt) = ev;
                    // The first day of a range alone is no value yet.
                    if let Some(v) = dates::from_picker(dt)
                        && this.rt.eval(id, "bind", &f) != v
                    {
                        let _ = this.rt.write_bind(id, &f, v.clone());
                        this.fire(id, "onChange", &f, v, cx);
                    }
                    cx.notify();
                },
            );
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Date(state, range, (None, None)),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Date(state, _, had),
            ..
        }) = self.held.get_mut(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        if *had != bounds {
            *had = bounds;
            let day = |d: Option<i64>| d.and_then(dates::to_naive);
            state.update(cx, |s, cx| s.set_bounds(day(bounds.0), day(bounds.1), cx));
        }
        // What the state holds is shown, also after a reset or a write the host refused.
        let want = dates::to_picker(&cur, range);
        if state.read(cx).date() != want {
            state.update(cx, |s, cx| s.set_date(want, window, cx));
        }
        let shown = match span_of(&cur).filter(|_| range) {
            Some((a, b)) => format!("{} to {}", views_expr::iso_date(a), views_expr::iso_date(b)),
            None => day_of(&cur)
                .filter(|_| !range)
                .map(views_expr::iso_date)
                .unwrap_or_default(),
        };
        self.note(id, frame, &shown);
        let mut e = DatePicker::new(&state)
            .disabled(self.flag(id, "disabled", frame))
            // A day that need not be given can be taken away again.
            .cleanable(!self.flag(id, "required", frame));
        if range {
            e = e.number_of_months(RANGE_MONTHS);
        }
        if let Some(p) = self.s(id, "placeholder", frame) {
            e = e.placeholder(p);
        }
        e.into_any_element()
    }
}
