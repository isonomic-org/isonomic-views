// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Calendar`: a month as a grid of days, with the events of each day on it and today marked.
//! Buttons step a month back and forward; the month shown is kept in `bind` when there is one,
//! otherwise per instance with the month pickers' months. A day and an event can be pressed.

use std::collections::BTreeMap;

use ui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, TestSupportExt,
    component::{
        Sizable,
        button::{Button, ButtonVariants},
        h_flex, v_flex,
    },
    div,
};
use views_expr::{Locale, Value, from_civil, month_text};
use views_ir::NodeId;
use views_runtime::{Frame, day_of, month_name_in, month_of, year_month};

use crate::{ViewPane, style};

/// The events written in a day's cell; the rest are counted as "+N more".
pub(crate) const SHOWN_PER_DAY: usize = 2;

/// The height of a day's cell, in size steps.
const DAY_HEIGHT: u16 = 22;

/// The day of the week of a day counted from 1970-01-01, 0 for Sunday.
pub(crate) fn weekday(day: i64) -> i64 {
    (day + 4).rem_euclid(7)
}

/// The first day of month `m` (counted from year 0).
fn first_day(m: i64) -> i64 {
    let (y, mm) = year_month(m);
    from_civil(y, mm, 1)
}

/// The days the grid shows for month `m`: whole weeks from the week of its first day to the
/// week of its last, five or six of them (four for a February that fits).
pub(crate) fn grid_days(m: i64, monday: bool) -> Vec<i64> {
    let (first, next) = (first_day(m), first_day(m + 1));
    let start = weekday(first) - i64::from(monday);
    let start = first - start.rem_euclid(7);
    let weeks = (next - start + 6) / 7;
    (start..start + weeks * 7).collect()
}

/// The events of a list by day, each with its place in the list; events with no day are
/// left out.
pub(crate) fn by_day(events: &[Value]) -> BTreeMap<i64, Vec<(usize, Value)>> {
    let mut days: BTreeMap<i64, Vec<(usize, Value)>> = BTreeMap::new();
    for (i, e) in events.iter().enumerate() {
        if let Some(d) = day_of(&e.field("date")) {
            days.entry(d).or_default().push((i, e.clone()));
        }
    }
    days
}

/// What a screen reader hears for a day: its full date and its events.
pub(crate) fn spoken_day(day: i64, events: &[(usize, Value)], loc: &Locale) -> String {
    let date = loc.date(day, "full");
    match events.len() {
        0 => date,
        n => {
            let titles: Vec<String> = events
                .iter()
                .map(|e| e.1.field("title").to_text())
                .collect();
            let word = if n == 1 { "event" } else { "events" };
            format!("{date}, {n} {word}: {}", titles.join(", "))
        }
    }
}

impl ViewPane {
    /// The month a calendar shows: the month a reader stepped to when it could not be written
    /// to `bind`, its `bind`, its `month`, this month, or the month of its first event.
    fn calendar_month(&self, id: NodeId, frame: &Frame, events: &[Value]) -> Option<i64> {
        (self.months.get(&self.key(id, frame)).copied())
            .or_else(|| month_of(&self.rt.eval(id, "bind", frame)))
            .or_else(|| month_of(&self.rt.eval(id, "month", frame)))
            .or_else(|| self.rt.today().and_then(|d| month_of(&Value::Date(d))))
            .or_else(|| events.iter().find_map(|e| month_of(&e.field("date"))))
    }

    /// Step the month a calendar shows by `by` months.
    fn calendar_step(&mut self, id: NodeId, frame: &Frame, by: i64, cx: &mut Context<Self>) {
        let events = self.rt.eval(id, "events", frame);
        let events = events.as_list().unwrap_or(&[]);
        let Some(m) = self.calendar_month(id, frame, events) else {
            return;
        };
        let to = m + by;
        let (y, mm) = year_month(to);
        if !(1..=9999).contains(&y) {
            return;
        }
        if self.rt.has(id, "bind")
            && self
                .rt
                .write_bind(id, frame, Value::str(month_text(y, mm)))
                .is_ok()
        {
            self.months.remove(&self.key(id, frame));
        } else {
            self.months.insert(self.key(id, frame), to);
        }
        cx.notify();
    }

    pub(crate) fn calendar_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style::tokens(cx);
        let max = self.rt.limits().max_list;
        let events = self.rt.eval(id, "events", frame);
        let events: Vec<Value> = (events.as_list().unwrap_or(&[]).iter().take(max))
            .cloned()
            .collect();
        let Some(month) = self.calendar_month(id, frame, &events) else {
            self.note(id, frame, "");
            return div().into_any_element();
        };
        let title = month_name_in(month, &self.rt.locale());
        self.note(id, frame, &title);
        let monday = self.s(id, "weekStart", frame).as_deref() != Some("sunday");
        let days = grid_days(month, monday);
        let on = by_day(&events);
        let today = self.rt.today();
        let first = first_day(month);
        let last = first_day(month + 1) - 1;

        let step =
            |this: &Self, part: &str, by: i64, icon: &str, name: &str, cx: &mut Context<Self>| {
                let f = frame.clone();
                let mut b = Button::new(this.eid_as(part, id, frame))
                    .ghost()
                    .small()
                    .accessibility_label(name.to_string())
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.calendar_step(id, &f, by, cx)),
                    );
                if let Some(i) = style::icon(icon) {
                    b = b.icon(i);
                }
                b
            };
        let head = h_flex()
            .w_full()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_base()
                    .font_weight(ui::FontWeight::SEMIBOLD)
                    .child(title.clone()),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(step(self, "calp", -1, "chevron-left", "Previous month", cx))
                    .child(step(self, "caln", 1, "chevron-right", "Next month", cx)),
            );

        let names = h_flex().w_full().children(days.iter().take(7).map(|&d| {
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_center()
                .text_color(theme.muted_foreground)
                .child(self.rt.locale().date(d, "EEE"))
        }));

        let mut weeks = v_flex()
            .w_full()
            .border_t_1()
            .border_l_1()
            .border_color(theme.border);
        for week in days.chunks(7) {
            let mut row = h_flex().w_full();
            for &d in week {
                let none = vec![];
                let evs = on.get(&d).unwrap_or(&none);
                row = row.child(self.calendar_day(
                    id,
                    frame,
                    d,
                    evs,
                    (first, last),
                    today,
                    &theme,
                    cx,
                ));
            }
            weeks = weeks.child(row);
        }
        v_flex()
            .id(self.eid(id, frame))
            .test_support()
            .role(ui::Role::Grid)
            .aria_label(title)
            .w_full()
            .gap_2()
            .child(head)
            .child(names)
            .child(weeks)
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn calendar_day(
        &mut self,
        id: NodeId,
        frame: &Frame,
        day: i64,
        events: &[(usize, Value)],
        (first, last): (i64, i64),
        today: Option<i64>,
        theme: &style::Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let outside = day < first || day > last;
        let is_today = today == Some(day);
        let (_, _, dom) = views_expr::to_civil(day);
        let mut number = div().text_xs().px_1().rounded(style::round());
        number = match (is_today, outside) {
            (true, _) => number.bg(theme.primary).text_color(theme.background),
            (false, true) => number.text_color(theme.muted_foreground),
            _ => number,
        };
        let mut cell = v_flex()
            .id(self.eid_as(&format!("cald{day}_"), id, frame))
            .test_support()
            .role(ui::Role::GridCell)
            .aria_label(spoken_day(day, events, &self.rt.locale()))
            .flex_1()
            .min_w_0()
            .h(style::size(DAY_HEIGHT))
            .p_1()
            .gap_0p5()
            .overflow_hidden()
            .border_r_1()
            .border_b_1()
            .border_color(theme.border)
            .child(number.child(dom.to_string()));
        if outside {
            cell = cell.bg(theme.muted);
        }
        if self.rt.has(id, "onDayClick") {
            let f = frame.clone();
            let (hover, press) = (theme.table_hover, theme.accent);
            cell = cell
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .active(move |s| s.bg(press))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.fire(id, "onDayClick", &f, Value::Date(day), cx);
                }));
        }
        for (i, e) in events.iter().take(SHOWN_PER_DAY) {
            cell = cell.child(self.calendar_event(id, frame, *i, e, theme, cx));
        }
        if events.len() > SHOWN_PER_DAY {
            cell = cell.child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(format!("+{} more", events.len() - SHOWN_PER_DAY)),
            );
        }
        cell.into_any_element()
    }

    fn calendar_event(
        &mut self,
        id: NodeId,
        frame: &Frame,
        i: usize,
        e: &Value,
        theme: &style::Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let title = e.field("title").to_text();
        let color = style::tone(theme, &e.field("tone").to_text());
        let mut chip = h_flex()
            .id(self.eid_as(&format!("cale{i}_"), id, frame))
            .test_support()
            .aria_label(title.clone())
            .w_full()
            .min_w_0()
            .gap_1()
            .px_1()
            .rounded(theme.radius * 0.5)
            .bg(color.opacity(0.12))
            .text_xs()
            .child(
                div()
                    .flex_none()
                    .size(style::step(1) * 1.5)
                    .rounded(style::round())
                    .bg(color),
            )
            .child(div().min_w_0().truncate().child(title));
        if self.rt.has(id, "onEventClick") {
            let (f, ev) = (frame.clone(), e.clone());
            let (hover, press) = (color.opacity(0.22), color.opacity(0.32));
            chip = chip
                .role(ui::Role::Button)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .active(move |s| s.bg(press))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.fire(id, "onEventClick", &f, ev.clone(), cx);
                }));
        }
        chip.into_any_element()
    }
}
