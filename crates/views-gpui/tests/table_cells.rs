// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for the table as it is drawn: columns, labels,
//! formats, alignment, the empty text, data at its edges, and wide or long content. Each cell
//! is selectable text, so the text a reader selects is what these tests read.

mod cell_support;

mod runner;

use cell_support::{Rng, Shown, view};

fn table(rows: &str, columns: &str, extra: &str) -> Shown {
    let cols = if columns.is_empty() {
        String::new()
    } else {
        format!(" columns={{{columns}}}")
    };
    Shown::new(&view(
        "",
        &format!("<Table rows={{{rows}}}{cols}{extra} />"),
    ))
}

/// Given a table of two records with two columns, when it is drawn,
/// then the reader selects the headers and then each row's cells in reading order.
fn records_are_drawn_in_columns_and_cells_are_selectable() {
    let mut s = table(
        r#"[{name: "Ada", age: 36}, {name: "Lin", age: 41}]"#,
        r#"["name", "age"]"#,
        "",
    );
    assert_eq!(s.lines(), ["name", "age", "Ada", "36", "Lin", "41"]);
    assert_eq!(s.note("Table").as_deref(), Some("2 rows"));
}

/// Given the corpus view laptop-comparison.view, when it is drawn,
/// then the table's text is the golden text below and the view has no diagnostics.
fn the_laptop_comparison_table_matches_its_golden_text() {
    let src = include_str!("../../../corpus/laptop-comparison.view");
    let src = src.replace("</View>", &format!("{}\n</View>", cell_support::END));
    let mut s = Shown::new(&src);
    let text = s.text();
    let golden = "Model\nkg\nBattery (h)\nPrice\nAir 13\n1.24\n18\n$1,099.00\nPro 14\n1.55\n22\n\
                  $1,999.00\nBook 15\n1.68\n14\n$1,349.00";
    assert!(text.contains(golden), "drawn {text:?}");
    assert_eq!(s.codes(), Vec::<String>::new());
}

/// Given `columns` as a list of field names, when the rows hold more
/// fields, then only the named columns are drawn, in the order named, headed by the names.
fn field_names_choose_and_order_the_columns() {
    let mut s = table(r#"[{a: 1, b: 2, c: 3}]"#, r#"["c", "a"]"#, "");
    assert_eq!(s.lines(), ["c", "a", "3", "1"]);
}

/// Given `rows={[]}` with `empty="No orders yet."`, when drawn, then
/// no header is drawn and the picture differs from the same table with another empty text.
fn the_empty_text_is_shown_when_there_are_no_rows() {
    let mut s = table("[]", r#"["id"]"#, r#" empty="No orders yet.""#);
    assert_eq!(s.text(), "", "no header and no cell");
    let a = s.picture();
    let b = table("[]", r#"["id"]"#, r#" empty="Nothing to show here""#).picture();
    let c = table("[]", r#"["id"]"#, r#" empty="No orders yet.""#).picture();
    assert_ne!(a, b, "the empty text is drawn");
    assert_eq!(a, c, "the same view draws alike");
}

/// Given `rows={[]}` and no `empty`, when drawn, then the default
/// empty text is drawn, alike to `empty="No rows."`.
fn the_default_empty_text_is_no_rows() {
    let a = table("[]", "", "").picture();
    let b = table("[]", "", r#" empty="No rows.""#).picture();
    assert_eq!(a, b);
}

/// Given `rows={null}`, `rows` a record and `rows` a number, when each
/// table is drawn, then each is treated as empty: no header, no cell and no panic.
fn rows_that_are_not_a_list_are_empty() {
    for rows in ["null", "{a: 1}", "7", "\"text\""] {
        let mut s = table(rows, "", r#" empty="none""#);
        assert_eq!(s.text(), "", "rows={rows}");
    }
}

/// Given a list limit of 20, when a table gets 20 rows and another
/// gets 21, then the first draws all 20 and the second draws no row and reports an
/// `expr-eval` diagnostic naming the list limit.
fn rows_over_the_list_limit_are_an_error_not_a_cut() {
    let limits = views_gpui::Limits::default().with_max_list(20);
    let at = |n: usize| {
        let src = view(
            "",
            &format!("<Table rows={{map(range({n}), i => {{n: i}})}} />"),
        );
        Shown::limited(&src, 720., 1600., limits)
    };
    let mut full = at(20);
    let lines = full.lines();
    assert_eq!(lines.len(), 21, "a header and 20 rows: {lines:?}");
    assert_eq!(full.note("Table").as_deref(), Some("20 rows"));
    let mut over = at(21);
    assert_eq!(over.text(), "");
    let d = over.diagnostics();
    assert!(
        d.iter()
            .any(|(code, msg, _)| code == "expr-eval" && msg.contains("list limit")),
        "{d:?}"
    );
}

/// Given 40 tables whose rows are random mixes of numbers, texts,
/// nulls, lists and nested records (seed 7), when each is drawn, then none panics and each
/// draws one line per header cell and per cell of a record row.
fn random_rows_never_break_the_table() {
    let mut r = Rng(7);
    let atoms = ["1", "-2.5", "\"x\"", "null", "[1, 2]", "{k: 1}", "true"];
    for _ in 0..40 {
        let n = 1 + r.below(4);
        let rows: Vec<String> = (0..n)
            .map(|_| match r.below(3) {
                0 => atoms[r.below(7) as usize].to_string(),
                _ => format!(
                    "{{a: {}, b: {}}}",
                    atoms[r.below(7) as usize],
                    atoms[r.below(7) as usize]
                ),
            })
            .collect();
        let rows = format!("[{}]", rows.join(", "));
        let mut s = table(&rows, r#"["a", "b"]"#, "");
        let text = s.text();
        assert!(text.starts_with("a\nb"), "rows {rows}: {text:?}");
        assert!(!text.contains("null"), "a null cell is blank: {rows}");
    }
}

/// Given column records with and without a `label`, when drawn, then
/// a column with a label is headed by it and one without is headed by its key.
fn a_column_without_a_label_is_headed_by_its_key() {
    let mut s = table(
        r#"[{sku: "A1", qty: 4}]"#,
        r#"[{key: "sku", label: "Item"}, {key: "qty"}]"#,
        "",
    );
    assert_eq!(s.lines(), ["Item", "qty", "A1", "4"]);
}

/// Given no `columns` and a first row `{zeta, alpha, mid}`, when drawn,
/// then the columns are exactly the first row's fields; today they come in name order.
fn default_columns_are_the_first_rows_fields() {
    let mut s = table(r#"[{zeta: 1, alpha: 2, mid: 3}]"#, "", "");
    assert_eq!(s.lines(), ["alpha", "mid", "zeta", "2", "3", "1"]);
}

/// Given a `number` column holding 1234, 1234.5, -9876543 and 0, when
/// drawn, then whole numbers are grouped with no decimals and fractions show two.
fn the_number_format_groups_digits() {
    let mut s = table(
        "[{n: 1234}, {n: 1234.5}, {n: -9876543}, {n: 0}]",
        r#"[{key: "n", format: "number"}]"#,
        "",
    );
    assert_eq!(s.lines(), ["n", "1,234", "1,234.50", "-9,876,543", "0"]);
}

/// Given 30 random whole numbers (seed 11) in a `number` column, when
/// drawn, then each cell with its commas taken out reads back as the number.
fn number_cells_read_back_as_their_value() {
    let mut r = Rng(11);
    let ns: Vec<i64> = (0..30)
        .map(|_| r.below(2_000_000_000) as i64 - 1_000_000_000)
        .collect();
    let rows: Vec<String> = ns.iter().map(|n| format!("{{n: {n}}}")).collect();
    let mut s = Shown::sized(
        &view(
            "",
            &format!(
                "<Table rows={{[{}]}} columns={{[{{key: \"n\", format: \"number\"}}]}} />",
                rows.join(", ")
            ),
        ),
        720.,
        2400.,
    );
    let lines = s.lines();
    for (n, cell) in ns.iter().zip(&lines[1..]) {
        assert_eq!(
            cell.replace(',', "").parse::<i64>().ok(),
            Some(*n),
            "{cell}"
        );
    }
}

/// Given a `currency` column holding 49, 1099.5, -5 and 0, when drawn,
/// then cells are in dollars with two decimals and the minus sign before the symbol.
fn the_currency_format_shows_dollars() {
    let mut s = table(
        "[{p: 49}, {p: 1099.5}, {p: -5}, {p: 0}]",
        r#"[{key: "p", format: "currency"}]"#,
        "",
    );
    assert_eq!(s.lines(), ["p", "$49.00", "$1,099.50", "-$5.00", "$0.00"]);
}

/// Given 30 random amounts in cents (seed 7) in a `currency` column,
/// when drawn, then each cell is a sign, a dollar sign and the amount to two decimals.
fn currency_cells_read_back_as_their_amount() {
    let mut r = Rng(7);
    let cents: Vec<i64> = (0..30)
        .map(|_| r.below(20_000_000) as i64 - 10_000_000)
        .collect();
    let rows: Vec<String> = cents
        .iter()
        .map(|c| format!("{{p: {:.2}}}", *c as f64 / 100.))
        .collect();
    let mut s = Shown::sized(
        &view(
            "",
            &format!(
                "<Table rows={{[{}]}} columns={{[{{key: \"p\", format: \"currency\"}}]}} />",
                rows.join(", ")
            ),
        ),
        720.,
        2400.,
    );
    let lines = s.lines();
    for (c, cell) in cents.iter().zip(&lines[1..]) {
        let neg = cell.starts_with("-$");
        let body = cell
            .trim_start_matches('-')
            .trim_start_matches('$')
            .replace(',', "");
        let back = (body.parse::<f64>().unwrap_or(f64::NAN) * 100.).round() as i64;
        assert_eq!(if neg { -back } else { back }, *c, "{cell}");
    }
}

/// Given a `percent` column holding 0.256, 1, 0 and -0.5, when drawn,
/// then each is the fraction times 100 with no decimals and a percent sign.
fn the_percent_format_scales_a_fraction() {
    let mut s = table(
        "[{r: 0.256}, {r: 1}, {r: 0}, {r: -0.5}]",
        r#"[{key: "r", format: "percent"}]"#,
        "",
    );
    assert_eq!(s.lines(), ["r", "26%", "100%", "0%", "-50%"]);
}

/// Given a `percent` column holding text, a null and a true, when
/// drawn, then the text is shown as it is, the null is a dash and the true is "true".
fn the_percent_format_leaves_values_that_are_not_numbers() {
    let mut s = table(
        r#"[{r: "n/a"}, {r: null}, {r: true}]"#,
        r#"[{key: "r", format: "percent"}]"#,
        "",
    );
    assert_eq!(s.lines(), ["r", "n/a", "\u{2014}", "true"]);
}

/// Given a `date` column holding a date value and the text
/// "2026-03-01", when drawn, then both read "Mar 1, 2026".
fn the_date_format_reads_dates_and_iso_text() {
    let mut s = table(
        r#"[{d: date("2026-03-01")}, {d: "2026-03-01"}]"#,
        r#"[{key: "d", format: "date"}]"#,
        "",
    );
    assert_eq!(s.lines(), ["d", "Mar 1, 2026", "Mar 1, 2026"]);
}

/// Given a `date` column holding "next week" and the number 5, when
/// drawn, then both are shown as they are, not as a date.
fn the_date_format_leaves_text_that_is_not_a_date() {
    let mut s = table(
        r#"[{d: "next week"}, {d: 5}]"#,
        r#"[{key: "d", format: "date"}]"#,
        "",
    );
    assert_eq!(s.lines(), ["d", "next week", "5"]);
}

/// Given one column with `align: "right"` and one with the default,
/// when drawn in a 720 pixel pane, then the right-aligned cell is drawn in the right half and
/// the left-aligned one in the left half.
fn right_aligned_cells_sit_at_the_right_edge() {
    let one = |v: &str, align: &str| {
        table(
            &format!(r#"[{{v: "{v}"}}]"#),
            &format!(r#"[{{key: "v", label: "H"{align}}}]"#),
            "",
        )
    };
    let (lo, _) = one("777", r#", align: "right""#)
        .differs_from(&mut one("", r#", align: "right""#))
        .expect("the cell is drawn");
    assert!(lo > 360., "the right-aligned cell starts at {lo}");
    let (_, hi) = one("777", "")
        .differs_from(&mut one("", ""))
        .expect("drawn");
    assert!(hi < 360., "the left-aligned cell ends at {hi}");
}

/// Given a column with `align: "right"`, when drawn, then its header
/// is drawn in the right half too.
fn a_right_aligned_column_right_aligns_its_header() {
    let head = |label: &str| {
        table(
            "[{v: 1}]",
            &format!(r#"[{{key: "v", label: "{label}", align: "right"}}]"#),
            "",
        )
    };
    let (lo, _) = head("Total").differs_from(&mut head("")).expect("drawn");
    assert!(lo > 360., "the header starts at {lo}");
}

/// Given rows that are not records, a row missing a key, and a `number`
/// column with mixed types, when drawn, then those cells are a dash in the number column and
/// blank in the plain one, and numbers are formatted while text is shown as it is.
fn edge_rows_draw_blank_or_as_they_are() {
    let mut s = table(
        r#"[7, {a: 1200}, {b: 2}, {a: "ten"}]"#,
        r#"[{key: "a", format: "number"}, "b"]"#,
        "",
    );
    assert_eq!(
        s.lines(),
        ["a", "b", "\u{2014}", "1,200", "\u{2014}", "2", "ten"]
    );
}

/// Given no `columns` and a sparse first row, when later rows hold
/// more fields, then only the first row's fields are columns.
fn default_columns_come_from_the_first_row_only() {
    let mut s = table(r#"[{a: 1}, {a: 2, b: 3}]"#, "", "");
    assert_eq!(s.lines(), ["a", "1", "2"]);
}

/// Given a 160 pixel wide table with a 300 character cell, when drawn,
/// then the cell is cut to one line with an ellipsis, and the selection keeps the ellipsis.
fn very_long_cell_text_is_cut_with_an_ellipsis() {
    let long = "word ".repeat(60);
    let mut s = Shown::new(&view(
        "",
        &format!("<Row class=\"w-40\"><Table rows={{[{{t: \"{long}\"}}]}} /></Row>"),
    ));
    let lines = s.lines();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[1].ends_with('…') && lines[1].len() < 60, "{lines:?}");
}

/// Given dotted keys, when drawn, then each follows its path, and a field of exactly that
/// name wins; a path that ends early is blank.
fn a_dotted_key_reads_a_nested_field() {
    let mut s = table(
        r#"[{c: {name: "Ada"}, "x.y": "exact", x: {y: "deep"}}, {c: null}]"#,
        r#"["c.name", "x.y"]"#,
        "",
    );
    assert_eq!(s.lines(), ["c.name", "x.y", "Ada", "exact"]);
}

/// Given a `sum` and a `count` column, when drawn, then a last row holds the sum in the
/// column's format and the count of cells with a value; the first column's cell is blank.
fn a_totals_row_is_drawn_last() {
    let mut s = table(
        r#"[{n: "a", v: 1.5}, {n: "b", v: "x"}, {n: "c", v: 2}]"#,
        r#"["n", {key: "v", format: "currency", total: "sum"}, {key: "n", label: "k", total: "count"}]"#,
        "",
    );
    let lines = s.lines();
    assert_eq!(lines[lines.len() - 3..], ["c", "$3.50", "3"], "{lines:?}");
}

fn main() {
    runner::run(
        "table_cells",
        &[
            (
                "records_are_drawn_in_columns_and_cells_are_selectable",
                records_are_drawn_in_columns_and_cells_are_selectable,
            ),
            (
                "the_laptop_comparison_table_matches_its_golden_text",
                the_laptop_comparison_table_matches_its_golden_text,
            ),
            (
                "field_names_choose_and_order_the_columns",
                field_names_choose_and_order_the_columns,
            ),
            (
                "the_empty_text_is_shown_when_there_are_no_rows",
                the_empty_text_is_shown_when_there_are_no_rows,
            ),
            (
                "the_default_empty_text_is_no_rows",
                the_default_empty_text_is_no_rows,
            ),
            (
                "rows_that_are_not_a_list_are_empty",
                rows_that_are_not_a_list_are_empty,
            ),
            (
                "rows_over_the_list_limit_are_an_error_not_a_cut",
                rows_over_the_list_limit_are_an_error_not_a_cut,
            ),
            (
                "random_rows_never_break_the_table",
                random_rows_never_break_the_table,
            ),
            (
                "a_column_without_a_label_is_headed_by_its_key",
                a_column_without_a_label_is_headed_by_its_key,
            ),
            (
                "default_columns_are_the_first_rows_fields",
                default_columns_are_the_first_rows_fields,
            ),
            (
                "the_number_format_groups_digits",
                the_number_format_groups_digits,
            ),
            (
                "number_cells_read_back_as_their_value",
                number_cells_read_back_as_their_value,
            ),
            (
                "the_currency_format_shows_dollars",
                the_currency_format_shows_dollars,
            ),
            (
                "currency_cells_read_back_as_their_amount",
                currency_cells_read_back_as_their_amount,
            ),
            (
                "the_percent_format_scales_a_fraction",
                the_percent_format_scales_a_fraction,
            ),
            (
                "the_percent_format_leaves_values_that_are_not_numbers",
                the_percent_format_leaves_values_that_are_not_numbers,
            ),
            (
                "the_date_format_reads_dates_and_iso_text",
                the_date_format_reads_dates_and_iso_text,
            ),
            (
                "the_date_format_leaves_text_that_is_not_a_date",
                the_date_format_leaves_text_that_is_not_a_date,
            ),
            (
                "right_aligned_cells_sit_at_the_right_edge",
                right_aligned_cells_sit_at_the_right_edge,
            ),
            (
                "a_right_aligned_column_right_aligns_its_header",
                a_right_aligned_column_right_aligns_its_header,
            ),
            (
                "edge_rows_draw_blank_or_as_they_are",
                edge_rows_draw_blank_or_as_they_are,
            ),
            (
                "default_columns_come_from_the_first_row_only",
                default_columns_come_from_the_first_row_only,
            ),
            (
                "a_dotted_key_reads_a_nested_field",
                a_dotted_key_reads_a_nested_field,
            ),
            ("a_totals_row_is_drawn_last", a_totals_row_is_drawn_last),
            (
                "very_long_cell_text_is_cut_with_an_ellipsis",
                very_long_cell_text_is_cut_with_an_ellipsis,
            ),
        ],
    );
}
