// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The form, a group of fields with one submit and one reset, and the radio group.

use super::layout_text::{DESCRIPTION, DISABLED, ERROR, LABEL, ON_CHANGE, REQUIRED, p};
use crate::{Category as C, Children, Component, Type::*};

pub const FORM: Component = Component {
    tag: "Form",
    category: C::Input,
    role: "form",
    children: Children::Any,
    parent: None,
    doc: "A group of fields, laid out top to bottom, with one submit. A Button with \
          type=\"submit\" inside it, or Enter in one of its fields, submits it. A submit \
          first checks the fields: a required field that is empty shows an error, and so \
          does a field whose error is not empty; onSubmit runs only when none does. A \
          Button with type=\"reset\" puts the fields bound to local state back to the \
          values the view declared.",
    props: &[
        p(
            "onSubmit",
            Action,
            "Runs when the form is submitted and no field is wrong.",
        ),
        p("onReset", Action, "Runs after the form was reset."),
    ],
    example: "<Form onSubmit={call(\"invite\", {email: local.email})}><TextField bind={local.email} label=\"Email\" required /><Button type=\"submit\" variant=\"primary\">Invite</Button></Form>",
};

pub const RADIO_GROUP: Component = Component {
    tag: "RadioGroup",
    category: C::Input,
    role: "radiogroup",
    children: Children::None,
    parent: None,
    doc: "A list of options of which one is chosen, each with a round mark. Use it for two \
          to six options that deserve a line each; a SegmentedControl is more compact and a \
          Select holds more.",
    props: &[
        p("bind", Bind("text"), "Where the chosen value is stored."),
        p(
            "options",
            List,
            "Texts, or records {label, value, description}.",
        )
        .required(),
        p(
            "direction",
            Enum(&["column", "row"]),
            "Options under each other (default) or side by side.",
        ),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        DISABLED,
        ON_CHANGE,
    ],
    example: "<RadioGroup bind={local.plan} label=\"Plan\" options={[{label: \"Team\", value: \"team\", description: \"Up to 20 people\"}, {label: \"Business\", value: \"business\"}]} />",
};
