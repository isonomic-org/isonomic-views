// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tables and lists at their edges: a table wider than the pane keeps its headers whole and
//! scrolls sideways, an empty `columns` gives the default columns, a record in a cell reads as
//! its fields, rows past the list limit are told under the table, and a list's numbers line
//! up and its long items wrap.

mod cell_support;

mod runner;

use cell_support::{Shown, view};
use views_ir::Limits;
use views_runtime::{MemoryStore, Value};

/// Given a table of twelve columns in a pane 360 pixels wide, when drawn, then the first
/// headers are whole rather than cut to an ellipsis: the columns keep a least width and the
/// table scrolls sideways.
fn a_table_wider_than_the_pane_keeps_its_headers_whole() {
    let keys: Vec<String> = (1..=12).map(|i| format!("\"head{i}\"")).collect();
    let src = view(
        "",
        &format!(
            "<Table rows={{[{{head1: \"a\"}}]}} columns={{[{}]}} />",
            keys.join(", ")
        ),
    );
    let mut s = Shown::sized(&src, 360., 600.);
    let text = s.text();
    assert!(text.starts_with("head1\nhead2\nhead3\n"), "{text:?}");
}

/// Given `columns={[]}`, when drawn, then the table shows the first row's fields, as with
/// no `columns` at all.
fn an_empty_columns_gives_the_default_columns() {
    let mut s = Shown::new(&view("", "<Table rows={[{a: 1, b: 2}]} columns={[]} />"));
    assert_eq!(s.lines(), ["a", "b", "1", "2"]);
}

/// Given cells that hold a record and a list, when drawn, then the record reads as its fields
/// and the list as its items.
fn records_and_lists_in_cells_read_as_text() {
    let mut s = Shown::new(&view(
        "",
        "<Table rows={[{who: {name: \"Ada\", age: 36}, tags: [\"x\", \"y\"]}]} columns={[\"who\", \"tags\"]} />",
    ));
    assert_eq!(s.lines(), ["who", "tags", "age: 36, name: Ada", "x, y"]);
}

/// Given a list limit of 3 and a table of six stored rows, when drawn, then three rows show
/// and a line under the table says how many there are.
fn rows_past_the_list_limit_are_told_under_the_table() {
    let src = r#"<View version="0.1" shared={{ items: [] }}>
<Table rows={shared.items} columns={["n"]} />
<Text>end</Text>
</View>"#;
    let store = MemoryStore::handle();
    let rows = (1..=6)
        .map(|i| Value::map([("n".to_string(), Value::Num(f64::from(i)))].into()))
        .collect();
    store
        .borrow_mut()
        .set(&["items".to_string()], Value::list(rows));
    let mut s = Shown::stored(src, 720., 900., Limits::default().with_max_list(3), store);
    let text = s.text();
    assert!(text.ends_with("Showing the first 3 of 6."), "{text:?}");
    assert_eq!(s.note("Table").as_deref(), Some("3 rows"));
}

/// Given ordered lists of 12 and of 100 items, when drawn, then the titles of items 1, 9 and
/// 10 start at one place in each: the numbers sit in a gutter as wide as the widest.
fn ordered_markers_line_up() {
    for n in [12, 100] {
        let src = view(
            "",
            &format!("<List ordered items={{map(range({n}), i => \"Item \" + text(i + 1))}} />"),
        );
        let mut s = Shown::sized(&src, 480., 900.);
        let lefts: Vec<f32> = ["Item 1", "Item 9", "Item 10"]
            .iter()
            .map(|t| {
                let y = s.find_y(t).expect("drawn");
                s.left_of(y, t).expect("selectable")
            })
            .collect();
        assert!(
            lefts.iter().all(|l| (l - lefts[0]).abs() < 1.),
            "{n} items: {lefts:?}"
        );
    }
}

/// Given an item too long for its line in a narrow pane, when drawn, then it wraps onto more
/// lines, the second starting where the first does.
fn a_long_item_wraps_under_its_title() {
    let long = "one two three four five six seven eight nine ten eleven twelve thirteen";
    let src = view("", &format!("<List items={{[\"{long}\", \"short\"]}} />"));
    let mut s = Shown::sized(&src, 240., 600.);
    let y0 = s.find_y("one").expect("drawn");
    let first = s.line_at(y0);
    assert!(first.len() < long.len(), "not wrapped: {first:?}");
    let mut y = y0 + 3.;
    let second = loop {
        let t = s.line_at(y);
        if !t.is_empty() && t != first {
            break t;
        }
        y += 3.;
        assert!(y < y0 + 60., "no second line");
    };
    assert!(long.contains(second.trim()), "{second:?}");
    // Under the title, not under the marker: a selection that starts on a wrapped line
    // counts that line from its second character, so allow one glyph.
    let a = s.left_of(y0, &first).expect("selectable");
    let b = s.left_of(y, &second).expect("selectable");
    assert!(
        b >= a - 1. && b - a < 8.,
        "{a} and {b}: {first:?} {second:?}"
    );
    let below = s.find_y("short").expect("drawn");
    assert!(below > y, "the next item is below the wrapped one");
}

fn main() {
    runner::run(
        file!(),
        &[
            (
                "a_table_wider_than_the_pane_keeps_its_headers_whole",
                a_table_wider_than_the_pane_keeps_its_headers_whole,
            ),
            (
                "an_empty_columns_gives_the_default_columns",
                an_empty_columns_gives_the_default_columns,
            ),
            (
                "records_and_lists_in_cells_read_as_text",
                records_and_lists_in_cells_read_as_text,
            ),
            (
                "rows_past_the_list_limit_are_told_under_the_table",
                rows_past_the_list_limit_are_told_under_the_table,
            ),
            ("ordered_markers_line_up", ordered_markers_line_up),
            (
                "a_long_item_wraps_under_its_title",
                a_long_item_wraps_under_its_title,
            ),
        ],
    );
}
