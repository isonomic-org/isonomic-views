// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table and its columns.

use super::layout_text::{HEIGHT, p};
use crate::{Category as C, Children, Component, Type::*};

const FORMAT: crate::Type = Enum(&["number", "currency", "percent", "date"]);
const ALIGN: crate::Type = Enum(&["left", "right"]);
const TOTAL: crate::Type = Enum(&["sum", "avg", "min", "max", "count"]);

pub const TABLE: Component = Component {
    tag: "Table",
    category: C::Display,
    role: "table",
    children: Children::Only(&["Column"]),
    parent: None,
    doc: "Rows of records in columns. Column children set the columns and may draw components in their cells; without them, `columns` does. A reader sorts by clicking a sortable header (up, down, then back to the order of `rows`) and steps through pages when `pageSize` is set. With onRowClick, the rows take the keyboard focus: Up, Down, Home and End move, Enter runs it. Cells cut long text to one line; columns keep a least width, and a table wider than its box scrolls sideways.",
    props: &[
        p("rows", List, "List of records.").required(),
        p(
            "columns",
            List,
            "Field names, or records {key, label, format: number|currency|percent|date, currency (an ISO 4217 code), align: left|right, sortable, total}. Default: the first row's fields, in name order. Ignored when the table has Column children.",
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
        p(
            "filter",
            Text,
            "Keeps the rows where a shown cell contains this text, ignoring case and outer spaces; sort and pages apply after it.",
        ),
        p(
            "height",
            HEIGHT,
            "The rows grow to this height, then scroll under a header that stays.",
        ),
        p(
            "empty",
            Text,
            "Shown when there are no rows, or none match the filter.",
        ),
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
        p(
            "key",
            Text,
            "The field shown and sorted by; dots follow a path.",
        ),
        p("label", Text, "Header text (default: the key)."),
        p("format", FORMAT, "How the field is written."),
        p(
            "currency",
            Text,
            "The ISO 4217 code a currency column writes money in, with its decimals (default USD).",
        ),
        p("align", ALIGN, "Alignment of the cells (default left)."),
        p(
            "sortable",
            Bool,
            "Sort by `key` when the header is clicked.",
        ),
        p(
            "total",
            TOTAL,
            "A last row with this total of the filtered rows, in the column's format; numbers only, count counts cells with a value.",
        ),
    ],
    example: "<Column label=\"Done\"><Checkbox bind={row.done} /></Column>",
};
