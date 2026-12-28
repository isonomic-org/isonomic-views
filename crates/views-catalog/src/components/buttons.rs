// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Buttons: one button, a group of buttons side by side, and a split button (a button with a
//! menu of related actions attached).

use super::layout_text::{DISABLED, LABEL, ON_ERROR, ON_HOVER, ON_SUCCESS, SIZE3, p};
use crate::{Category as C, Children, Component, Type::*};

pub const BUTTON: Component = Component {
    tag: "Button",
    category: C::Input,
    role: "button",
    children: Children::Styled,
    parent: None,
    doc: "A button. Its text is the label.",
    props: &[
        p(
            "variant",
            Enum(&["primary", "secondary", "outline", "ghost", "danger", "link"]),
            "Look (default secondary).",
        ),
        p("size", SIZE3, "Size."),
        p("icon", Icon, "Leading icon."),
        p(
            "trailingIcon",
            Icon,
            "Icon after the label, like chevron-right.",
        ),
        p(
            "label",
            Text,
            "Name read out in place of the text; needed with only an icon.",
        ),
        p(
            "loading",
            Bool,
            "Busy: a spinner, and presses do nothing. A button is busy by itself while a query or call its onClick started waits for the host.",
        ),
        p(
            "type",
            Enum(&["button", "submit", "reset"]),
            "Inside a Form: submit or reset it after onClick (default button).",
        ),
        DISABLED,
        p("onClick", Action, "Actions to run."),
        ON_HOVER,
        ON_SUCCESS,
        ON_ERROR,
    ],
    example: "<Button variant=\"primary\" onClick={set(local.n, local.n + 1)}>Add</Button>",
};

pub const BUTTON_GROUP: Component = Component {
    tag: "ButtonGroup",
    category: C::Input,
    role: "group",
    children: Children::Only(&["Button", "Menu", "SplitButton", "If", "Else", "For"]),
    parent: None,
    doc: "Related buttons side by side, read as one group named by its label.",
    props: &[LABEL, DISABLED],
    example: "<ButtonGroup label=\"Text style\"><Button icon=\"text-bold\" label=\"Bold\" onClick={toggle(local.bold)} /><Button icon=\"text-italic\" label=\"Italic\" onClick={toggle(local.italic)} /></ButtonGroup>",
};

pub const SPLIT_BUTTON: Component = Component {
    tag: "SplitButton",
    category: C::Input,
    role: "group",
    children: Children::Only(&["Button", "Menu"]),
    parent: None,
    doc: "One Button, the main action, then one Menu of related actions, opened from a \
          caret named by the Menu's label.",
    props: &[DISABLED],
    example: "<SplitButton><Button onClick={call(\"save\")}>Save</Button><Menu label=\"More\"><MenuItem label=\"Draft\" onClick={call(\"draft\")} /></Menu></SplitButton>",
};
