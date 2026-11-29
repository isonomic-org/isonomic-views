// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Components drawn over the window instead of in the flow of the view.

use super::layout_text::{SIZE3, p};
use crate::{Category as C, Children, Component, Type::*};

pub const DIALOG: Component = Component {
    tag: "Dialog",
    category: C::Layout,
    role: "dialog",
    children: Children::Any,
    parent: None,
    doc: "A modal dialog over the window, open while its bound value is true. It takes no \
          room in the view. Closing it sets the value to false. Put it beside the content \
          that opens it, not inside another Dialog.",
    props: &[
        p(
            "bind",
            Bind("boolean"),
            "Whether the dialog is open; set it to open and close the dialog.",
        )
        .required(),
        p("title", Text, "Heading of the dialog."),
        p("description", Text, "Muted line under the title."),
        p("size", SIZE3, "Width. Default md."),
        p(
            "dismissible",
            Bool,
            "Whether the reader can close it with its close button, Escape or a press \
             outside. Default true.",
        ),
        p(
            "onClose",
            Action,
            "Runs after the reader closes the dialog.",
        ),
    ],
    example: "<Dialog bind={local.adding} title=\"Add a row\"><TextField bind={local.name} label=\"Name\" /><Button onClick={set(local.adding, false)}>Done</Button></Dialog>",
};
