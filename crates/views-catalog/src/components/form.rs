// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The form: a group of fields with one submit and one reset.

use super::layout_text::p;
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
