// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Choice inputs beyond the first ten: a radio group, a star rating and a combobox.

use super::layout_text::{
    DESCRIPTION, DISABLED, ERROR, LABEL, MESSAGES, ON_CHANGE, OPTIONAL, PLACEHOLDER, READ_ONLY,
    REQUIRED, p,
};
use crate::{Category as C, Children, Component, Type::*};

pub const RADIO_GROUP: Component = Component {
    tag: "RadioGroup",
    category: C::Input,
    role: "radiogroup",
    children: Children::None,
    parent: None,
    doc: "Pick one of a few options, each a radio with its label and an optional line of help.",
    props: &[
        p("bind", Bind("text"), "Where the chosen value is stored."),
        p(
            "options",
            List,
            "Texts, or records {label, value, description}.",
        )
        .required(),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        OPTIONAL,
        ERROR,
        MESSAGES,
        p(
            "direction",
            Enum(&["vertical", "horizontal"]),
            "Stack the radios (default vertical) or set them in a row.",
        ),
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<RadioGroup bind={local.plan} label=\"Plan\" options={[{label: \"Monthly\", value: \"m\", description: \"Cancel any time.\"}, {label: \"Yearly\", value: \"y\"}]} />",
};

pub const CHECKBOX_GROUP: Component = Component {
    tag: "CheckboxGroup",
    category: C::Input,
    role: "group",
    children: Children::None,
    parent: None,
    doc: "Pick any number of a few options, each a checkbox with its label: the bound list \
          holds the values of the ticked ones, in the order of the options. A bound value that \
          is not a list ticks none, and the first press stores a list.",
    props: &[
        p(
            "bind",
            Bind("list"),
            "Where the list of ticked values is stored.",
        ),
        p(
            "options",
            List,
            "Texts, or records {label, value, description}.",
        )
        .required(),
        LABEL,
        DESCRIPTION,
        p(
            "required",
            Bool,
            "At least one must be ticked before a Form submits; a mark follows the label.",
        ),
        OPTIONAL,
        ERROR,
        MESSAGES,
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<CheckboxGroup bind={local.days} label=\"Days\" options={[\"Mon\", \"Tue\", \"Wed\"]} />",
};

pub const RATING: Component = Component {
    tag: "Rating",
    category: C::Input,
    role: "slider",
    children: Children::None,
    parent: None,
    doc: "A row of stars. Stores how many are lit, 0 to `max`. The arrows, Home, End and a digit set it; pressing a lit star sets one below it, so pressing the last lit star lowers it by one.",
    props: &[
        p("bind", Bind("number"), "Where the rating is stored."),
        p("max", Number, "Number of stars, 1 to 10 (default 5)."),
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
    example: "<Rating bind={local.stars} label=\"How was it?\" />",
};

pub const COMBOBOX: Component = Component {
    tag: "Combobox",
    category: C::Input,
    role: "combobox",
    children: Children::None,
    parent: None,
    doc: "Pick from a long list: the dropdown has a search box that narrows the options as the reader types. One option, or several with `multiple`.",
    props: &[
        p(
            "bind",
            Bind("text, or a list with multiple"),
            "Where the chosen value is stored; with `multiple`, the list of chosen values.",
        ),
        p("options", List, "Texts, or records {label, value}.").required(),
        p(
            "multiple",
            Bool,
            "Pick several: the list stays open and each option is ticked or cleared.",
        ),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        OPTIONAL,
        ERROR,
        MESSAGES,
        PLACEHOLDER,
        p(
            "empty",
            Text,
            "Shown in the list when no option matches the search.",
        ),
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<Combobox bind={local.country} options={data.countries} placeholder=\"Choose a country\" />",
};
