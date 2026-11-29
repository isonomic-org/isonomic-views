// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline tags: they style part of a sentence inside Text, Heading or each other.

use super::layout_text::p;
use crate::{Category as C, Children, Component, Type::*};

const fn inline(tag: &'static str, doc: &'static str, example: &'static str) -> Component {
    Component {
        tag,
        category: C::Text,
        role: "none",
        children: Children::Inline,
        parent: None,
        doc,
        props: &[],
        example,
    }
}

pub const STRONG: Component = inline(
    "Strong",
    "Bold text inside a sentence.",
    "<Text>Due <Strong>today</Strong></Text>",
);

pub const EM: Component = inline(
    "Em",
    "Italic text inside a sentence.",
    "<Text>This is <Em>not</Em> final.</Text>",
);

pub const UNDERLINE: Component = inline(
    "Underline",
    "Underlined text inside a sentence.",
    "<Text>Sign <Underline>both</Underline> copies.</Text>",
);

pub const STRIKE: Component = inline(
    "Strike",
    "Struck-through text inside a sentence.",
    "<Text><Strike>$60</Strike> $49</Text>",
);

pub const MONO: Component = inline(
    "Mono",
    "Monospaced text inside a sentence: a name, a key or a short piece of code.",
    "<Text>Set <Mono>retries</Mono> to {local.n}.</Text>",
);

pub const LINK: Component = Component {
    tag: "Link",
    category: C::Text,
    role: "link",
    children: Children::Inline,
    parent: None,
    doc: "A link, alone or inside a sentence. `to` asks the host to open a target; it opens \
          nothing by itself. A Link cannot hold another Link.",
    props: &[
        p(
            "to",
            Text,
            "Target the host opens (a document, record or address).",
        ),
        p("onClick", Action, "Actions to run instead of opening `to`."),
    ],
    example: "<Text>See the <Link to=\"doc:pricing\">pricing details</Link>.</Text>",
};
