// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table and its columns.

use super::layout_text::p;
use crate::{Category as C, Children, Component, Type::*};

const FORMAT: crate::Type = Enum(&["number", "currency", "percent", "date"]);
const ALIGN: crate::Type = Enum(&["left", "right"]);

pub const TABLE: Component = Component {
    tag: "Table",
    category: C::Display,
    role: "table",
    children: Children::Only(&["Column"]),
    parent: None,
    doc: "Rows of records in columns. Column children set the columns and may draw components in their cells; without them, `columns` does. A reader sorts by clicking a sortable header (up, down, then back to the order of `rows`) and steps through pages when `pageSize` is set.",
    props: &[
        p("rows", List, "List of records.").required(),
        p(
            "columns",
            List,
            "Field names, or records {key, label, format: number|currency|percent|date, align: left|right, sortable}. Default: the first row's fields, in name order. Ignored when the table has Column children.",
        ),
        p(
            "sortable",
            Bool,
            "Every column sorts when its header is clicked (a column's own `sortable` wins).",
        ),
        p(
            "sort",
            Text,
            "The sort when first shown: a column key, \"-key\" for largest first.",
        ),
        p(
            "pageSize",
            Number,
            "Rows on a page; the table then shows the range and buttons for the previous and next page.",
        ),
        p(
            "onRowClick",
            Action,
            "Actions to run when a row is clicked; `row` and `index` (its position in `rows`) are in scope, and `event` is the row.",
        ),
        p(
            "as",
            Text,
            "The name of the row in Column cells and onRowClick (default row).",
        ),
        p(
            "index",
            Text,
            "The name of the row's position in `rows` (default index).",
        ),
        p(
            "key",
            Any,
            "An expression naming each row, so the state of components in its cells follows it when rows are added or removed (default: its position; a blank key counts as none, and a repeated one is told apart by its count).",
        ),
        p("empty", Text, "Shown when there are no rows."),
    ],
    example: "<Table rows={shared.orders} sortable pageSize=\"10\" columns={[{key: \"name\", label: \"Item\"}, {key: \"price\", format: \"currency\", align: \"right\"}]} />",
};

pub const COLUMN: Component = Component {
    tag: "Column",
    category: C::Display,
    role: "columnheader",
    children: Children::Any,
    parent: Some("Table"),
    doc: "One column of a Table. With children, they are drawn in each of its cells with the row in scope; without, the cell is the row's `key` field. Text and inline tags alone are one paragraph per cell. Its own props are read once for the table, so the row is not in scope in them.",
    props: &[
        p("key", Text, "The field shown and sorted by."),
        p("label", Text, "Header text (default: the key)."),
        p("format", FORMAT, "How the field is written."),
        p("align", ALIGN, "Alignment of the cells (default left)."),
        p(
            "sortable",
            Bool,
            "Sort by `key` when the header is clicked.",
        ),
    ],
    example: "<Column label=\"Done\"><Checkbox bind={row.done} /></Column>",
};
