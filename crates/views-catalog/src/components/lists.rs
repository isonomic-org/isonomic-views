// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lists: `List` and its written `Item`s.

use super::layout_text::p;
use crate::{Category as C, Children, Component, Type::*};

pub const LIST: Component = Component {
    tag: "List",
    category: C::Display,
    role: "list",
    children: Children::Inline,
    parent: None,
    doc: "A list of items: `items`, or Item children written out, which hold any content, a nested List included. Each level of nesting has its own bullets or numbering. Inline children (with no Item), if any, are each item's text in place of its title, with `item` and `index` in scope.",
    props: &[
        p(
            "items",
            List,
            "Texts, or records {title, description, badge, icon}; an icon from the icon list takes the bullet's place. Needed unless the list has Item children.",
        ),
        p("ordered", Bool, "Number the items."),
        p("start", Number, "The first item's number (default 1)."),
        p("reversed", Bool, "Count down to the last item."),
        p("empty", Text, "Shown when there are no items."),
    ],
    example: "<List items={[\"Bread\", \"Milk\"]} />",
};

pub const ITEM: Component = Component {
    tag: "Item",
    category: C::Display,
    role: "listitem",
    children: Children::Any,
    parent: Some("List"),
    doc: "One item of a List, written out: its text and inline tags, then any blocks, such as a nested List. Items may be made by If, Else and For inside the List.",
    props: &[
        p(
            "icon",
            Icon,
            "An icon in the bullet's place, or after the number.",
        ),
        p(
            "trailing",
            Text,
            "Short text at the end of the row, such as a time.",
        ),
        p("badge", Text, "A badge at the end of the row."),
        p("onClick", Action, "Runs when the item is pressed."),
    ],
    example: "<List ordered><Item>Prepare<List><Item>Wash</Item></List></Item><Item trailing=\"5 min\">Cook</Item></List>",
};
