// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The list of a `Combobox` in a contained pane has a search field above its options: it takes
//! the focus as the list opens, typing narrows the options, Up and Down move along the ones
//! left, Enter picks and Escape closes. (That the list stays inside the pane is checked in
//! `contained.rs`.)
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod contained_support;
mod runner;

use contained_support::Shown;
use views_gpui::Value;

const SRC: &str = r#"<View version="0.1" local={{ one: null, many: [] }}>
  <Col gap="2">
    <Combobox bind={local.one} options={["North", "South", "South-east", "East", "West"]} empty="Nothing matches" />
    <Combobox multiple bind={local.many} options={["Red", "Green", "Blue"]} />
  </Col>
</View>"#;

/// Type `text` key by key into what has the focus.
fn type_in(s: &mut Shown, text: &str) {
    for c in text.chars() {
        let key = if c == ' ' {
            "space".to_string()
        } else {
            c.to_string()
        };
        s.press(&key);
    }
}

/// How many rows the open list drew.
fn rows(s: &mut Shown) -> usize {
    s.with_pane(|p| p.contained_rows())
}

fn typing_narrows_the_options_and_enter_picks() {
    let mut s = Shown::with(SRC, true, false);
    s.click("Combobox", 0);
    assert_eq!(s.popups(), 1);
    assert_eq!(rows(&mut s), 5, "every option before a search");
    type_in(&mut s, "south");
    assert_eq!(rows(&mut s), 2, "South and South-east are left");
    s.press("down");
    s.press("enter");
    assert_eq!(s.get("local.one"), Value::str("South-east"));
    assert_eq!(s.popups(), 0, "a single choice closes the list");
    // The next opening starts with an empty search.
    s.click("Combobox", 0);
    assert_eq!(
        rows(&mut s),
        6,
        "every option, and the row that clears the choice"
    );
}

fn a_search_with_no_match_picks_nothing_and_escape_closes() {
    let mut s = Shown::with(SRC, true, false);
    s.click("Combobox", 0);
    type_in(&mut s, "zz");
    assert_eq!(rows(&mut s), 0);
    s.press("enter");
    assert_eq!(s.get("local.one"), Value::Null, "nothing to pick");
    assert_eq!(s.popups(), 1, "the list stays open");
    s.press("escape");
    assert_eq!(s.popups(), 0, "Escape closes the list");
    assert_eq!(s.get("local.one"), Value::Null);
}

fn a_space_is_typed_into_the_search() {
    let mut s = Shown::with(SRC, true, false);
    s.click("Combobox", 1);
    type_in(&mut s, "e r");
    assert_eq!(
        s.get("local.many"),
        Value::list(vec![]),
        "space ticks nothing"
    );
    assert_eq!(rows(&mut s), 0, "no label holds \"e r\"");
    s.press("backspace");
    assert_eq!(rows(&mut s), 3, "\"e \" searches for \"e\"");
    s.press("enter");
    assert_eq!(s.get("local.many"), Value::list(vec![Value::str("Red")]));
    assert_eq!(s.popups(), 1, "a choice of several stays open");
}

fn main() {
    runner::run(
        "contained_search",
        &[
            (
                "typing_narrows_the_options_and_enter_picks",
                typing_narrows_the_options_and_enter_picks,
            ),
            (
                "a_search_with_no_match_picks_nothing_and_escape_closes",
                a_search_with_no_match_picks_nothing_and_escape_closes,
            ),
            (
                "a_space_is_typed_into_the_search",
                a_space_is_typed_into_the_search,
            ),
        ],
    );
}
