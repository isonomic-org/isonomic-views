// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Views of a list in time and by group: `Timeline`, `Calendar` and `Board`.

use super::layout_text::p;
use crate::{Category as C, Children, Component, Type::*};

/// The first day of a calendar week.
pub const WEEK_STARTS: &[&str] = &["monday", "sunday"];

pub const TIMELINE: Component = Component {
    tag: "Timeline",
    category: C::Display,
    role: "list",
    children: Children::None,
    parent: None,
    doc: "Events in time order, each a dot on a line that joins them, with its time, title, a \
          quieter body and a tone that colors the dot. Drawn in the order of `items`; \
          `reverse` draws the last first, for a list kept oldest first with the newest on top. \
          Use it for a history or a plan; for steps of a task, use a List.",
    props: &[
        p(
            "items",
            List,
            "Records {time, title, body, tone}; `time` is a date, a date and time, or a text \
             written as given. A text item is an event with that title.",
        )
        .required(),
        p("reverse", Bool, "Draw the items last to first."),
        p("label", Text, "What the events are, for a screen reader."),
        p("empty", Text, "Shown when there are no items."),
    ],
    example: "<Timeline items={[{time: \"2026-03-01\", title: \"Ordered\"}, {time: \"2026-03-03\", title: \"Shipped\", tone: \"success\"}]} />",
};

pub const CALENDAR: Component = Component {
    tag: "Calendar",
    category: C::Display,
    role: "grid",
    children: Children::None,
    parent: None,
    doc: "A month as a grid of days with events on them, today marked. Buttons step to the \
          previous and next month; a day with more events than fit shows how many more. A \
          reader presses a day or an event. Use it for things that happen on days; for picking \
          a day, use DatePicker.",
    props: &[
        p(
            "events",
            List,
            "Records {date, title, tone}; `date` is a day (\"2026-03-01\") or a date value. \
             Events with no day are left out.",
        ),
        p(
            "month",
            Any,
            "The month first shown: \"2026-03\" or any day in it (default: this month, or the \
             first event's).",
        ),
        p(
            "bind",
            Bind("text"),
            "Where the month shown is kept, as \"2026-03\"; the buttons write it.",
        ),
        p(
            "weekStart",
            Enum(WEEK_STARTS),
            "The first day of each week (default monday).",
        ),
        p(
            "onDayClick",
            Action,
            "Actions to run when a day is pressed; `event` is the day.",
        ),
        p(
            "onEventClick",
            Action,
            "Actions to run when an event is pressed; `event` is the event.",
        ),
    ],
    example: "<Calendar events={shared.events} onEventClick={set(local.open, event)} />",
};

pub const BOARD: Component = Component {
    tag: "Board",
    category: C::Display,
    role: "group",
    children: Children::None,
    parent: None,
    doc: "Cards in columns, one column per group, each column headed by its name and count. A \
          reader drags a card to another column or place, or moves the card with the focus \
          with Alt and the arrows: Left and Right to the column before or after, Up and Down \
          within its column. A move writes `bind` and runs onMove. Use it for work by status.",
    props: &[
        p(
            "columns",
            List,
            "The columns in order: texts, or records {key, label}. A card's column is its \
             `group` field.",
        )
        .required(),
        p(
            "cards",
            List,
            "Records {title, body, badge, tone} and the `group` field. Ignored when `bind` is \
             set.",
        ),
        p(
            "bind",
            Bind("list"),
            "The stored list of cards; a move writes it with the card's group changed and the \
             card in its new place.",
        ),
        p(
            "group",
            Text,
            "The field of a card that names its column (default column).",
        )
        .literal(),
        p(
            "onMove",
            Action,
            "Actions to run when a card is moved; `event` is {card, from, to, index}, `index` \
             its place in the new column.",
        ),
        p(
            "onCardClick",
            Action,
            "Actions to run when a card is pressed; `event` is the card.",
        ),
        p("empty", Text, "Shown in a column with no cards."),
    ],
    example: "<Board columns={[\"todo\", \"doing\", \"done\"]} bind={shared.tasks} />",
};
