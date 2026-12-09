// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for a table's default columns and for the `percent` and `date` column formats at
//! their edges. Each cell is selectable text, so the text a reader selects is what these read.

mod cell_support;

mod runner;

use cell_support::{Shown, view};

fn table(rows: &str, columns: &str) -> Shown {
    let cols = if columns.is_empty() {
        String::new()
    } else {
        format!(" columns={{{columns}}}")
    };
    Shown::new(&view("", &format!("<Table rows={{{rows}}}{cols} />")))
}

/// Given no `columns`, when the first row is a record written in any order, then the columns
/// are its fields in name order, headed by the field names, and cells are shown as they are.
fn default_columns_are_the_first_row_s_fields_in_name_order() {
    let mut s = table(r#"[{name: "Ada", age: 36.5, role: "Lead"}]"#, "");
    assert_eq!(s.lines(), ["age", "name", "role", "36.5", "Ada", "Lead"]);
}

/// Given no `columns` and a first row that is not a record, when later rows are records, then
/// there are no columns, so no header and no cell is drawn.
fn default_columns_need_a_record_first() {
    for first in ["7", "null", r#""text""#] {
        let mut s = table(&format!(r#"[{first}, {{a: 1}}]"#), "");
        assert_eq!(s.text(), "", "first row {first}");
    }
}

/// Given no `columns` and the same two rows in either order, each with another field, when
/// drawn, then the columns are the fields of whichever row comes first, and the other row's
/// cell under them is blank, so it selects nothing.
fn default_columns_follow_the_first_row() {
    let mut a = table(r#"[{x: 1}, {y: 2}]"#, "");
    let mut b = table(r#"[{y: 2}, {x: 1}]"#, "");
    assert_eq!(a.lines(), ["x", "1"]);
    assert_eq!(b.lines(), ["y", "2"]);
}

/// Given a `percent` column holding 1.5, 12345, -0.05, -0.001 and 0.004, when drawn, then each
/// is the fraction times 100, rounded to a whole percent, grouped, and zero has no minus.
fn the_percent_format_rounds_groups_and_drops_a_minus_on_zero() {
    let mut s = table(
        "[{r: 1.5}, {r: 12345}, {r: -0.05}, {r: -0.001}, {r: 0.004}, {r: 0.285}]",
        r#"[{key: "r", format: "percent"}]"#,
    );
    assert_eq!(
        s.lines(),
        ["r", "150%", "1,234,500%", "-5%", "0%", "0%", "29%"]
    );
}

/// Given a `percent` column holding the text "25%", when drawn, then the text is shown as it
/// is: only numbers are scaled.
fn the_percent_format_leaves_percent_text_as_written() {
    let mut s = table(r#"[{r: "25%"}]"#, r#"[{key: "r", format: "percent"}]"#);
    assert_eq!(s.lines(), ["r", "25%"]);
}

/// Given a `date` column holding an ISO text with a time, a day that does not exist, a text in
/// another order and a null, when drawn, then the time is dropped and the written day is
/// kept, the other texts are shown as written and the null is blank.
fn the_date_format_keeps_the_written_day_and_leaves_other_text() {
    let mut s = table(
        r#"[{d: "2026-03-01T22:30:00Z"}, {d: "2026-02-30"}, {d: "03/01/2026"}, {d: null}, {d: "2024-02-29"}]"#,
        r#"[{key: "d", format: "date"}]"#,
    );
    assert_eq!(
        s.lines(),
        [
            "d",
            "Mar 1, 2026",
            "2026-02-30",
            "03/01/2026",
            "Feb 29, 2024"
        ]
    );
}

/// Given a `date` column whose cells come from `addDays(date(...))`, when drawn, then each is a
/// date value shown in the same form as an ISO text.
fn the_date_format_reads_computed_dates() {
    let mut s = Shown::new(&view(
        "",
        r#"<Table rows={[{d: addDays(date("2026-12-30"), 3)}]} columns={[{key: "d", format: "date"}]} />"#,
    ));
    assert_eq!(s.lines(), ["d", "Jan 2, 2027"]);
}

fn main() {
    runner::run(
        "table_formats",
        &[
            (
                "default_columns_are_the_first_row_s_fields_in_name_order",
                default_columns_are_the_first_row_s_fields_in_name_order,
            ),
            (
                "default_columns_need_a_record_first",
                default_columns_need_a_record_first,
            ),
            (
                "default_columns_follow_the_first_row",
                default_columns_follow_the_first_row,
            ),
            (
                "the_percent_format_rounds_groups_and_drops_a_minus_on_zero",
                the_percent_format_rounds_groups_and_drops_a_minus_on_zero,
            ),
            (
                "the_percent_format_leaves_percent_text_as_written",
                the_percent_format_leaves_percent_text_as_written,
            ),
            (
                "the_date_format_keeps_the_written_day_and_leaves_other_text",
                the_date_format_keeps_the_written_day_and_leaves_other_text,
            ),
            (
                "the_date_format_reads_computed_dates",
                the_date_format_reads_computed_dates,
            ),
        ],
    );
}
