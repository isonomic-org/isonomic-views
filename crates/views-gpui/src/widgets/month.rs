// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `MonthPicker`: a month of a year. A button shows the month the bound value holds and
//! opens a grid of the twelve months, with a button for the year before and one for the year
//! after. The bound value is text like "2027-03"; `min` and `max` switch off the months
//! outside them.

use ui::{
    AnyElement, App, ClickEvent, Context, IntoElement, ParentElement, Styled, WeakEntity, Window,
    component::{
        Disableable, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        popover::Popover,
        v_flex,
    },
    div,
};
use views_expr::{Value, from_civil, month_text, to_civil};
use views_ir::NodeId;
use views_runtime::{Frame, month_name_in, month_of, year_month};

use crate::{ViewPane, style};

/// The years a month can be written in.
const YEARS: std::ops::RangeInclusive<i64> = 1..=9999;

/// The height of the button, in spacing steps: the height of a date field.
const FIELD: u16 = 8;

/// The months in a row of the grid.
const PER_ROW: usize = 4;

/// The part of a month picker a press lands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MonthPart {
    /// The button that opens the grid.
    Opener,
    /// The buttons for the year before and the year after.
    Earlier,
    Later,
    /// A month of the year shown, 1 to 12.
    Month(u32),
    /// The button that takes the month away.
    Clear,
}

impl MonthPart {
    fn tag(self) -> String {
        match self {
            MonthPart::Opener => "v".into(),
            MonthPart::Earlier => "my-".into(),
            MonthPart::Later => "my+".into(),
            MonthPart::Month(m) => format!("mm{m}-"),
            MonthPart::Clear => "mx".into(),
        }
    }
}

/// What a button of the open grid does when it is pressed.
fn pressed(
    pane: WeakEntity<ViewPane>,
    id: NodeId,
    frame: Frame,
    part: MonthPart,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _, cx| {
        let _ = pane.update(cx, |pane, cx| pane.month_pressed(id, &frame, part, cx));
    }
}

impl ViewPane {
    /// The earliest and the latest month a picker takes, counted in months from year 0.
    fn month_bounds(&self, id: NodeId, frame: &Frame) -> (Option<i64>, Option<i64>) {
        let limit = |prop| month_of(&self.rt.eval(id, prop, frame));
        (limit("min"), limit("max"))
    }

    pub(super) fn month_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let cur = month_of(&self.rt.eval(id, "bind", frame));
        let stored = cur.map(|m| {
            let (y, m) = year_month(m);
            month_text(y, m)
        });
        self.note(id, frame, stored.as_deref().unwrap_or_default());
        let label = match cur {
            Some(m) => month_name_in(m, &self.rt.locale()),
            None => self
                .s(id, "placeholder", frame)
                .unwrap_or_else(|| crate::reader::word("pick.month").to_string()),
        };
        let disabled = self.flag(id, "disabled", frame);
        // Read aloud, the button says what the field is and the month it holds.
        let spoken = match self.s(id, "label", frame) {
            Some(name) => format!("{name}: {label}"),
            None => label.clone(),
        };
        let opener = Button::new(self.eid(id, frame))
            .outline()
            // As tall as the date field it may stand beside.
            .h(style::size(FIELD))
            .label(label)
            .accessibility_label(spoken)
            .dropdown_caret(true)
            .disabled(disabled);
        if disabled {
            self.months.remove(&key);
            return opener.into_any_element();
        }
        if self.contained() {
            return self.contained_month(id, frame, opener, cx);
        }
        let pane = cx.entity().downgrade();
        let (on_change, f) = (pane.clone(), frame.clone());
        let f2 = frame.clone();
        Popover::new(self.eid_as("mp", id, frame))
            .trigger(opener)
            .open(self.months.contains_key(&key))
            .on_open_change(move |open, _, cx| {
                let _ = on_change.update(cx, |pane, cx| pane.month_open(id, &f, *open, cx));
            })
            .content(move |_, _, cx| {
                pane.update(cx, |pane, cx| pane.month_grid(id, &f2, cx))
                    .unwrap_or_else(|_| div().into_any_element())
            })
            .into_any_element()
    }

    /// The month picker of a contained pane: the grid opens in the pane's own layer.
    fn contained_month(
        &mut self,
        id: NodeId,
        frame: &Frame,
        opener: Button,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        let open = self.months.contains_key(&key);
        let f = frame.clone();
        let k = key.clone();
        let opener = opener.on_click(cx.listener(move |this, _, window, cx| {
            this.month_open(id, &f, !open, cx);
            if !open {
                this.popup_focus(&k, cx).focus(window, cx);
            }
        }));
        let el = self.anchored(key.clone(), opener.into_any_element());
        if open {
            let f = frame.clone();
            let close: crate::contain::Close =
                std::rc::Rc::new(move |this, cx| this.month_open(id, &f, false, cx));
            let (slot, depth) = self.open_popup(&key, close, cx);
            let grid = self.month_grid(id, frame, cx);
            let body = self.surface(cx).p_3().child(grid).into_any_element();
            self.popup_at(
                slot,
                &key,
                |p| p.popup(None, false, false),
                body,
                (depth, ui::Role::Dialog),
                cx,
            );
        }
        el
    }

    /// The reader opened or closed the grid. It opens on the year of the month picked, or
    /// else on this year, held inside `min` and `max`.
    fn month_open(&mut self, id: NodeId, frame: &Frame, open: bool, cx: &mut Context<Self>) {
        let key = self.key(id, frame);
        if open {
            let (min, max) = self.month_bounds(id, frame);
            let at = month_of(&self.rt.eval(id, "bind", frame))
                .or_else(|| self.rt.today().and_then(|d| month_of(&Value::Date(d))))
                .or(min)
                .or(max);
            let mut year = at.map_or(*YEARS.start(), |m| year_month(m).0);
            if let Some(max) = max {
                year = year.min(year_month(max).0);
            }
            if let Some(min) = min {
                year = year.max(year_month(min).0);
            }
            self.months
                .insert(key, year.clamp(*YEARS.start(), *YEARS.end()));
        } else {
            self.months.remove(&key);
        }
        cx.notify();
    }

    /// The open grid: the year with a button on each side, the twelve months, and a button
    /// that takes the month away from a field that need not hold one.
    fn month_grid(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let key = self.key(id, frame);
        let Some(&year) = self.months.get(&key) else {
            return div().into_any_element();
        };
        let cur = month_of(&self.rt.eval(id, "bind", frame));
        let (min, max) = self.month_bounds(id, frame);
        let inside = |m: i64| min.is_none_or(|lo| m >= lo) && max.is_none_or(|hi| m <= hi);
        let today = self.rt.today().map(|d| {
            let (y, m, _) = to_civil(d);
            y * 12 + i64::from(m) - 1
        });
        let part = |this: &Self, p: MonthPart| this.eid_as(&p.tag(), id, frame);
        let pane = cx.entity().downgrade();
        let on = |p: MonthPart| pressed(pane.clone(), id, frame.clone(), p);
        let (back, forward) = style::step_icons();
        // A year with no month to pick in it cannot be turned to.
        let reach = |y: i64| YEARS.contains(&y) && (0..12).any(|m| inside(y * 12 + m));
        let head = h_flex()
            .justify_between()
            .items_center()
            .child(
                Button::new(part(self, MonthPart::Earlier))
                    .ghost()
                    .small()
                    .icon(back)
                    .accessibility_label(crate::reader::word("pick.year_before"))
                    .disabled(!reach(year - 1))
                    .on_click(on(MonthPart::Earlier)),
            )
            .child(style::weight(div(), "medium").child(format!("{year:04}")))
            .child(
                Button::new(part(self, MonthPart::Later))
                    .ghost()
                    .small()
                    .icon(forward)
                    .accessibility_label(crate::reader::word("pick.year_after"))
                    .disabled(!reach(year + 1))
                    .on_click(on(MonthPart::Later)),
            );
        let mut grid = v_flex().gap_1();
        // The months as the reader's language names them, alone (not next to a day).
        let loc = self.rt.locale();
        let names: Vec<String> = (1..=12)
            .map(|m| loc.date(from_civil(2000, m, 1), "MMM"))
            .collect();
        for (row, names) in names.chunks(PER_ROW).enumerate() {
            let mut line = h_flex().gap_1();
            for (col, name) in names.iter().enumerate() {
                let m = (row * PER_ROW + col) as u32 + 1;
                let at = year * 12 + i64::from(m) - 1;
                let mut b = Button::new(part(self, MonthPart::Month(m)))
                    .small()
                    .label(name.clone())
                    .accessibility_label(month_name_in(at, &loc))
                    .disabled(!inside(at))
                    .on_click(on(MonthPart::Month(m)));
                b = if cur == Some(at) {
                    b.primary()
                } else if today == Some(at) {
                    b.outline()
                } else {
                    b.ghost()
                };
                line = line.child(div().flex_1().child(b.w_full()));
            }
            grid = grid.child(line);
        }
        let mut body = v_flex().w(style::size(56)).gap_2().child(head).child(grid);
        if cur.is_some() && !self.flag(id, "required", frame) {
            body = body.child(
                Button::new(part(self, MonthPart::Clear))
                    .ghost()
                    .small()
                    .label(crate::reader::word("clear"))
                    .on_click(on(MonthPart::Clear)),
            );
        }
        body.into_any_element()
    }

    /// A press inside the open grid.
    fn month_pressed(
        &mut self,
        id: NodeId,
        frame: &Frame,
        part: MonthPart,
        cx: &mut Context<Self>,
    ) {
        let key = self.key(id, frame);
        let Some(&year) = self.months.get(&key) else {
            return;
        };
        let store = |this: &mut Self, v: Value, cx: &mut Context<Self>| {
            this.months.remove(&key);
            if this.rt.eval(id, "bind", frame) != v {
                let _ = this.rt.write_bind(id, frame, v.clone());
                this.fire(id, "onChange", frame, v, cx);
            }
        };
        match part {
            MonthPart::Earlier if YEARS.contains(&(year - 1)) => {
                self.months.insert(key, year - 1);
            }
            MonthPart::Later if YEARS.contains(&(year + 1)) => {
                self.months.insert(key, year + 1);
            }
            MonthPart::Month(m @ 1..=12) => {
                let at = year * 12 + i64::from(m) - 1;
                let (min, max) = self.month_bounds(id, frame);
                if min.is_none_or(|lo| at >= lo) && max.is_none_or(|hi| at <= hi) {
                    store(self, Value::str(month_text(year, m)), cx);
                }
            }
            MonthPart::Clear => store(self, Value::Null, cx),
            _ => {}
        }
        cx.notify();
    }

    /// The element ID of a part of the `MonthPicker` node `id`. For tests.
    #[doc(hidden)]
    pub fn month_part_id(&self, id: NodeId, frame: &Frame, part: MonthPart) -> ui::ElementId {
        self.eid_as(&part.tag(), id, frame)
    }

    /// The year the open grid of the `MonthPicker` node `id` shows; nothing while it is
    /// closed. For tests and the report.
    #[doc(hidden)]
    pub fn month_year(&self, id: NodeId) -> Option<i64> {
        let found = self.months.iter().find(|((n, _), _)| *n == id);
        found.map(|(_, year)| *year)
    }
}
