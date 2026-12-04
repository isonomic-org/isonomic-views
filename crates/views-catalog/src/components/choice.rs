// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Choice inputs beyond the first ten: a radio group and a star rating.

use super::layout_text::{DESCRIPTION, DISABLED, ERROR, LABEL, ON_CHANGE, REQUIRED, p};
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
        ERROR,
        p(
            "direction",
            Enum(&["vertical", "horizontal"]),
            "Stack the radios (default vertical) or set them in a row.",
        ),
        DISABLED,
        ON_CHANGE,
    ],
    example: "<RadioGroup bind={local.plan} label=\"Plan\" options={[{label: \"Monthly\", value: \"m\", description: \"Cancel any time.\"}, {label: \"Yearly\", value: \"y\"}]} />",
};

pub const RATING: Component = Component {
    tag: "Rating",
    category: C::Input,
    role: "slider",
    children: Children::None,
    parent: None,
    doc: "A row of stars. Stores how many are lit; pressing the last lit star lowers it by one.",
    props: &[
        p("bind", Bind("number"), "Where the rating is stored."),
        p("max", Number, "Number of stars, 1 to 10 (default 5)."),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        DISABLED,
        ON_CHANGE,
    ],
    example: "<Rating bind={local.stars} label=\"How was it?\" />",
};
