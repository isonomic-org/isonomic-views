// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Numbers drawn: `Stat`, `Progress`, `ProgressRing` and `Chart`.

use super::layout_text::{HEIGHT, LABEL, SIZE3, TONE, p};
use crate::{Category as C, Children, Component, Type::*};
use views_runtime::FORMATS;

pub const STAT: Component = Component {
    tag: "Stat",
    category: C::Display,
    role: "group",
    children: Children::Only(&["Chart", "Label"]),
    parent: None,
    doc: "A headline number with a label. A null value shows a dash. A `Chart type=\"sparkline\"` \
          inside draws under the value.",
    props: &[
        p(
            "label",
            Text,
            "What the number is; needed unless a Label child replaces it.",
        ),
        p(
            "value",
            Any,
            "The number or text shown large; null shows a dash.",
        )
        .required(),
        p(
            "delta",
            Any,
            "Change: a text like +4%, or a number that gets a sign, an arrow up or down and \
             the success or danger tone.",
        ),
        p("deltaFormat", Enum(FORMATS), "Format of a number delta."),
        p(
            "deltaTone",
            Tone,
            "Tone of the delta, instead of the one its sign picks.",
        ),
        p("caption", Text, "Small note under the value."),
        TONE,
    ],
    example: "<Stat label=\"Revenue\" value={currency(data.sales.total)} delta={0.04} deltaFormat=\"percent\" />",
};

pub const LABEL_PART: Component = Component {
    tag: "Label",
    category: C::Display,
    role: "none",
    children: Children::Styled,
    parent: Some("Stat"),
    doc: "The Stat's label with inline tags, in place of its `label`. One per Stat.",
    props: &[],
    example: "<Stat value={data.sales.total}><Label>Revenue <Em>net</Em></Label></Stat>",
};

pub const PROGRESS: Component = Component {
    tag: "Progress",
    category: C::Display,
    role: "progressbar",
    children: Children::None,
    parent: None,
    doc: "A bar filled to a percentage; a null value is still unknown and moves.",
    props: &[
        p("value", Number, "0 to 100; null while unknown.").required(),
        LABEL,
        TONE,
    ],
    example: "<Progress value={local.done / local.total * 100} label=\"Done\" />",
};

pub const PROGRESS_RING: Component = Component {
    tag: "ProgressRing",
    category: C::Display,
    role: "progressbar",
    children: Children::Any,
    parent: None,
    doc: "A ring filled to a percentage, with what it holds in its middle; null is an empty \
          ring.",
    props: &[
        p("value", Number, "0 to 100.").required(),
        p("label", Text, "What it measures, read out with the value."),
        p("size", SIZE3, "Size (default md)."),
        TONE,
    ],
    example: "<ProgressRing value={40} label=\"Done\"><Text>40%</Text></ProgressRing>",
};

pub const CHART: Component = Component {
    tag: "Chart",
    category: C::Display,
    role: "img",
    children: Children::None,
    parent: None,
    doc: "A bar, line, area, pie, donut, scatter, radar, radial, heat map or funnel chart \
          of a list of records, with one series or several; or a sparkline, a small line \
          with no axes for a `Stat` or a table cell. A heat map's rows are its records and \
          its columns its series.",
    props: &[
        p(
            "type",
            Enum(&[
                "bar",
                "line",
                "area",
                "pie",
                "donut",
                "scatter",
                "sparkline",
                "radar",
                "radial",
                "heatmap",
                "funnel",
            ]),
            "Chart type.",
        )
        .required(),
        p("data", List, "List of records.").required(),
        p(
            "x",
            Text,
            "Field for categories or labels; a number field for scatter.",
        )
        .required(),
        p(
            "y",
            Any,
            "Field for values, or a list of fields or {key, label, color} records for \
             several series.",
        )
        .required(),
        p(
            "color",
            Color,
            "Color of a single series (default chart-1). A series' own color and an entry of `colors` win over it.",
        ),
        p(
            "colors",
            List,
            "Palette colors of the series in order, like [\"chart-2\", \"chart-4\"]. With one series, its first entry wins over `color`.",
        ),
        p(
            "format",
            Enum(FORMATS),
            "How values show on the axis and under the pointer.",
        ),
        p("xFormat", Enum(FORMATS), "How the x labels show."),
        p(
            "size",
            Text,
            "Field that scales each dot's area in a scatter chart.",
        ),
        p("stacked", Bool, "Stack the series of a bar or area chart."),
        p(
            "horizontal",
            Bool,
            "Draw a bar chart's bars across, from the left, with the categories down the side.",
        ),
        p("xTitle", Text, "Title of the category or x axis."),
        p(
            "yTitle",
            Text,
            "Title of the value axis; a heat map's is beside its color scale.",
        ),
        p(
            "legend",
            Bool,
            "Show the legend (default: with several series).",
        ),
        p(
            "height",
            HEIGHT,
            "Height token (default md; a sparkline is small).",
        ),
        LABEL,
    ],
    example: "<Chart type=\"bar\" data={data.sales.months} x=\"month\" y=\"revenue\" />",
};
