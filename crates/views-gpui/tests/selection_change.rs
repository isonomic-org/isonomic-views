// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A selection while the view changes: text streaming in below, rows added above or
//! removed, a hidden `If`, a drag that starts on a button or leaves the window.
//!
//! Like `select.rs`, this file has its own `main`: the UI platform must be created on the
//! main thread.

mod selection_support;

use selection_support::{BOTTOM, Shown, TOP, at};
use views_expr::Value;

const TWO: &str = r#"<View version="0.1">
  <Text>Seats cost forty nine dollars.</Text>
  <Text>Delta epsilon zeta</Text>
</View>"#;

/// Given the first paragraph selected, when a new paragraph streams in
/// below, then the selection is unchanged and the new text is not selected.
fn text_streaming_in_below_leaves_the_selection() {
    let mut s = Shown::with(
        r#"<View version="0.1">
  <Text>Settled words</Text>
"#,
    );
    let p = s.line_start(0);
    assert_eq!(s.drag(p, at(700., p.y.into())), "Settled words");
    s.append("  <Text>New words</Text>\n");
    s.append("</View>");
    assert_eq!(s.selected(), "Settled words");
}

fn rows(list: &str) -> String {
    format!(
        r#"<View version="0.1">
  <For each={{{list}}} as="r"><Text>{{r}}</Text></For>
  <Text>Fixed text</Text>
</View>"#
    )
}

/// Given a `For` of two rows above a selected text, when the list gains a
/// row at its start, then the same text stays selected.
fn a_row_added_above_keeps_the_selection_on_its_text() {
    let mut s = Shown::with(&rows(r#"["Alpha", "Beta"]"#));
    let p = s.line_start(2);
    assert_eq!(s.drag(p, at(700., p.y.into())), "Fixed text");
    s.set_source(&rows(r#"["Zero", "Alpha", "Beta"]"#));
    assert_eq!(s.selected(), "Fixed text");
}

/// Given the second row of a `For` selected, when that row is removed from
/// the list, then the selection is cleared and no other text is selected in its place.
fn a_removed_row_takes_its_selection_with_it() {
    let mut s = Shown::with(&rows(r#"["Alpha", "Beta", "Gamma"]"#));
    let p = s.line_start(1);
    assert_eq!(s.drag(p, at(700., p.y.into())), "Beta");
    s.set_source(&rows(r#"["Alpha", "Gamma"]"#));
    assert_eq!(s.selected(), "");
}

const SHOWN_IF: &str = r#"<View version="0.1" local={{ on: true }}>
  <Text>Top line</Text>
  <If when={local.on}><Text>Middle line</Text></If>
  <Text>Bottom line</Text>
  <Button onClick={set(local.on, false)}>Hide</Button>
</View>"#;

/// Given a selection from the first to the last of three texts, when the middle one is
/// hidden by its `If`, then the selection keeps its two ends and copy no longer gives the
/// hidden text.
fn a_hidden_if_drops_out_of_the_selection() {
    let mut s = Shown::with(SHOWN_IF);
    assert_eq!(s.drag_all(), "Top line\nMiddle line\nBottom line");
    let button = s.eid("Button", 0);
    s.cx.update_window(s.h, |_, window, cx| {
        ui::test::TestWindowExt::click(window, button, cx)
    })
    .expect("click");
    s.settle();
    assert_eq!(s.local("on"), Value::Bool(false));
    assert_eq!(s.selected(), "Top line\nBottom line");
}

/// Given a button above a paragraph, when a drag starts on the button and
/// ends on the paragraph, then no text is selected and the button's action does not run.
fn a_drag_that_starts_on_a_button_selects_nothing() {
    let mut s = Shown::with(
        r#"<View version="0.1" local={{ n: 0 }}>
  <Button onClick={set(local.n, local.n + 1)}>Count</Button>
  <Text>Below the button</Text>
</View>"#,
    );
    let button = s.eid("Button", 0);
    let b = s.bounds(button).expect("the button was drawn");
    let from = ui::point(b.origin.x + ui::px(10.), b.origin.y + ui::px(10.));
    assert_eq!(s.drag(from, at(BOTTOM.0, BOTTOM.1)), "");
    assert_eq!(s.local("n"), Value::Num(0.0));
}

/// Given two paragraphs, when a drag starts before the first and ends far
/// outside the window, then everything is selected, as a drag to the window's corner does.
fn a_drag_that_leaves_the_window_selects_to_the_end() {
    let mut s = Shown::with(TWO);
    let inside = s.drag_all();
    let out = s.drag(at(TOP.0, TOP.1), at(BOTTOM.0 + 300., BOTTOM.1 + 600.));
    assert_eq!(out, inside);
}

/// Given a view streamed in two halves, when a drag selects the first
/// paragraph between the halves and the rest streams in, then the selection is what the
/// same drag selects in the whole view.
fn a_selection_made_while_streaming_matches_the_whole_view() {
    let first = "<View version=\"0.1\">\n  <Text>Seats cost forty nine dollars.</Text>\n";
    let rest = "  <Text>Delta epsilon zeta</Text>\n</View>";
    let mut whole = Shown::with(TWO);
    let p = whole.line_start(0);
    let want = whole.drag(p, at(120., p.y.into()));
    let mut s = Shown::with(first);
    s.drag(p, at(120., p.y.into()));
    s.append(rest);
    assert_eq!(s.selected(), want);
}

fn main() {
    selection_support::run(&[
        (
            "text_streaming_in_below_leaves_the_selection",
            text_streaming_in_below_leaves_the_selection,
        ),
        (
            "a_row_added_above_keeps_the_selection_on_its_text",
            a_row_added_above_keeps_the_selection_on_its_text,
        ),
        (
            "a_removed_row_takes_its_selection_with_it",
            a_removed_row_takes_its_selection_with_it,
        ),
        (
            "a_hidden_if_drops_out_of_the_selection",
            a_hidden_if_drops_out_of_the_selection,
        ),
        (
            "a_drag_that_starts_on_a_button_selects_nothing",
            a_drag_that_starts_on_a_button_selects_nothing,
        ),
        (
            "a_drag_that_leaves_the_window_selects_to_the_end",
            a_drag_that_leaves_the_window_selects_to_the_end,
        ),
        (
            "a_selection_made_while_streaming_matches_the_whole_view",
            a_selection_made_while_streaming_matches_the_whole_view,
        ),
    ]);
}
