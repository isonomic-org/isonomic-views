// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Labelled values and their sources: `Facts`, `Fact`, `Cite` and `Sources`.

use super::layout_text::p;
use crate::{Category as C, Children, Component, Type::*};

pub const FACTS: Component = Component {
    tag: "Facts",
    category: C::Text,
    role: "list",
    children: Children::Only(&["Fact", "If", "Else", "For"]),
    parent: None,
    doc: "Labelled values, one per row, with the labels in a column of their own and the values \
          wrapping beside them: the details of an order, a person or a file. Rows come from \
          `Fact` children or from `items`.",
    props: &[
        p(
            "items",
            List,
            "Records {label, value}, drawn before any Fact children.",
        ),
        p(
            "density",
            Enum(&["compact", "spacious"]),
            "Room between the rows (default compact).",
        ),
    ],
    example: "<Facts><Fact label=\"Order\" value=\"1042\" /><Fact label=\"Placed\" value={formatDate(data.order.placed)} /></Facts>",
};

pub const FACT: Component = Component {
    tag: "Fact",
    category: C::Text,
    role: "listitem",
    children: Children::Any,
    parent: None,
    doc: "One row of `Facts`: a label and its value. Children, such as a Badge or a Link, take \
          the place of `value`; with neither, the value is a dash.",
    props: &[
        p("label", Text, "What the value is.").required(),
        p("value", Any, "The value; null or empty shows a dash."),
    ],
    example: "<Fact label=\"Status\"><Badge tone=\"success\">Paid</Badge></Fact>",
};

pub const CITE: Component = Component {
    tag: "Cite",
    category: C::Text,
    role: "link",
    children: Children::Inline,
    parent: None,
    doc: "A numbered mark in a sentence that points to an item of the view's `Sources`; it \
          opens that source through the host. Sources are numbered in the order they are first \
          cited, so citing one twice shows one number. Text inside comes before the mark.",
    props: &[p("source", Text, "The `id` of an item of `Sources`.").required()],
    example: "<Text>Sales rose by a tenth<Cite source=\"q3\" />.</Text>",
};

pub const SOURCES: Component = Component {
    tag: "Sources",
    category: C::Text,
    role: "list",
    children: Children::None,
    parent: None,
    doc: "The numbered list of what the view's `Cite` marks point to, cited ones first in the \
          order of their numbers. One per view.",
    props: &[
        p(
            "items",
            List,
            "Records {id, title, to, meta}: `to` is a target the host opens, `meta` a quieter \
             line such as the publisher.",
        )
        .required(),
        p("title", Text, "The heading (default Sources)."),
    ],
    example: "<Sources items={[{id: \"q3\", title: \"Third quarter report\", to: \"doc:q3\"}]} />",
};
