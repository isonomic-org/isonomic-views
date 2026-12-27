// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sheets, split panes, carousels, galleries and toggles.

use super::input_display::RATIOS;
use super::layout_text::{DISABLED, HEIGHT, LABEL, ON_CHANGE, READ_ONLY, SIZE3, p};
use crate::{Category as C, Children, Component, Type::*};

pub const SHEET: Component = Component {
    tag: "Sheet",
    category: C::Layout,
    role: "dialog",
    children: Children::Any,
    parent: None,
    doc: "A panel that slides in from an edge of the pane, open while its bound value is \
          true. It takes no room in the view and is closed and focused as a Dialog is: its \
          close button, Escape or a press outside close it and set the value to false. Put it \
          beside the content that opens it, not inside a Dialog, a Sheet or a Popover.",
    props: &[
        p(
            "bind",
            Bind("boolean"),
            "Whether the sheet is open; set it to open and close the sheet.",
        )
        .required(),
        p(
            "side",
            Enum(&["end", "start", "top", "bottom"]),
            "The edge it comes in from (default end).",
        ),
        p("title", Text, "Heading of the sheet."),
        p("description", Text, "Muted line under the title."),
        p(
            "size",
            SIZE3,
            "Width of a sheet at the start or end, height of one at the top or bottom. \
             Default md. It never grows past the pane.",
        ),
        p(
            "dismissible",
            Bool,
            "Whether the reader can close it with its close button, Escape or a press \
             outside. Default true.",
        ),
        p("onClose", Action, "Runs after the reader closes the sheet."),
    ],
    example: "<Sheet bind={local.filters} title=\"Filters\"><Checkbox bind={local.open} label=\"Open only\" /></Sheet>",
};

pub const SPLIT: Component = Component {
    tag: "Split",
    category: C::Layout,
    role: "group",
    children: Children::Only(&["SplitPane"]),
    parent: None,
    doc: "Two or three SplitPane side by side (or one above the other), with a divider \
          between each pair that the reader drags, or moves with the arrow keys once it has \
          the focus. A pane never gets smaller than its min.",
    props: &[
        p(
            "direction",
            Enum(&["row", "column"]),
            "row puts the panes side by side (default), column one above the other.",
        ),
        p(
            "bind",
            Bind("list"),
            "The size of each pane in percent of the split, such as [30, 70]. Moving a \
             divider writes it.",
        ),
        p(
            "height",
            HEIGHT,
            "Height of a split whose panes sit side by side (default md); a column split \
             is always this tall.",
        ),
        ON_CHANGE,
    ],
    example: "<Split bind={local.sizes}><SplitPane label=\"List\" size={30}><Text>Items</Text></SplitPane><SplitPane label=\"Details\"><Text>Item</Text></SplitPane></Split>",
};

pub const SPLIT_PANE: Component = Component {
    tag: "SplitPane",
    category: C::Layout,
    role: "region",
    children: Children::Any,
    parent: Some("Split"),
    doc: "One pane of a Split. Its content scrolls when it is larger than the pane.",
    props: &[
        p("label", Text, "Name of the pane, for screen readers."),
        p(
            "size",
            Number,
            "Its share of the split in percent, before the reader moves a divider. The \
             panes without one share what is left.",
        ),
        p(
            "min",
            Enum(&["xs", "sm", "md", "lg"]),
            "The smallest the pane can be made (default xs).",
        ),
        p(
            "collapsed",
            Bool,
            "Hide the pane; the others take its room. A Split keeps at least one pane.",
        ),
    ],
    example: "<SplitPane label=\"Details\" min=\"sm\"><Text>Item</Text></SplitPane>",
};

pub const CAROUSEL: Component = Component {
    tag: "Carousel",
    category: C::Display,
    role: "region",
    children: Children::Any,
    parent: None,
    doc: "Shows its children one at a time (or a few side by side), as slides, with \
          previous and next buttons and a dot per slide. The arrow keys move once it has the \
          focus, and a swipe moves too. It never moves by itself.",
    props: &[
        p(
            "label",
            Text,
            "Name of the carousel, such as \"Featured plans\".",
        )
        .required(),
        p(
            "bind",
            Bind("number"),
            "The index of the first slide shown, from 0. Optional.",
        ),
        p(
            "per",
            Number,
            "Slides shown side by side, 1 to 4 (default 1).",
        ),
        p(
            "loop",
            Bool,
            "Go from the last slide back to the first, and back. Default false.",
        ),
        p(
            "dots",
            Bool,
            "Show a dot per slide under them. Default true.",
        ),
        ON_CHANGE,
    ],
    example: "<Carousel label=\"Tips\"><Card>Search with /</Card><Card>Pin a thread</Card></Carousel>",
};

pub const GALLERY: Component = Component {
    tag: "Gallery",
    category: C::Display,
    role: "group",
    children: Children::None,
    parent: None,
    doc: "Pictures the host provides, in rows of tiles of one height. Pressing a tile opens \
          it over the pane, with previous, next and close; the arrow keys move and Escape \
          closes.",
    props: &[
        p(
            "items",
            List,
            "The pictures: records {asset, alt}, with an optional caption. An asset is a \
             name the host knows, never a URL.",
        )
        .required(),
        p("label", Text, "Name of the gallery, for screen readers."),
        p("columns", Number, "Tiles in a row, 1 to 6 (default 3)."),
        p(
            "ratio",
            Enum(RATIOS),
            "Width to height of each tile (default 1/1). Pictures of other proportions are \
             cropped in the tile and shown whole when opened.",
        ),
        p(
            "max",
            Number,
            "Tiles shown before the last one says how many more there are; pressing it opens \
             them. Default 24.",
        ),
        p(
            "bind",
            Bind("number"),
            "The index of the open picture, or null while none is open. Optional.",
        ),
    ],
    example: "<Gallery label=\"Site photos\" items={[{asset: \"north\", alt: \"North wall\"}, {asset: \"roof\", alt: \"Roof\"}]} />",
};

const TOGGLE_VARIANT: crate::Prop = p(
    "variant",
    Enum(&["ghost", "outline"]),
    "Look of the button (default ghost).",
);

pub const TOGGLE: Component = Component {
    tag: "Toggle",
    category: C::Input,
    role: "button",
    children: Children::None,
    parent: None,
    doc: "A button that stays pressed or not, such as Bold. Its value is true while pressed. \
          One with only an icon needs a label, which names it.",
    props: &[
        p("bind", Bind("boolean"), "Whether it is pressed."),
        p(
            "label",
            Text,
            "Text of the button, or its name when it shows only its icon.",
        ),
        p("icon", Icon, "Icon of the button."),
        p(
            "iconOnly",
            Bool,
            "Show only the icon; the label names it for screen readers and its tooltip.",
        ),
        TOGGLE_VARIANT,
        p("size", SIZE3, "Size of the button."),
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<Toggle bind={local.bold} icon=\"text-bold\" label=\"Bold\" iconOnly={true} />",
};

pub const TOGGLE_GROUP: Component = Component {
    tag: "ToggleGroup",
    category: C::Input,
    role: "group",
    children: Children::None,
    parent: None,
    doc: "A row of toggles that wraps when it is long. With multiple, any number can be \
          pressed and the value is the list of their values; without it, one at most is, as \
          a radio group, and the value is its value.",
    props: &[
        p(
            "bind",
            Bind("text, or a list with multiple"),
            "The value of the pressed toggle, or the list of values with multiple.",
        ),
        p(
            "options",
            List,
            "Texts, or records {label, value, icon}; a record with an icon and \
             iconOnly: true shows only the icon and is named by its label.",
        )
        .required(),
        p("multiple", Bool, "Let several be pressed at once."),
        LABEL,
        p(
            "required",
            Bool,
            "Keep one pressed: pressing the only pressed toggle leaves it pressed.",
        ),
        TOGGLE_VARIANT,
        p("size", SIZE3, "Size of the buttons."),
        DISABLED,
        READ_ONLY,
        ON_CHANGE,
    ],
    example: "<ToggleGroup bind={local.align} label=\"Alignment\" options={[\"Left\", \"Center\", \"Right\"]} />",
};
