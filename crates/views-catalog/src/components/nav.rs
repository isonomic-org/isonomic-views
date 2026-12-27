// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Ways through content: `Pagination`, `Steps`, `Breadcrumb` and `Tree`.

use super::layout_text::{DISABLED, LABEL, ON_CHANGE, p};
use crate::{Category as C, Children, Component, Type::*};

/// The states a step of `Steps` may be given; one without a state takes it from `bind`.
pub const STEPS_STATES: &[&str] = &["done", "current", "upcoming", "error"];

pub const PAGINATION: Component = Component {
    tag: "Pagination",
    category: C::Control,
    role: "navigation",
    children: Children::None,
    parent: None,
    doc: "Buttons that move through numbered pages: previous, the pages around the current one \
          with gaps for the rest, and next. Stores the page, from 1. With one page every button \
          is off.",
    props: &[
        p("bind", Bind("number"), "Where the page, from 1, is stored.").required(),
        p("total", Number, "How many pages there are.").required(),
        p(
            "compact",
            Bool,
            "Only the previous and next arrows with the page between, for a narrow pane.",
        ),
        p(
            "label",
            Text,
            "What is paged, read out as the name of the control (default Pages).",
        ),
        DISABLED,
        ON_CHANGE,
    ],
    example: "<Pagination bind={local.page} total={ceil(count(data.orders) / 20)} />",
};

pub const STEPS: Component = Component {
    tag: "Steps",
    category: C::Display,
    role: "list",
    children: Children::None,
    parent: None,
    doc: "The steps of a process in order, with the current one marked: those before it are \
          done, those after it to come. A step may say it failed. With `clickable` a step can \
          be pressed to go back or forward to it.",
    props: &[
        p(
            "steps",
            List,
            "Texts, or records {title, description, state: done|current|upcoming|error}; a \
             step's own state wins over its place.",
        )
        .required(),
        p(
            "bind",
            Bind("number"),
            "Where the current step, from 1, is stored.",
        ),
        p("vertical", Bool, "Stack the steps top to bottom."),
        p(
            "clickable",
            Bool,
            "A step can be pressed to make it current.",
        ),
        LABEL,
        ON_CHANGE,
    ],
    example: "<Steps bind={local.step} steps={[\"Cart\", \"Address\", \"Payment\"]} />",
};

pub const BREADCRUMB: Component = Component {
    tag: "Breadcrumb",
    category: C::Control,
    role: "navigation",
    children: Children::None,
    parent: None,
    doc: "Where the reader is, as the path of places above it; the last item is the current \
          one and is not pressed. Past four items, the middle ones fold behind a button that \
          shows them.",
    props: &[
        p(
            "items",
            List,
            "Texts, or records {label, to}: `to` is a target the host opens.",
        )
        .required(),
        p(
            "onSelect",
            Action,
            "Actions to run when an item is pressed, instead of opening its `to`; `event` is \
             the item.",
        ),
    ],
    example: "<Breadcrumb items={[{label: \"Home\", to: \"page:home\"}, {label: \"Orders\", to: \"page:orders\"}, \"Order 1042\"]} />",
};

pub const TREE: Component = Component {
    tag: "Tree",
    category: C::Display,
    role: "tree",
    children: Children::None,
    parent: None,
    doc: "Nested items, each a row that opens to show its children. A row opens and closes \
          with its arrow or a press; the arrows move, open and close from the keys. Pressing a \
          row selects it. Long trees scroll, drawing only the rows in sight.",
    props: &[
        p(
            "items",
            List,
            "Texts, or records {id, label, children, disabled}: `id` (default its label after its parents' labels, as `src/main.rs`) names \
             the item in `bind` and keeps it open across changes.",
        )
        .required(),
        p(
            "bind",
            Bind("text, or a list with multiple"),
            "Where the id of the selected item is stored.",
        ),
        p(
            "multiple",
            Bool,
            "Pressing a row adds it to the selection or takes it out.",
        ),
        p("open", List, "Ids of the items open at first."),
        LABEL,
        p(
            "onSelect",
            Action,
            "Actions to run when a row is pressed; `event` is its item.",
        ),
    ],
    example: "<Tree bind={local.file} items={[{label: \"src\", children: [\"main.rs\", \"lib.rs\"]}, \"README.md\"]} />",
};
