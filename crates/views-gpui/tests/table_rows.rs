// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless tests for a table's filter, its rows by keyboard, its totals row and its header
//! that stays while the rows scroll, and for data at its edges.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use layout_support::{Shown, check_codes, f, near, run};
use ui::{Bounds, ElementId, Pixels, component::input::InputEvent, px};
use views_expr::Value;
use views_gpui::TablePart;
use views_runtime::Frame;

const FRUIT: &str = r#"<View version="0.1" local={{ q: "", picked: null, n: 0 }} shared={{ items: [
  {id: "a", name: "Pear", price: 3},
  {id: "b", name: "apple", price: 1200},
  {id: "c", name: "Fig", price: 7},
  {id: "d", name: "Pineapple", price: 1},
  {id: "e", name: "Date", price: 9}
] }}>
  <TextField label="Find" bind={local.q} />
  <Table rows={shared.items} filter={local.q} key={row.id} onRowClick={set(local.picked, event.id); set(local.n, local.n + 1)} empty="Nothing found.">
    <Column key="name" sortable />
    <Column key="price" format="number" align="right" total="sum" />
    <Column key="id" total="count" />
  </Table>
</View>"#;

fn table_id(s: &mut Shown) -> views_ir::NodeId {
    s.node("Table", 0)
}

fn rows(s: &mut Shown) -> Vec<usize> {
    let (pane, id) = (s.pane.clone(), table_id(s));
    s.cx.update(|cx| pane.read(cx).table_view(id).map(|v| v.rows))
        .unwrap_or_default()
}

fn totals(s: &mut Shown) -> Option<Vec<String>> {
    let (pane, id) = (s.pane.clone(), table_id(s));
    s.cx.update(|cx| pane.read(cx).table_totals(id))
}

fn cursor(s: &mut Shown) -> Option<(usize, bool)> {
    let (pane, id) = (s.pane.clone(), table_id(s));
    s.cx.update(|cx| pane.read(cx).table_cursor(id))
}

fn part(s: &mut Shown, p: TablePart) -> ElementId {
    let (pane, id) = (s.pane.clone(), table_id(s));
    s.cx.update(|cx| pane.read(cx).table_part_id(id, &Frame::root(), p))
}

/// The bounds of the row at `i` in `rows` of the `nth` table, and whether it shows.
fn row(s: &mut Shown, nth: usize, i: usize) -> (Bounds<Pixels>, bool) {
    let (pane, id) = (s.pane.clone(), s.node("Table", nth));
    let eid = s.cx.update(|cx| {
        pane.read(cx)
            .table_part_id(id, &Frame::root(), TablePart::Row(i))
    });
    let snap = s
        .snap(eid)
        .unwrap_or_else(|| panic!("row {i} was not drawn"));
    (snap.bounds(), snap.visible())
}

fn shows(s: &mut Shown, i: usize) -> bool {
    row(s, 0, i).1
}

fn set(s: &mut Shown, path: &[&str], v: Value) {
    let pane = s.pane.clone();
    let path: Vec<String> = path.iter().map(|p| p.to_string()).collect();
    s.cx.update(|cx| {
        pane.update(cx, |p, cx| {
            p.runtime().set(&path, v).expect("set");
            cx.notify();
        })
    });
    s.frames();
}

fn type_in(s: &mut Shown, text: &'static str) {
    let pane = s.pane.clone();
    s.window(move |window, cx| {
        let p = pane.read(cx);
        let input = p.input(p.find("TextField").expect("field")).expect("input");
        input.update(cx, |i, cx| {
            i.set_value(text, window, cx);
            cx.emit(InputEvent::Change);
        });
    });
}

/// Given a table filtered by `local.q`, when a reader types into the TextField bound to it,
/// then only rows with a cell containing the text, without regard to case or outer spaces,
/// are shown, the totals follow them, and when nothing matches the empty text shows.
fn a_bound_text_field_filters_the_rows() {
    let mut s = Shown::open(FRUIT, 720., 900.);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(rows(&mut s), vec![0, 1, 2, 3, 4]);
    type_in(&mut s, "  APPLE ");
    assert_eq!(s.get(&["local", "q"]), Value::str("  APPLE "));
    assert_eq!(rows(&mut s), vec![1, 3], "apple and Pineapple");
    assert_eq!(
        totals(&mut s),
        Some(vec!["".into(), "1,201".into(), "2".into()])
    );
    // The shown text matches: 1200 is drawn as "1,200".
    type_in(&mut s, "1,2");
    assert_eq!(rows(&mut s), vec![1]);
    type_in(&mut s, "zzz");
    assert_eq!(rows(&mut s), Vec::<usize>::new());
    assert_eq!(s.shown("Table", 0).as_deref(), Some("Nothing found."));
    type_in(&mut s, " ");
    assert_eq!(rows(&mut s).len(), 5, "a blank filter keeps every row");
}

/// Given a filtered table with a sort and pages, when it is drawn, then the filter comes
/// first: the pages count only the kept rows, sorted.
fn sort_and_pages_apply_after_the_filter() {
    let src = r#"<View version="0.1" local={{ q: "p" }}>
  <Table rows={[{n: "Pear", v: 3}, {n: "Fig", v: 1}, {n: "Apple", v: 2}, {n: "Plum", v: 4}, {n: "Kiwi", v: 5}]} filter={local.q} sort="v" pageSize="2" />
  <Table rows={[{n: "Pear"}]} filter="x" />
</View>"#;
    let mut s = Shown::open(src, 720., 900.);
    let (pane, id) = (s.pane.clone(), s.node("Table", 0));
    let view =
        s.cx.update(|cx| pane.read(cx).table_view(id))
            .expect("view");
    // Kept: Pear 3, Apple 2, Plum 4; by v: Apple, Pear | Plum.
    assert_eq!((view.rows, view.pages), (vec![2, 0], 2));
    assert_eq!(s.shown("Table", 0).as_deref(), Some("1–2 of 3"));
    assert_eq!(s.shown("Table", 1).as_deref(), Some("No rows match."));
}

/// Given a table with onRowClick, when a row is pressed and then Down, End, Up and Home are
/// pressed, then the cursor moves between the rows the filter kept with a focus ring after a
/// key, and Enter runs onRowClick with the row as `event`.
fn keys_move_between_rows_and_enter_runs_the_row() {
    let mut s = Shown::open(FRUIT, 720., 900.);
    let r0 = part(&mut s, TablePart::Row(0));
    s.click(r0);
    assert_eq!(s.get(&["local", "n"]), Value::Num(1.0));
    let (at, ring) = cursor(&mut s).expect("cursor");
    assert_eq!(at, 0);
    assert!(!ring, "no ring after a press with the pointer");
    s.press("down");
    assert_eq!(
        cursor(&mut s),
        Some((1, true)),
        "the ring shows after a key"
    );
    s.press("end");
    assert_eq!(cursor(&mut s), Some((4, true)));
    s.press("down");
    assert_eq!(cursor(&mut s), Some((4, true)), "stays on the last row");
    s.press("up");
    assert_eq!(cursor(&mut s), Some((3, true)));
    s.press("enter");
    assert_eq!(s.get(&["local", "picked"]), Value::str("d"));
    assert_eq!(s.get(&["local", "n"]), Value::Num(2.0));
    s.press("home");
    assert_eq!(cursor(&mut s), Some((0, true)));
    // The cursor walks the kept rows only.
    set(&mut s, &["local", "q"], Value::str("apple"));
    s.press("end");
    assert_eq!(cursor(&mut s).map(|c| c.0), Some(3));
    s.press("up");
    assert_eq!(cursor(&mut s).map(|c| c.0), Some(1));
}

/// Given a keyed table whose cursor is on a row, when rows are added before it, re-sorted and
/// then the row is removed, then the cursor stays on that row, and once it is gone the row
/// now in its place takes it.
fn the_cursor_follows_its_row_key() {
    let mut s = Shown::open(FRUIT, 720., 900.);
    let r = part(&mut s, TablePart::Row(2));
    s.click(r);
    s.press("down");
    assert_eq!(cursor(&mut s).map(|c| c.0), Some(3), "Pineapple");
    let items = s.get(&["shared", "items"]);
    let mut list = items.as_list().expect("list").to_vec();
    let new = |id: &str| {
        Value::map(
            [
                ("id".to_string(), Value::str(id)),
                ("name".to_string(), Value::str(id)),
            ]
            .into(),
        )
    };
    list.insert(0, new("y"));
    list.insert(0, new("z"));
    set(&mut s, &["shared", "items"], Value::list(list.clone()));
    assert_eq!(cursor(&mut s).map(|c| c.0), Some(5), "still Pineapple");
    let head = part(&mut s, TablePart::Header(0));
    s.click(head);
    s.press("down");
    // By name: apple, Date, Fig, Pear, Pineapple, y, z; Pineapple was at 4, Down goes to y.
    assert_eq!(cursor(&mut s).map(|c| c.0), Some(1), "y");
    list.remove(1);
    set(&mut s, &["shared", "items"], Value::list(list));
    // y is gone: the row now fifth in the sort order, z, takes it.
    assert_eq!(cursor(&mut s).map(|c| c.0), Some(0), "z");
}

/// Given a paged table, when End is pressed, then the page turns to the one with the last row.
fn a_key_to_a_row_on_another_page_turns_the_page() {
    let src = FRUIT.replace("empty=", "pageSize=\"2\" empty=");
    let mut s = Shown::open(&src, 720., 900.);
    let r = part(&mut s, TablePart::Row(0));
    s.click(r);
    s.press("end");
    assert_eq!(rows(&mut s), vec![4]);
    assert_eq!(cursor(&mut s), Some((4, true)));
    s.press("up");
    assert_eq!(rows(&mut s), vec![2, 3]);
}

/// Given a TextField before a table with onRowClick, when the field has the focus and Tab
/// is pressed, then the table takes the focus with its first row current and ringed.
fn tab_reaches_the_table_at_its_first_row() {
    let mut s = Shown::open(FRUIT, 720., 900.);
    let pane = s.pane.clone();
    s.window(move |window, cx| {
        let p = pane.read(cx);
        let input = p.input(p.find("TextField").expect("field")).expect("input");
        let focus = ui::Focusable::focus_handle(input.read(cx), cx);
        window.focus(&focus, cx);
    });
    assert_eq!(cursor(&mut s), None);
    s.press("tab");
    assert_eq!(cursor(&mut s), Some((0, true)));
    s.press("down");
    assert_eq!(cursor(&mut s), Some((1, true)));
}

/// Given a root `onKey` that counts its runs, when a focused table takes Up, Down, Home, End
/// and Enter, then none reaches `onKey`; a key the table does not use, "a", still does.
fn the_table_s_keys_do_not_reach_on_key() {
    let src = FRUIT.replace(
        "<View version=\"0.1\" local={{ q: \"\",",
        "<View version=\"0.1\" onKey={set(local.k, local.k + 1)} keys={[\"up\", \"down\", \"home\", \"end\", \"enter\", \"a\"]} local={{ k: 0, q: \"\",",
    );
    let mut s = Shown::open(&src, 720., 900.);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let r = part(&mut s, TablePart::Row(0));
    s.click(r);
    for key in ["down", "end", "up", "home", "enter"] {
        s.press(key);
    }
    assert_eq!(
        s.get(&["local", "picked"]),
        Value::str("a"),
        "Enter ran the row"
    );
    assert_eq!(
        s.get(&["local", "k"]),
        Value::Num(0.0),
        "no table key reached onKey"
    );
    s.press("a");
    assert_eq!(
        s.get(&["local", "k"]),
        Value::Num(1.0),
        "other keys still do"
    );
}

/// Given a table without onRowClick, when it is drawn, then it takes no keyboard focus and has
/// no cursor.
fn a_table_without_row_clicks_takes_no_focus() {
    let mut s = Shown::open(&FRUIT.replace("onRowClick=", "data-x="), 720., 900.);
    let r = part(&mut s, TablePart::Row(0));
    s.click(r);
    assert_eq!(cursor(&mut s), None);
}

const TALL: &str = r#"<View version="0.1" shared={{ items: [] }}>
  <Table rows={shared.items} height="xs" columns={[{key: "name", label: "Name", sortable: true}, {key: "n", label: "N", total: "max", sortable: true}]} />
</View>"#;

fn items(n: usize) -> Value {
    Value::list(
        (0..n)
            .map(|i| {
                Value::map(
                    [
                        ("name".to_string(), Value::str(format!("row {i}"))),
                        ("n".to_string(), Value::Num(i as f64)),
                    ]
                    .into(),
                )
            })
            .collect(),
    )
}

/// Given a table with `height="xs"` and 30 rows, when the wheel turns far down over the rows,
/// then the header stays where it was, the last row shows and the first has scrolled away;
/// the header's columns line up with the rows' as more rows come in.
fn the_header_stays_while_the_rows_scroll() {
    let mut s = Shown::open(TALL, 720., 900.);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    set(&mut s, &["shared", "items"], items(3));
    let head = part(&mut s, TablePart::Header(0));
    let h0 = s.snap(head.clone()).expect("header").bounds();
    assert!(shows(&mut s, 2), "three rows fit");
    set(&mut s, &["shared", "items"], items(30));
    assert!(!shows(&mut s, 29), "below the cap");
    let over = part(&mut s, TablePart::Row(1));
    s.wheel(over, 0., -5000.);
    let h1 = s.snap(head.clone()).expect("header");
    assert!(
        h1.visible() && near(h1.bounds().origin.y, h0.origin.y),
        "in place"
    );
    assert!(shows(&mut s, 29), "the last row");
    assert!(!shows(&mut s, 0), "the first row scrolled away");
    // The totals row stays under the rows; header and rows share one width, in equal
    // shares, so the columns line up as rows come in.
    assert_eq!(totals(&mut s), Some(vec!["".into(), "29".into()]));
    set(&mut s, &["shared", "items"], items(31));
    let r = row(&mut s, 0, 30).0;
    let h0 = s.snap(head).expect("header").bounds();
    let h1 = part(&mut s, TablePart::Header(1));
    let h1 = s.snap(h1).expect("header").bounds();
    assert!(near(h0.origin.x, r.origin.x), "{h0:?} {r:?}");
    assert!(
        near(h1.origin.x + h1.size.width, r.origin.x + r.size.width),
        "{h1:?} {r:?}"
    );
    assert!(near(h0.size.width, h1.size.width));
}

/// Given a table whose cursor is near the top of a capped body, when End is pressed, then the
/// last row is scrolled into view.
fn a_key_scrolls_the_cursor_row_into_view() {
    let src = TALL.replace(" />", " onRowClick={set(shared.x, 1)} />");
    let mut s = Shown::open(&src, 720., 900.);
    set(&mut s, &["shared", "items"], items(30));
    let r = part(&mut s, TablePart::Row(0));
    s.click(r);
    assert!(!shows(&mut s, 29));
    s.press("end");
    assert!(shows(&mut s, 29));
}

/// Edges, each with a stated result (the cell texts are checked in `table_cells`): rows
/// that are not a list show the empty text and a literal is flagged; rows that are not
/// records and rows missing a key are drawn as rows, with blank cells; the total of a number
/// column with mixed types takes only the numbers.
fn data_at_its_edges() {
    let src = r#"<View version="0.1" local={{ bad: 5 }}>
  <Table rows={local.bad} />
  <Table rows={[{a: 1}, 5, "x", null, {b: 2}, {a: {b: 4}}]} columns={["a", "a.b"]} />
  <Table rows={[{v: 1234.5}, {v: "n/a"}, {v: true}, {v: null}, {v: 10}]} columns={[{key: "v", format: "number", total: "sum"}]} />
</View>"#;
    let mut s = Shown::open(src, 720., 900.);
    assert_eq!(s.shown("Table", 0).as_deref(), Some("No rows."));
    assert_eq!(s.shown("Table", 1).as_deref(), Some("6 rows"));
    let first = row(&mut s, 1, 0).0;
    for i in 1..6 {
        assert!(
            near(row(&mut s, 1, i).0.size.height, first.size.height),
            "row {i}"
        );
    }
    let (pane, id) = (s.pane.clone(), s.node("Table", 2));
    let t = s.cx.update(|cx| pane.read(cx).table_totals(id));
    assert_eq!(t, Some(vec!["1,244.50".to_string()]));
    let codes = check_codes(r#"<View version="0.1"><Table rows="x" /></View>"#);
    assert!(codes.contains(&"bad-value".to_string()), "{codes:?}");
}

/// Given 12 columns and a cell of 2,000 characters in a 400 px pane, when it is drawn, then
/// each column keeps its least width (80 px) and an equal share, the table scrolls sideways
/// in its own box, header and rows together, and the long text is cut to one line, so its
/// row is as tall as a row of short text.
fn a_wide_table_scrolls_sideways_and_long_text_is_cut() {
    let long = "word ".repeat(400);
    let cols: Vec<String> = (0..12)
        .map(|i| format!("{{key: \"c{i}\", sortable: true}}"))
        .collect();
    let src = format!(
        r#"<View version="0.1"><Table rows={{[{{c0: "{long}", c11: "end"}}, {{c0: "x"}}]}} columns={{[{}]}} /></View>"#,
        cols.join(", ")
    );
    let mut s = Shown::open(&src, 400., 600.);
    let (a, b) = (row(&mut s, 0, 0).0, row(&mut s, 0, 1).0);
    assert!(near(a.size.width, px(960.)), "least widths: {a:?}");
    assert!(near(a.size.height, b.size.height), "one line: {a:?} {b:?}");
    let first = part(&mut s, TablePart::Header(0));
    let last = part(&mut s, TablePart::Header(11));
    let (h0, h11) = (
        s.snap(first.clone()).expect("h").bounds(),
        s.snap(last).expect("h").bounds(),
    );
    assert!(near(h0.size.width, h11.size.width), "{h0:?} {h11:?}");
    assert!(near(
        h11.origin.x + h11.size.width,
        a.origin.x + a.size.width
    ));
    // Sideways, the header and the rows move together.
    s.wheel(first.clone(), -200., 0.);
    let h0_after = s.snap(first).expect("h").bounds();
    let a_after = row(&mut s, 0, 0).0;
    assert!(
        f(h0_after.origin.x) < f(h0.origin.x) - 50.,
        "{h0:?} {h0_after:?}"
    );
    assert!(near(h0_after.origin.x, a_after.origin.x));
}

fn main() {
    run(
        "table_rows",
        &[
            (
                "a_bound_text_field_filters_the_rows",
                a_bound_text_field_filters_the_rows,
            ),
            (
                "sort_and_pages_apply_after_the_filter",
                sort_and_pages_apply_after_the_filter,
            ),
            (
                "keys_move_between_rows_and_enter_runs_the_row",
                keys_move_between_rows_and_enter_runs_the_row,
            ),
            (
                "the_cursor_follows_its_row_key",
                the_cursor_follows_its_row_key,
            ),
            (
                "a_key_to_a_row_on_another_page_turns_the_page",
                a_key_to_a_row_on_another_page_turns_the_page,
            ),
            (
                "tab_reaches_the_table_at_its_first_row",
                tab_reaches_the_table_at_its_first_row,
            ),
            (
                "the_table_s_keys_do_not_reach_on_key",
                the_table_s_keys_do_not_reach_on_key,
            ),
            (
                "a_table_without_row_clicks_takes_no_focus",
                a_table_without_row_clicks_takes_no_focus,
            ),
            (
                "the_header_stays_while_the_rows_scroll",
                the_header_stays_while_the_rows_scroll,
            ),
            (
                "a_key_scrolls_the_cursor_row_into_view",
                a_key_scrolls_the_cursor_row_into_view,
            ),
            ("data_at_its_edges", data_at_its_edges),
            (
                "a_wide_table_scrolls_sideways_and_long_text_is_cut",
                a_wide_table_scrolls_sideways_and_long_text_is_cut,
            ),
        ],
    );
}
