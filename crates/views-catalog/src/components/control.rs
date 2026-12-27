// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Components that draw nothing and act over time.

use super::layout_text::p;
use crate::{Category as C, Children, Component, Type::*};

pub const TIMER: Component = Component {
    tag: "Timer",
    category: C::Control,
    role: "none",
    children: Children::None,
    parent: None,
    doc: "Runs actions every so many seconds while it is shown. It draws nothing. Put it \
          inside an If to run it only then; it starts afresh each time it is shown. A resume \
          after running={false} starts a fresh period and counts from 1 again; a new `every` \
          while it runs starts a fresh period from then and keeps the count. Nobody \
          pressed anything, so call and open need a confirm before them. It needs the host's \
          clock and stays still without one.",
    props: &[
        p("every", Number, "Seconds between runs (at least 0.1).").required(),
        p("running", Bool, "Set false to pause (default true)."),
        p(
            "repeat",
            Bool,
            "Set false to run a single time, `every` seconds after it is shown (default true).",
        ),
        p(
            "onTick",
            Action,
            "Actions to run; `event` counts the runs from 1.",
        ),
    ],
    example: "<Timer every={30} onTick={query(\"orders\", local.rows)} />",
};

pub const WATCH: Component = Component {
    tag: "Watch",
    category: C::Control,
    role: "none",
    children: Children::None,
    parent: None,
    doc: "Runs actions when a value changes. It draws nothing. It looks at the start of each \
          frame and after each press; the first look, and the first after its formula was \
          edited, only notes the value. Hidden by an If, or inside a For, it runs nothing. \
          Watchers that keep changing each other stop after a few rounds. Nobody pressed \
          anything, so call and open need a confirm before them, and focus does not run.",
    props: &[
        p("value", Any, "The value to watch, such as local.query.").required(),
        p(
            "onChange",
            Action,
            "Actions to run when the value changes; `event` is the new value.",
        ),
    ],
    example: "<Watch value={local.query} onChange={query(\"search\", {q: event}, local.hits)} />",
};

pub const ELSE: Component = Component {
    tag: "Else",
    category: C::Control,
    role: "none",
    children: Children::Any,
    parent: None,
    doc: "Shows its children when the If right before it is hidden. With `when` it is an else-if: \
          it shows when its own condition is true and nothing before it in the chain showed, \
          and a further Else may follow it.",
    props: &[p(
        "when",
        Any,
        "Condition, for an else-if. Leave it out for the last branch.",
    )],
    example: "<If when={local.n == 0}><Text>Empty.</Text></If>\
              <Else when={local.n == 1}><Text>One item.</Text></Else>\
              <Else><Text>{local.n} items.</Text></Else>",
};

pub const DEFINE: Component = Component {
    tag: "Define",
    category: C::Control,
    role: "none",
    children: Children::Any,
    parent: Some("View"),
    doc: "Declares a template, directly inside <View> and before its first use. `params` names \
          its parameters; inside, each is read like a variable. Using it, as <Metric \
          label=... value=... />, puts its content there with the parameters set to what the \
          use gives (a quoted value is text, `{...}` a formula of the use's scope, a missing \
          one is null). <Children /> in it stands for the children of the use. It draws \
          nothing itself; a template may use another template, never itself, and may not be \
          named like a component.",
    props: &[
        p(
            "name",
            Text,
            "The template's tag: a capital letter, then letters and digits.",
        )
        .required()
        .literal(),
        p("params", Text, "Its parameter names, separated by spaces.").literal(),
    ],
    example: "<Define name=\"Metric\" params=\"label value\"><Stat label={label} \
              value={value} /></Define><Metric label=\"Users\" value={shared.users} />",
};
