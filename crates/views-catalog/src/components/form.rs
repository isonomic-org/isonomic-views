// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The form: a group of fields with one submit and one reset.

use super::layout_text::{DESCRIPTION, ERROR, LABEL, ON_ERROR, ON_SUCCESS, OPTIONAL, REQUIRED, p};
use crate::{Category as C, Children, Component, Prop, Type::*};

const GROUP_DISABLED: Prop = p(
    "disabled",
    Bool,
    "Disables every control inside, whatever their own disabled says.",
);
const LABELS: Prop = p(
    "labels",
    Enum(&["above", "beside", "auto"]),
    "Where the labels of the fields inside stand: above the control (default), beside it, \
     or auto, beside it while the pane is md wide or wider and above it when narrower.",
);

pub const FORM: Component = Component {
    tag: "Form",
    category: C::Input,
    role: "form",
    children: Children::Any,
    parent: None,
    doc: "A group of fields, laid out top to bottom, with one submit. A Button with \
          type=\"submit\" inside it, or Enter in one of its fields, submits it. A submit \
          first checks the fields it shows: required ones must be filled, text must fit \
          minLength and maxLength, a number min and max, and a TextField of type email \
          must hold an address; a text field with pattern must have that shape. A field \
          that breaks a rule says so under it, in its own words when its messages give \
          some (keyed required, minLength, maxLength, min, max, type, length or \
          pattern), once a submit was stopped or, for a text field, text area or number input, \
          once the reader changed it and left it; so does a field whose error is not \
          empty. A stopped submit puts the focus in the first field that stops it. onSubmit runs only when no field does, with the \
          fields' values as event: a record of each value under the last name of its \
          bind path. While a request onSubmit started waits for its answer, the submit \
          buttons are busy and the form takes no other submit. A Button with \
          type=\"reset\" puts the fields bound to local state back to the values the \
          view declared, and with resetShared those bound to shared state too. Formulas \
          inside it read form.valid (no field would stop a submit now), form.dirty (a \
          field bound to state holds something other than what the view declared) and \
          form.errors (the line of each field that would stop a submit, in order).",
    props: &[
        p(
            "onSubmit",
            Action,
            "Runs when the form is submitted and no field is wrong; the fields' values are `event`.",
        ),
        p(
            "resetShared",
            Bool,
            "A reset also puts fields bound to shared state back to what the view declared.",
        ),
        p("onReset", Action, "Runs after the form was reset."),
        GROUP_DISABLED,
        LABELS,
        ON_SUCCESS,
        ON_ERROR,
    ],
    example: "<Form onSubmit={call(\"invite\", event)}><TextField bind={local.email} label=\"Email\" type=\"email\" required /><Button type=\"submit\" variant=\"primary\">Invite</Button></Form>",
};

pub const FIELD: Component = Component {
    tag: "Field",
    category: C::Input,
    role: "group",
    children: Children::Any,
    parent: None,
    doc: "A label, help and error around any content: a row of controls that make one \
          value, or a control drawn by the host. The label names the group and the help \
          under it describes the group; the error stands under the content. Inside a Form an error that is not empty stops \
          the submit, as a control's does; required only draws the mark, and the controls \
          inside are checked as they are anywhere in the form.",
    props: &[
        LABEL,
        DESCRIPTION,
        REQUIRED,
        OPTIONAL,
        ERROR,
        GROUP_DISABLED,
        LABELS,
    ],
    example: "<Field label=\"Size\" error={local.w * local.h > 100 ? \"Too large.\" : null}><Row><NumberInput bind={local.w} /><NumberInput bind={local.h} /></Row></Field>",
};
