// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Blocks that hold other content: `Quote`, `Figure`, `Empty` and `AvatarGroup`.

use super::layout_text::{SIZE3, p};
use crate::{Category as C, Children, Component, Type::*};

pub const QUOTE: Component = Component {
    tag: "Quote",
    category: C::Text,
    role: "blockquote",
    children: Children::Any,
    parent: None,
    doc: "Words quoted from someone else, set off by a bar on the leading edge, with who said \
          them on a quieter line under them. Holds text and blocks, and other quotes.",
    props: &[p(
        "cite",
        Text,
        "Who said it or where it comes from, shown under the quote after a dash.",
    )],
    example: "<Quote cite=\"Ada Lovelace\"><Text>The engine weaves algebraic patterns.</Text></Quote>",
};

pub const FIGURE: Component = Component {
    tag: "Figure",
    category: C::Text,
    role: "figure",
    children: Children::Any,
    parent: None,
    doc: "One picture, chart, table, code block or drawing with a caption under it. The caption \
          names the figure for assistive technology.",
    props: &[
        p(
            "caption",
            Text,
            "The line under the figure; wraps when it is wider.",
        ),
        p(
            "label",
            Text,
            "Shown in bold before the caption, as Figure 2. Nothing is numbered without it.",
        ),
    ],
    example: "<Figure caption=\"Sales by month\" label=\"Figure 1\"><Chart type=\"bar\" data={data.sales} x=\"month\" y=\"total\" /></Figure>",
};

pub const EMPTY: Component = Component {
    tag: "Empty",
    category: C::Display,
    role: "status",
    children: Children::Any,
    parent: None,
    doc: "What shows when there is nothing to show yet: an icon, a title, a line that says why, \
          and the action that fills it, as a Button child. Not for loading (Spinner, Skeleton) \
          or for an error (Callout). Put it in an Else after an If that tests for the data.",
    props: &[
        p("title", Text, "What is missing, as No orders yet.").required(),
        p(
            "description",
            Text,
            "Why, or what to do; say when a filter hides everything.",
        ),
        p("icon", Icon, "Shown above the title (default inbox)."),
    ],
    example: "<Empty icon=\"search\" title=\"No matches\" description=\"Nothing fits the filter.\"><Button onClick={set(local.q, \"\")}>Clear the filter</Button></Empty>",
};

pub const AVATAR_GROUP: Component = Component {
    tag: "AvatarGroup",
    category: C::Display,
    role: "group",
    children: Children::None,
    parent: None,
    doc: "Several people's avatars overlapping in a row, with +N for those past `max`.",
    props: &[
        p(
            "items",
            List,
            "Records {name, asset}, or names as text; each shows as an Avatar.",
        )
        .required(),
        p("max", Number, "Most avatars shown before +N (default 4)."),
        p("size", SIZE3, "Size."),
    ],
    example: "<AvatarGroup items={[\"Ada Lovelace\", \"Alan Turing\", \"Grace Hopper\"]} max={2} />",
};
