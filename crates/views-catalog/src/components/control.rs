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
          inside an If to run it only then; it starts afresh each time it is shown. Nobody \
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
