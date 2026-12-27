// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Timeline`: events in order on a line, drawn with the library's timeline. Screen readers
//! get a list, each event read as its title, time and body.

use ui::{
    AnyElement, App, IntoElement, ParentElement, Styled,
    component::timeline::{Timeline, TimelineItem, TimelineTone},
    div,
};
use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// The library's marker for a tone word. Info and accent mark the current event.
pub(crate) fn timeline_tone(word: &str) -> TimelineTone {
    match word {
        "success" => TimelineTone::Success,
        "warning" => TimelineTone::Warning,
        "danger" => TimelineTone::Danger,
        "info" | "accent" => TimelineTone::Current,
        _ => TimelineTone::Neutral,
    }
}

/// An event's time as a reader reads it: a day is written out ("Mar 3, 2026"); any other
/// text is written as given; nothing when it has none.
pub(crate) fn time_text(v: &Value) -> Option<String> {
    match v {
        Value::Null => None,
        Value::Date(d) => Some(views_expr::format_date(*d, "MMM d, yyyy")),
        Value::Str(s) => match views_expr::parse_date(s.trim()) {
            Some(d) => Some(views_expr::format_date(d, "MMM d, yyyy")),
            None => Some(s.trim().to_string()).filter(|t| !t.is_empty()),
        },
        other => Some(other.to_text()).filter(|t| !t.is_empty()),
    }
}

/// One item of `items` as (title, time, body, tone); a text item is a title alone.
pub(crate) fn event_parts(item: &Value) -> (String, Option<String>, String, String) {
    match item {
        Value::Map(_) => (
            item.field("title").to_text(),
            time_text(&item.field("time")),
            item.field("body").to_text(),
            item.field("tone").to_text(),
        ),
        other => (other.to_text(), None, String::new(), String::new()),
    }
}

impl ViewPane {
    pub(crate) fn timeline_el(&mut self, id: NodeId, frame: &Frame, cx: &App) -> AnyElement {
        let max = self.rt.limits().max_list;
        let items = self.rt.eval(id, "items", frame);
        let mut items: Vec<Value> = (items.as_list().unwrap_or(&[]).iter().take(max))
            .cloned()
            .collect();
        if self.flag(id, "reverse", frame) {
            items.reverse();
        }
        if items.is_empty() {
            self.note(id, frame, "");
            let empty = self
                .s(id, "empty", frame)
                .unwrap_or_else(|| "Nothing has happened yet.".into());
            return div()
                .text_sm()
                .text_color(style::tokens(cx).muted_foreground)
                .child(empty)
                .into_any_element();
        }
        let mut words = vec![];
        let mut line = Timeline::new(self.eid(id, frame));
        if let Some(label) = self.s(id, "label", frame) {
            line = line.accessibility_label(label);
        }
        for it in &items {
            let (title, time, body, tone) = event_parts(it);
            words.push(title.clone());
            let mut e = TimelineItem::new(title).tone(timeline_tone(&tone));
            if let Some(t) = time {
                e = e.time(t);
            }
            if !body.trim().is_empty() {
                e = e.description(body);
            }
            line = line.item(e);
        }
        self.note(id, frame, &words.join("\n"));
        line.w_full().into_any_element()
    }
}

impl ViewPane {
    /// The element ID of the part `part` of the node `id` at the root instance: a calendar's
    /// day (`cald<day>_`) or event (`cale<index>_`) and its month buttons (`calp`, `caln`),
    /// a board's column (`bdc<index>_`) and card (`bdk<place in the list>_`). For tests.
    #[doc(hidden)]
    pub fn part_id(&self, id: NodeId, part: &str) -> ui::ElementId {
        self.eid_as(part, id, &Frame::root())
    }
}
