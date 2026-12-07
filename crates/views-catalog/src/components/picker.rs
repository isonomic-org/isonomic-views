// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A time of day and a list of tags the reader types.

use super::layout_text::{
    DESCRIPTION, DISABLED, ERROR, LABEL, ON_CHANGE, PLACEHOLDER, REQUIRED, p,
};
use crate::{Category as C, Children, Component, Type::*};

pub const TIME_PICKER: Component = Component {
    tag: "TimePicker",
    category: C::Input,
    role: "combobox",
    children: Children::None,
    parent: None,
    doc: "Pick a time of day: type it, or choose the hour and the minute from two columns. Stores text on the 24-hour clock, like \"09:30\", so two times compare with < and >.",
    props: &[
        p(
            "bind",
            Bind("text"),
            "Where the time is stored, as \"HH:MM\". Declare a time to start from: a field that holds none shows 00:00.",
        ),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        p(
            "step",
            Number,
            "List every so many minutes in the minute column, 1 to 30 (default 1). Typing still sets any minute.",
        ),
        p(
            "hours",
            Enum(&["24", "12"]),
            "Show a 24-hour clock (default) or a 12-hour clock with AM and PM. The stored text is the same.",
        ),
        p(
            "min",
            Text,
            "The earliest time, as \"HH:MM\". A Form stops its submit before it.",
        ),
        p(
            "max",
            Text,
            "The latest time, as \"HH:MM\". A Form stops its submit after it.",
        ),
        DISABLED,
        ON_CHANGE,
    ],
    example: "<TimePicker bind={local.start} label=\"Starts at\" step={15} />",
};

pub const TAG_INPUT: Component = Component {
    tag: "TagInput",
    category: C::Input,
    role: "listbox",
    children: Children::None,
    parent: None,
    doc: "A list of short texts the reader types: Enter or a comma adds what is typed as a tag, and each tag has a button that removes it. Stores the list of texts; a tag that is already there is not added twice.",
    props: &[
        p("bind", Bind("list"), "Where the list of tags is stored."),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        PLACEHOLDER,
        p(
            "max",
            Number,
            "The most tags the list takes; at that number the field stops taking more.",
        ),
        DISABLED,
        ON_CHANGE,
    ],
    example: "<TagInput bind={local.labels} label=\"Labels\" placeholder=\"Add a label\" />",
};
