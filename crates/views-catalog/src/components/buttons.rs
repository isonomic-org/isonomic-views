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
    doc: "A button. Its text is the label. A button with only an icon needs `label`, or a \
          Tooltip around it, to have a name.",
    props: &[
        p(
            "variant",
            Enum(&["primary", "secondary", "outline", "ghost", "danger", "link"]),
            "Look (default secondary); link draws it as a link but it stays a button.",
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
            "The name assistive technology reads, in place of the text: required for a \
             button with only an icon.",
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
    doc: "Related buttons side by side, read as one group named by its label. Each button \
          keeps its own action; a Menu or SplitButton in it stands with the buttons.",
    props: &[LABEL, DISABLED],
    example: "<ButtonGroup label=\"Text style\"><Button icon=\"text-bold\" label=\"Bold\" onClick={toggle(local.bold)} /><Button icon=\"text-italic\" label=\"Italic\" onClick={toggle(local.italic)} /></ButtonGroup>",
};

pub const SPLIT_BUTTON: Component = Component {
    tag: "SplitButton",
    category: C::Input,
    role: "group",
    children: Children::Only(&["Button", "Menu"]),
    parent: None,
    doc: "A button with a menu of related actions attached: one Button, the main action, then \
          one Menu, opened from a caret beside the button. The Menu's label names the caret \
          and is not drawn. A variant or size on the Button is the caret's too.",
    props: &[DISABLED],
    example: "<SplitButton><Button variant=\"primary\" onClick={call(\"save\")}>Save</Button><Menu label=\"More ways to save\"><MenuItem label=\"Save as draft\" onClick={call(\"draft\")} /></Menu></SplitButton>",
};
