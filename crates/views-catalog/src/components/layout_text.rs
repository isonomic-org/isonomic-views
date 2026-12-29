// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout and text components.

use crate::{Category as C, Children, Component, Prop, Type::*};

pub(crate) const ALIGN: crate::Type = Enum(&["start", "center", "end", "stretch"]);
pub(crate) const JUSTIFY: crate::Type = Enum(&["start", "center", "end", "between"]);
pub(crate) const SIZE3: crate::Type = Enum(&["sm", "md", "lg"]);
pub(crate) const HEIGHT: crate::Type = Enum(&["xs", "sm", "md", "lg", "xl"]);

pub(crate) const fn p(name: &'static str, ty: crate::Type, doc: &'static str) -> Prop {
    Prop::new(name, ty, doc)
}

pub(crate) const LABEL: Prop = p("label", Text, "Visible label.");
pub(crate) const DESCRIPTION: Prop = p("description", Text, "Help text under the field.");
pub(crate) const REQUIRED: Prop = p(
    "required",
    Bool,
    "Marks the field as one that must be filled. A Form stops its submit while it is empty.",
);
pub(crate) const ERROR: Prop = p(
    "error",
    Text,
    "What is wrong with the value, shown under the field in place of the help text. Null or empty means nothing is wrong.",
);
pub(crate) const MESSAGES: Prop = p(
    "messages",
    Record,
    "Own words for a Form rule, by its prop: {required: \"Tell us your name.\"}.",
);
pub(crate) const OPTIONAL: Prop = p("optional", Bool, "Marks the label (optional).");
pub(crate) const DISABLED: Prop = p("disabled", Bool, "Not interactive.");
pub(crate) const READ_ONLY: Prop = p(
    "readOnly",
    Bool,
    "Shown, selectable and reached by Tab, but not changed and not opened.",
);
pub(crate) const ON_SUCCESS: Prop = p(
    "onSuccess",
    Action,
    "Runs once the press or submit that made a query or call is done and its last request succeeded.",
);
pub(crate) const ON_ERROR: Prop = p(
    "onError",
    Action,
    "Runs when a query or call the press or submit made fails; `event` is the message.",
);
pub(crate) const ON_CHANGE: Prop = p(
    "onChange",
    Action,
    "Runs after the value changes; the new value is `event`.",
);
pub(crate) const ON_SUBMIT: Prop = p(
    "onSubmit",
    Action,
    "Runs when Enter is pressed; the value is `event`.",
);
pub(crate) const ON_HOVER: Prop = p(
    "onHover",
    Action,
    "Runs when the pointer comes over it (`event` is true) and when it leaves (false). Nobody pressed anything, so call and open need a confirm before them.",
);
pub(crate) const ON_FOCUS: Prop = p(
    "onFocus",
    Action,
    "Runs when the field takes the focus; its value is `event`.",
);
pub(crate) const ON_BLUR: Prop = p(
    "onBlur",
    Action,
    "Runs when the field loses the focus; its value is `event`.",
);
pub(crate) const TONE: Prop = p("tone", Tone, "Semantic color.");
pub(crate) const DIR: Prop = p(
    "dir",
    Enum(&["ltr", "rtl"]),
    "Reading direction here and inside; rtl mirrors rows and text. Default: the host's.",
)
.literal();
pub(crate) const PLACEHOLDER: Prop = p("placeholder", Text, "Shown when empty.");

pub const VIEW: Component = Component {
    tag: "View",
    category: C::Layout,
    role: "group",
    children: Children::Any,
    parent: None,
    doc: "The root of every view. Declares the catalog version and starting state.",
    props: &[
        p(
            "version",
            Text,
            "Catalog version this view targets: \"0.1\".",
        )
        .literal(),
        p(
            "title",
            Text,
            "Name of the view for the host and assistive technology.",
        ),
        p(
            "local",
            Record,
            "Starting per-viewer state, not saved: local={{ tab: \"a\" }}.",
        ),
        p(
            "saved",
            Record,
            "Starting per-viewer state the host may keep between visits: saved={{ theme: \"light\" }}. A host that keeps nothing makes it like local.",
        ),
        p(
            "shared",
            Record,
            "Starting shared state, saved with the view and the same for every viewer.",
        ),
        p(
            "onLoad",
            Action,
            "Runs once when the view is first shown. It may set, query, notify and confirm; call and open need a confirm before them.",
        ),
        p(
            "onKey",
            Action,
            "Runs when the reader presses a key while the view has the focus; the key's name is `event`, like \"ctrl+k\", \"escape\" or \"a\". Without keys, every key but one that may type a character (with no modifier, shift, alt, or ctrl and alt) runs it.",
        ),
        p(
            "keys",
            List,
            "The keys onKey listens to, like [\"ctrl+k\", \"escape\", \"?\"]: modifiers ctrl, alt, shift and meta, then a key. A key that may type a character, also with alt or ctrl and alt, does not run onKey while a field that takes typed text has the focus; a focused button does not stop it.",
        ),
        p(
            "actions",
            List,
            "Only in a view written in a conversation: what the view may send back, written out in full, as records {name, label, values: {field: text|number|boolean}}. A press that runs call(name, values) sends one; it becomes the reader's next message, which reads `label`.",
        ),
        DIR,
    ],
    example: "<View version=\"0.1\" local={{ rows: null }} onLoad={query(\"orders\", local.rows)}>...</View>",
};

pub const ROW: Component = Component {
    tag: "Row",
    category: C::Layout,
    role: "group",
    children: Children::Any,
    parent: None,
    doc: "Lays children out left to right (right to left in rtl).",
    props: &[
        p("align", ALIGN, "Cross-axis alignment (default center)."),
        p("justify", JUSTIFY, "Main-axis distribution."),
        p("wrap", Bool, "Wrap onto new lines."),
        ON_HOVER,
        DIR,
    ],
    example: "<Row class=\"gap-2\"><Badge>a</Badge><Badge>b</Badge></Row>",
};

pub const COL: Component = Component {
    tag: "Col",
    category: C::Layout,
    role: "group",
    children: Children::Any,
    parent: None,
    doc: "Lays children out top to bottom.",
    props: &[
        p("align", ALIGN, "Cross-axis alignment (default stretch)."),
        p("justify", JUSTIFY, "Main-axis distribution."),
        ON_HOVER,
        DIR,
    ],
    example: "<Col class=\"gap-3 p-4\">...</Col>",
};

pub const GRID: Component = Component {
    tag: "Grid",
    category: C::Layout,
    role: "group",
    children: Children::Any,
    parent: None,
    doc: "Columns of equal width (or the widths in `tracks`); children fill rows in order. A cell takes more columns with `col-span-N` and more rows with `row-span-N`.",
    props: &[
        p(
            "cols",
            Number,
            "Number of columns, 1 to 6 (default 2). A record such as {{ base: 1, md: 2, lg: 4 }} picks the number by the pane's width (sm, md and lg as in the class prefixes).",
        ),
        p(
            "min",
            Enum(SIZE_STEPS),
            "Least width of a column, as a size step (× 4 px): the grid shows as many of its columns as fit, at least one.",
        ),
        p(
            "tracks",
            Text,
            "Column widths as shares, one word per column from 1fr to 6fr, such as \"1fr 2fr\". Sets the columns: cols, min and spans are ignored.",
        ),
    ],
    example: "<Grid cols={3} class=\"gap-3\">...</Grid>",
};

/// The size steps as words, for props that take one.
pub(crate) const SIZE_STEPS: &[&str] = &[
    "8", "12", "16", "20", "24", "32", "40", "48", "56", "64", "72", "80", "96", "128",
];

/// The shares a `Grid` track may take.
pub const TRACKS: &[&str] = &["1fr", "2fr", "3fr", "4fr", "5fr", "6fr"];

pub const STACK: Component = Component {
    tag: "Stack",
    category: C::Layout,
    role: "group",
    children: Children::Any,
    parent: None,
    doc: "Children drawn over each other. The first sets the height, and the width when it has a `w-N` class (else the stack is as wide as its container); each later one sits over it where its `place-*` class says (default top-start), and the last drawn is on top and takes a press.",
    props: &[],
    example: "<Stack><Image asset=\"cover\" alt=\"Cover\" ratio=\"16/9\" /><Col class=\"place-top-end p-2\"><Badge tone=\"accent\">New</Badge></Col></Stack>",
};

pub const STICKY: Component = Component {
    tag: "Sticky",
    category: C::Layout,
    role: "group",
    children: Children::Any,
    parent: Some("ScrollArea"),
    doc: "The first child of a ScrollArea that stays in place while the rest scrolls, such as a header. One per ScrollArea.",
    props: &[],
    example: "<ScrollArea><Sticky><Text weight=\"semibold\">Name</Text></Sticky>...</ScrollArea>",
};

pub const CARD: Component = Component {
    tag: "Card",
    category: C::Layout,
    role: "group",
    children: Children::Any,
    parent: None,
    doc: "A bordered surface grouping related content.",
    props: &[
        p(
            "title",
            Text,
            "Heading shown at the top; a Title child replaces it.",
        ),
        p("description", Text, "Muted line under the title."),
        ON_HOVER,
        DIR,
    ],
    example: "<Card title=\"Plan\">...</Card>",
};

pub const TITLE: Component = Component {
    tag: "Title",
    category: C::Layout,
    role: "heading",
    children: Children::Inline,
    parent: Some("Card"),
    doc: "The Card's heading with inline tags, in place of its `title`. One per Card.",
    props: &[],
    example: "<Card><Title>Plan <Em>Pro</Em></Title>...</Card>",
};

pub const TABS: Component = Component {
    tag: "Tabs",
    category: C::Layout,
    role: "tablist",
    children: Children::Only(&["Tab"]),
    parent: None,
    doc: "Switches between Tab children. Bind it to remember the selected tab's value.",
    props: &[
        p("bind", Bind("text"), "The selected tab's value."),
        ON_CHANGE,
    ],
    example: "<Tabs bind={local.tab}><Tab label=\"One\">...</Tab><Tab label=\"Two\">...</Tab></Tabs>",
};

pub const TAB: Component = Component {
    tag: "Tab",
    category: C::Layout,
    role: "tabpanel",
    children: Children::Any,
    parent: Some("Tabs"),
    doc: "One page of a Tabs.",
    props: &[
        p("label", Text, "Tab title.").required(),
        p(
            "value",
            Text,
            "Value stored in the Tabs bind (default: the label); give each tab its own.",
        ),
    ],
    example: "<Tab label=\"Summary\">...</Tab>",
};

pub const ACCORDION: Component = Component {
    tag: "Accordion",
    category: C::Layout,
    role: "group",
    children: Children::Only(&["Section"]),
    parent: None,
    doc: "Collapsible Section children.",
    props: &[p("multiple", Bool, "Allow several sections open at once.")],
    example: "<Accordion><Section title=\"What is it?\">...</Section></Accordion>",
};

pub const SECTION: Component = Component {
    tag: "Section",
    category: C::Layout,
    role: "region",
    children: Children::Any,
    parent: Some("Accordion"),
    doc: "One collapsible part of an Accordion.",
    props: &[
        p("title", Text, "Header text.").required(),
        p("open", Bool, "Open at first."),
    ],
    example: "<Section title=\"Details\" open>...</Section>",
};

pub const DIVIDER: Component = Component {
    tag: "Divider",
    category: C::Layout,
    role: "separator",
    children: Children::None,
    parent: None,
    doc: "A thin line between content.",
    props: &[p("vertical", Bool, "Vertical line inside a Row.")],
    example: "<Divider />",
};

pub const SPACER: Component = Component {
    tag: "Spacer",
    category: C::Layout,
    role: "none",
    children: Children::None,
    parent: None,
    doc: "Takes up the remaining space in a Row or Col.",
    props: &[],
    example: "<Row><Text>Left</Text><Spacer /><Text>Right</Text></Row>",
};

pub const SCROLL_AREA: Component = Component {
    tag: "ScrollArea",
    category: C::Layout,
    role: "region",
    children: Children::Any,
    parent: None,
    doc: "Scrolls its content within a fixed height. With a `max-h-N` class and no `height` it grows with its content up to that height, then scrolls. A first child `Sticky` stays in place.",
    props: &[
        p("height", HEIGHT, "Height token (default md)."),
        p(
            "direction",
            Enum(&["vertical", "horizontal", "both"]),
            "Which way the content scrolls (default vertical). Sideways, the content keeps its own width, and with no `height` the area is as tall as its content.",
        ),
    ],
    example: "<ScrollArea height=\"sm\">...</ScrollArea>",
};

pub const HEADING: Component = Component {
    tag: "Heading",
    category: C::Text,
    role: "heading",
    children: Children::Inline,
    parent: None,
    doc: "A title.",
    props: &[
        p(
            "level",
            Number,
            "1 (largest) to 4. Default 2. A computed level outside them draws at the nearest.",
        ),
        p("lines", Number, "Cut after this many lines (1 to 10)."),
    ],
    example: "<Heading level={1}>Budget</Heading>",
};

pub const TEXT: Component = Component {
    tag: "Text",
    category: C::Text,
    role: "paragraph",
    children: Children::Inline,
    parent: None,
    doc: "Body text. Mix literal text, {expressions} and inline tags (Strong, Em, Underline, Strike, Mono, Link).",
    props: &[
        p(
            "tone",
            Enum(&["default", "muted", "accent", "success", "warning", "danger"]),
            "Text color.",
        ),
        p(
            "size",
            Enum(&["xs", "sm", "base", "lg", "xl"]),
            "Text size.",
        ),
        p(
            "weight",
            Enum(&["normal", "medium", "semibold", "bold"]),
            "Text weight.",
        ),
        p("lines", Number, "Cut after this many lines (1 to 10)."),
        p(
            "expandable",
            Bool,
            "With lines: a link under cut text shows all of it.",
        ),
        p("more", Text, "Words of that link (default \"Show more\")."),
        p("less", Text, "Its words when open (default \"Show less\")."),
    ],
    example: "<Text tone=\"muted\">Total: <Strong>{currency(local.total)}</Strong></Text>",
};

pub const MARKDOWN: Component = Component {
    tag: "Markdown",
    category: C::Text,
    role: "document",
    children: Children::Text,
    parent: None,
    doc: "Markdown text: headings, emphasis, lists, quotes, code blocks (drawn as Code), tables, links (the host opens them) and pictures by asset name, ![alt](name), which the host provides as for Image. HTML in it is shown as text.",
    props: &[],
    example: "<Markdown>**Bold** and a list:\n- one\n- two</Markdown>",
};

pub const CODE: Component = Component {
    tag: "Code",
    category: C::Text,
    role: "code",
    children: Children::Text,
    parent: None,
    doc: "A block of monospaced code, colored by its language, with a copy button (the host allows the copy) and a switch to wrap long lines; otherwise they scroll sideways. Its content is literal: braces and tags inside are text.",
    props: &[
        p(
            "lang",
            Text,
            "Language name, such as rust, python or json; colors the code. Unknown or missing: plain text.",
        ),
        p("lineNumbers", Bool, "Number the lines."),
        p("wrap", Bool, "Start with long lines wrapped."),
    ],
    example: "<Code lang=\"rust\" lineNumbers>fn main() {}</Code>",
};

pub const BADGE: Component = Component {
    tag: "Badge",
    category: C::Text,
    role: "status",
    children: Children::Styled,
    parent: None,
    doc: "A small label on one line. With onRemove it is a removable tag with a close button.",
    props: &[
        TONE,
        p(
            "variant",
            Enum(&["solid", "outline"]),
            "Filled (default) or outlined.",
        ),
        p("icon", Icon, "Leading icon."),
        p(
            "dot",
            Bool,
            "A dot in the tone before the text, instead of an icon: for a status.",
        ),
        p(
            "onRemove",
            Action,
            "Shows a close button that runs these; `event` is the badge's text.",
        ),
    ],
    example: "<Badge tone=\"success\" dot>Paid</Badge>",
};

pub const KBD: Component = Component {
    tag: "Kbd",
    category: C::Text,
    role: "none",
    children: Children::Text,
    parent: None,
    doc: "A keyboard shortcut: keys joined by - or +, keystrokes of a sequence by a space.",
    props: &[],
    example: "<Kbd>cmd-k</Kbd>",
};
