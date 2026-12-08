// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Input, display and control components.

use super::layout_text::{
    DESCRIPTION, DISABLED, ERROR, HEIGHT, LABEL, ON_BLUR, ON_CHANGE, ON_FOCUS, ON_HOVER, ON_SUBMIT,
    PLACEHOLDER, REQUIRED, SIZE3, TONE, p,
};
use crate::{Category as C, Children, Component, Prop, Type::*};

pub const BUTTON: Component = Component {
    tag: "Button",
    category: C::Input,
    role: "button",
    children: Children::Text,
    parent: None,
    doc: "A button. Its text is the label.",
    props: &[
        p(
            "variant",
            Enum(&["primary", "secondary", "outline", "ghost", "danger"]),
            "Look (default secondary).",
        ),
        p("size", SIZE3, "Size."),
        p("icon", Icon, "Leading icon."),
        p(
            "type",
            Enum(&["button", "submit", "reset"]),
            "Inside a Form: submit or reset it after onClick (default button).",
        ),
        DISABLED,
        p("onClick", Action, "Actions to run."),
        ON_HOVER,
    ],
    example: "<Button variant=\"primary\" onClick={set(local.n, local.n + 1)}>Add</Button>",
};

const MIN_LENGTH: Prop = p(
    "minLength",
    Number,
    "Fewest characters a Form accepts here.",
);
const MAX_LENGTH: Prop = p("maxLength", Number, "Most characters a Form accepts here.");
const MUST_BE_ON: Prop = p(
    "required",
    Bool,
    "Must be on before a Form submits; a mark follows the label.",
);

pub const TEXT_FIELD: Component = Component {
    tag: "TextField",
    category: C::Input,
    role: "textbox",
    children: Children::None,
    parent: None,
    doc: "One line of text input.",
    props: &[
        p("bind", Bind("text"), "Where the text is stored."),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        PLACEHOLDER,
        p(
            "type",
            Enum(&["text", "password", "email", "search"]),
            "Kind of text (default text). A password is hidden, with a button that shows it; search leads with an icon and clears with Escape.",
        ),
        MIN_LENGTH,
        MAX_LENGTH,
        DISABLED,
        ON_CHANGE,
        ON_SUBMIT,
        ON_FOCUS,
        ON_BLUR,
    ],
    example: "<TextField bind={local.q} placeholder=\"Search\" onSubmit={query(\"search\", {q: local.q}, local.rows)} />",
};

pub const TEXT_AREA: Component = Component {
    tag: "TextArea",
    category: C::Input,
    role: "textbox",
    children: Children::None,
    parent: None,
    doc: "Multi-line text input.",
    props: &[
        p("bind", Bind("text"), "Where the text is stored."),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        PLACEHOLDER,
        p("rows", Number, "Visible lines (default 3)."),
        MIN_LENGTH,
        MAX_LENGTH,
        DISABLED,
        ON_CHANGE,
        p(
            "onSubmit",
            Action,
            "Runs on Ctrl+Enter or Cmd+Enter (plain Enter adds a line); the text is `event`.",
        ),
        ON_FOCUS,
        ON_BLUR,
    ],
    example: "<TextArea bind={shared.notes} rows={4} />",
};

pub const NUMBER_INPUT: Component = Component {
    tag: "NumberInput",
    category: C::Input,
    role: "spinbutton",
    children: Children::None,
    parent: None,
    doc: "A number field with step buttons.",
    props: &[
        p("bind", Bind("number"), "Where the number is stored."),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        p("min", Number, "Smallest value; a Form checks it too."),
        p("max", Number, "Largest value; a Form checks it too."),
        p("step", Number, "Step for the buttons (default 1)."),
        p("prefix", Text, "Text before the number, like $."),
        p("suffix", Text, "Text after the number, like %."),
        DISABLED,
        ON_CHANGE,
        ON_SUBMIT,
        ON_FOCUS,
        ON_BLUR,
    ],
    example: "<NumberInput bind={shared.price} min={0} prefix=\"$\" />",
};

pub const CHECKBOX: Component = Component {
    tag: "Checkbox",
    category: C::Input,
    role: "checkbox",
    children: Children::None,
    parent: None,
    doc: "A checkbox with a label.",
    props: &[
        p(
            "bind",
            Bind("boolean"),
            "Where the checked state is stored.",
        ),
        LABEL,
        DESCRIPTION,
        MUST_BE_ON,
        ERROR,
        DISABLED,
        ON_CHANGE,
    ],
    example: "<Checkbox bind={item.done} label={item.title} />",
};

pub const SWITCH: Component = Component {
    tag: "Switch",
    category: C::Input,
    role: "switch",
    children: Children::None,
    parent: None,
    doc: "An on/off switch with a label.",
    props: &[
        p("bind", Bind("boolean"), "Where the state is stored."),
        LABEL,
        DESCRIPTION,
        MUST_BE_ON,
        ERROR,
        DISABLED,
        ON_CHANGE,
    ],
    example: "<Switch bind={local.yearly} label=\"Bill yearly\" />",
};

pub const SLIDER: Component = Component {
    tag: "Slider",
    category: C::Input,
    role: "slider",
    children: Children::None,
    parent: None,
    doc: "Drag to pick a number in a range.",
    props: &[
        p("bind", Bind("number"), "Where the number is stored."),
        LABEL,
        DESCRIPTION,
        p("min", Number, "Lowest value (default 0)."),
        p("max", Number, "Highest value (default 100)."),
        p("step", Number, "Step (default 1)."),
        DISABLED,
        ON_CHANGE,
    ],
    example: "<Slider bind={shared.seats} min={1} max={500} />",
};

pub const SELECT: Component = Component {
    tag: "Select",
    category: C::Input,
    role: "combobox",
    children: Children::None,
    parent: None,
    doc: "Pick one option from a dropdown, or several with `multiple`.",
    props: &[
        p(
            "bind",
            Bind("text, or a list with multiple"),
            "Where the chosen value is stored; with `multiple`, the list of chosen values.",
        ),
        p("options", List, "Texts, or records {label, value}.").required(),
        p(
            "multiple",
            Bool,
            "Pick several: the list stays open and each option is ticked or cleared.",
        ),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        PLACEHOLDER,
        DISABLED,
        ON_CHANGE,
    ],
    example: "<Select bind={local.plan} options={[\"Free\", \"Pro\"]} />",
};

pub const SEGMENTED_CONTROL: Component = Component {
    tag: "SegmentedControl",
    category: C::Input,
    role: "radiogroup",
    children: Children::None,
    parent: None,
    doc: "A row of mutually exclusive buttons.",
    props: &[
        p("bind", Bind("text"), "Where the chosen value is stored."),
        p("options", List, "Texts, or records {label, value}.").required(),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        DISABLED,
        ON_CHANGE,
    ],
    example: "<SegmentedControl bind={local.period} options={[\"Month\", \"Year\"]} />",
};

pub const DATE_PICKER: Component = Component {
    tag: "DatePicker",
    category: C::Input,
    role: "combobox",
    children: Children::None,
    parent: None,
    doc: "Pick a calendar date. Stores a date value; with `range`, a first and a last day; with `time`, a day and a time of day as text.",
    props: &[
        p(
            "bind",
            Bind("date, or a record with range"),
            "Where the date is stored; with `range`, the record {start, end} of two dates, or null while none is picked; with `time`, text like \"2027-03-14T09:30\".",
        ),
        p(
            "time",
            Bool,
            "Pick a time of day with the day: the calendar stays open and has a field for the time. Stores text like \"2027-03-14T09:30\", so two of them compare with < and >. Not with `range`.",
        ),
        p(
            "hours",
            Enum(&["24", "12"]),
            "With `time`: show a 24-hour clock (default) or a 12-hour clock with AM and PM. The stored text is the same.",
        ),
        p(
            "range",
            Bool,
            "Pick a first and a last day: two presses in the calendar, shown over two months.",
        ),
        p(
            "min",
            Date,
            "The earliest day that can be picked; earlier days are greyed out. With `time` it may carry a time (\"2027-03-14T09:00\"), which a Form checks.",
        ),
        p(
            "max",
            Date,
            "The latest day that can be picked; later days are greyed out. With `time` it may carry a time, which a Form checks.",
        ),
        LABEL,
        DESCRIPTION,
        REQUIRED,
        ERROR,
        PLACEHOLDER,
        DISABLED,
        ON_CHANGE,
    ],
    example: "<DatePicker bind={shared.due} />",
};

pub const STAT: Component = Component {
    tag: "Stat",
    category: C::Display,
    role: "group",
    children: Children::None,
    parent: None,
    doc: "A headline number with a label.",
    props: &[
        p("label", Text, "What the number is.").required(),
        p("value", Any, "The number or text shown large.").required(),
        p("delta", Text, "Change, like +4%."),
        p("caption", Text, "Small note under the value."),
        TONE,
    ],
    example: "<Stat label=\"Revenue\" value={currency(data.sales.total)} delta=\"+4%\" tone=\"success\" />",
};

pub const TABLE: Component = Component {
    tag: "Table",
    category: C::Display,
    role: "table",
    children: Children::None,
    parent: None,
    doc: "Rows of records in columns.",
    props: &[
        p("rows", List, "List of records.").required(),
        p(
            "columns",
            List,
            "Field names, or records {key, label, format: number|currency|percent|date, align: left|right}. Default: the first row's fields.",
        ),
        p("empty", Text, "Shown when there are no rows."),
    ],
    example: "<Table rows={shared.orders} columns={[{key: \"name\", label: \"Item\"}, {key: \"price\", format: \"currency\", align: \"right\"}]} />",
};

pub const LIST: Component = Component {
    tag: "List",
    category: C::Display,
    role: "list",
    children: Children::None,
    parent: None,
    doc: "A simple list of items.",
    props: &[
        p(
            "items",
            List,
            "Texts, or records {title, description, badge, icon}.",
        )
        .required(),
        p("ordered", Bool, "Number the items."),
        p("empty", Text, "Shown when there are no items."),
    ],
    example: "<List items={[\"Bread\", \"Milk\"]} />",
};

pub const PROGRESS: Component = Component {
    tag: "Progress",
    category: C::Display,
    role: "progressbar",
    children: Children::None,
    parent: None,
    doc: "A bar filled to a percentage.",
    props: &[p("value", Number, "0 to 100.").required(), LABEL, TONE],
    example: "<Progress value={local.done / local.total * 100} label=\"Done\" />",
};

pub const CHART: Component = Component {
    tag: "Chart",
    category: C::Display,
    role: "img",
    children: Children::None,
    parent: None,
    doc: "A bar, line, area or pie chart of a list of records.",
    props: &[
        p("type", Enum(&["bar", "line", "area", "pie"]), "Chart type.").required(),
        p("data", List, "List of records.").required(),
        p("x", Text, "Field for categories or labels.").required(),
        p("y", Text, "Field for values.").required(),
        p("color", Color, "Series color (default chart-1)."),
        p("height", HEIGHT, "Height token (default md)."),
        LABEL,
    ],
    example: "<Chart type=\"bar\" data={data.sales.months} x=\"month\" y=\"revenue\" />",
};

pub const ICON: Component = Component {
    tag: "Icon",
    category: C::Display,
    role: "img",
    children: Children::None,
    parent: None,
    doc: "An icon from the icon set.",
    props: &[
        p("name", Icon, "Icon name.").required(),
        p("size", SIZE3, "Size."),
        p("color", Color, "Palette color."),
        TONE,
        LABEL,
    ],
    example: "<Icon name=\"star\" tone=\"warning\" />",
};

pub const AVATAR: Component = Component {
    tag: "Avatar",
    category: C::Display,
    role: "img",
    children: Children::None,
    parent: None,
    doc: "A person's initials, or an image the host provides.",
    props: &[
        p("name", Text, "Full name; initials are shown.").required(),
        p(
            "asset",
            Asset,
            "Image the host knows by this name. Never a URL. Initials show without it.",
        ),
        p("size", SIZE3, "Size."),
    ],
    example: "<Avatar name=\"Ada Lovelace\" />",
};

pub const IMAGE: Component = Component {
    tag: "Image",
    category: C::Display,
    role: "img",
    children: Children::None,
    parent: None,
    doc: "A picture the host provides by name. A view cannot name a URL or a file. When the \
          host does not provide it, a placeholder shows the alt text.",
    props: &[
        p(
            "asset",
            Asset,
            "Image the host knows by this name. Never a URL.",
        )
        .required(),
        p(
            "alt",
            Text,
            "What the picture shows, for people who cannot see it.",
        )
        .required(),
        p(
            "fit",
            Enum(&["cover", "contain", "fill"]),
            "How the picture fills its box (default cover).",
        ),
        p(
            "ratio",
            Enum(RATIOS),
            "Width to height of the box. Without it the picture keeps its own proportions.",
        ),
        p("height", HEIGHT, "Height token, instead of a ratio."),
        p(
            "rounded",
            Enum(&["none", "md", "lg", "full"]),
            "Corner rounding (default md).",
        ),
        p("caption", Text, "A short line under the picture."),
    ],
    example: "<Image asset=\"cover\" alt=\"A lighthouse at dusk\" ratio=\"16/9\" />",
};

/// The box proportions an Image may ask for, width to height.
pub const RATIOS: &[&str] = &["1/1", "4/3", "3/2", "16/9", "21/9", "3/4", "2/3", "9/16"];

pub const CALLOUT: Component = Component {
    tag: "Callout",
    category: C::Display,
    role: "note",
    children: Children::Text,
    parent: None,
    doc: "A highlighted message.",
    props: &[
        TONE,
        p("title", Text, "Bold first line."),
        p("icon", Icon, "Overrides the tone's icon."),
    ],
    example: "<Callout tone=\"warning\" title=\"Heads up\">Prices change in May.</Callout>",
};

pub const SLOT: Component = Component {
    tag: "Slot",
    category: C::Display,
    role: "group",
    children: Children::None,
    parent: None,
    doc: "Content the host draws and edits itself, such as rich text. Shown only when the host \
          grants it; otherwise a notice takes its place.",
    props: &[
        p(
            "name",
            Asset,
            "What the host knows this content by. Never a URL.",
        )
        .required()
        .literal(),
        p(
            "height",
            HEIGHT,
            "Space to keep while the host has nothing to show (default sm).",
        ),
        p("label", Text, "Accessible name of the content."),
    ],
    example: "<Slot name=\"notes\" label=\"Meeting notes\" />",
};

pub const TOOLTIP: Component = Component {
    tag: "Tooltip",
    category: C::Display,
    role: "tooltip",
    children: Children::Any,
    parent: None,
    doc: "Shows text when the pointer rests on its child.",
    props: &[p("text", Text, "Tooltip text.").required()],
    example: "<Tooltip text=\"Billed yearly\"><Badge>Annual</Badge></Tooltip>",
};

pub const SKELETON: Component = Component {
    tag: "Skeleton",
    category: C::Display,
    role: "status",
    children: Children::None,
    parent: None,
    doc: "A placeholder shimmer while something loads.",
    props: &[
        p("lines", Number, "Number of text lines (default 3)."),
        p(
            "height",
            HEIGHT,
            "Draw one block of this height instead of lines.",
        ),
    ],
    example: "<Skeleton lines={2} />",
};

pub const SPINNER: Component = Component {
    tag: "Spinner",
    category: C::Display,
    role: "status",
    children: Children::None,
    parent: None,
    doc: "An activity indicator.",
    props: &[p("size", SIZE3, "Size."), LABEL],
    example: "<Spinner label=\"Loading\" />",
};

pub const IF: Component = Component {
    tag: "If",
    category: C::Control,
    role: "none",
    children: Children::Any,
    parent: None,
    doc: "Shows its children only when `when` is true.",
    props: &[p("when", Any, "Condition.").required()],
    example: "<If when={shared.seats > 100}><Callout>Volume pricing applies.</Callout></If>",
};

pub const FOR: Component = Component {
    tag: "For",
    category: C::Control,
    role: "none",
    children: Children::Any,
    parent: None,
    doc: "Repeats its children for each item of a list. Inside, the item is `item` (or the `as` name) and its position is `index`.",
    props: &[
        p("each", List, "The list.").required(),
        p("as", Text, "Name for the item (default item).").literal(),
        p("index", Text, "Name for the position (default index).").literal(),
    ],
    example: "<For each={shared.todos} as=\"t\"><Checkbox bind={t.done} label={t.title} /></For>",
};
