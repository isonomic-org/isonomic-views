// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A time of day, a month, a list of tags the reader types, a palette color and a one-time
//! code.

use super::layout_text::{
    DESCRIPTION, DISABLED, ERROR, LABEL, MESSAGES, ON_CHANGE, OPTIONAL, PLACEHOLDER, READ_ONLY,
    REQUIRED, p,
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
        OPTIONAL,
        ERROR,
        MESSAGES,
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
            "The earliest time, as \"HH:MM\" (\"9am\" is read too). A Form stops its submit before it.",
        ),
        p(
            "max",
            Text,
            "The latest time, as \"HH:MM\" (\"5:30pm\" is read too). A Form stops its submit after it.",
        ),
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<TimePicker bind={local.start} label=\"Starts at\" step={15} />",
};

pub const MONTH_PICKER: Component = Component {
    tag: "MonthPicker",
    category: C::Input,
    role: "combobox",
    children: Children::None,
    parent: None,
    doc: "Pick a month of a year from a grid of the twelve months, with buttons for the year before and after. Stores text like \"2027-03\", so two months compare with < and >; show it with formatDate(local.month, \"MMMM yyyy\").",
    props: &[
        p(
            "bind",
            Bind("text"),
            "Where the month is stored, as \"YYYY-MM\"; null while none is picked.",
        ),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        OPTIONAL,
        ERROR,
        MESSAGES,
        PLACEHOLDER,
        p(
            "min",
            Text,
            "The earliest month, as \"YYYY-MM\" or a date in it; earlier months cannot be picked.",
        ),
        p(
            "max",
            Text,
            "The latest month, as \"YYYY-MM\" or a date in it; later months cannot be picked.",
        ),
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<MonthPicker bind={local.month} label=\"Billing month\" />",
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
        OPTIONAL,
        ERROR,
        MESSAGES,
        PLACEHOLDER,
        p(
            "max",
            Number,
            "The most tags the list takes, a whole number; at that number the field stops taking more. A part of a tag is dropped (2.5 is 2); a negative number is no limit.",
        ),
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<TagInput bind={local.labels} label=\"Labels\" placeholder=\"Add a label\" />",
};

pub const COLOR_PICKER: Component = Component {
    tag: "ColorPicker",
    category: C::Input,
    role: "radiogroup",
    children: Children::None,
    parent: None,
    doc: "Pick one color of the palette from a row of swatches. Stores the name of the color, like \"blue\", never a raw color, so it can be handed to any prop that takes a palette color.",
    props: &[
        p(
            "bind",
            Bind("text"),
            "Where the name of the color is stored; null while none is picked. A value that is not one of the offered colors counts as none picked.",
        ),
        p(
            "colors",
            List,
            "The palette colors offered, in order, like [\"blue\", \"green\", \"red\"] (default blue, green, red, yellow, magenta, cyan and gray). A name outside the palette is left out.",
        ),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        OPTIONAL,
        ERROR,
        MESSAGES,
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<ColorPicker bind={local.color} label=\"Label color\" />",
};

pub const CODE_INPUT: Component = Component {
    tag: "CodeInput",
    category: C::Input,
    role: "textbox",
    children: Children::None,
    parent: None,
    doc: "Type a one-time code of digits, one per box, such as the code a sign-in sends. Stores the digits typed as text, like \"042917\"; Backspace removes the last one.",
    props: &[
        p(
            "bind",
            Bind("text"),
            "Where the digits are stored, as text, so leading zeros stay.",
        ),
        p(
            "length",
            Number,
            "How many digits the code has, 1 to 12 (default 6). A Form stops its submit while fewer, more or anything but digits are held.",
        ),
        p(
            "groups",
            Number,
            "Show the boxes in this many groups with a gap between them (default 2).",
        ),
        p("masked", Bool, "Show a mark in place of each digit typed."),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        OPTIONAL,
        ERROR,
        MESSAGES,
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
        p(
            "onComplete",
            Action,
            "Runs when the last digit is typed; the code is `event`.",
        ),
    ],
    example: "<CodeInput bind={local.code} label=\"Code\" onComplete={call(\"verify\", {code: event})} />",
};
