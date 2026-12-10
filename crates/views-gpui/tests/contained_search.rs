// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The list of a `Combobox` or a multiple `Select` in a contained pane has a search field above
//! its options: it takes the focus as the list opens, typing narrows the options and the keys
//! start on the first one left, Up and Down move along them, Enter picks (nothing when none is
//! left), Escape closes and gives the focus back to the opener; Space, Home and End stay in
//! the field. (That the list stays inside the pane is checked in
//! `contained.rs`.)
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod contained_support;
mod runner;

use contained_support::Shown;
use ui::InputEvent;
use views_gpui::Value;

const SRC: &str = r#"<View version="0.1" local={{ one: null, many: [], tags: [], keys: 0 }} onKey={set(local.keys, local.keys + 1)}>
  <Col gap="2">
    <Combobox bind={local.one} options={["North", "South", "South-east", "East", "West"]} empty="Nothing matches" />
    <Combobox multiple bind={local.many} options={["Red", "Green", "Blue"]} />
    <Select multiple bind={local.tags} options={["Alpha", "Beta", "Gamma"]} />
  </Col>
</View>"#;

/// What the open list's search field holds.
fn search_text(s: &mut Shown) -> Option<String> {
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.read(cx).contained_search_text(cx))
}

fn active(s: &mut Shown) -> usize {
    s.with_pane(|p| p.contained_active())
}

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
    let keys = s.get("local.keys");
    s.press("enter");
    assert_eq!(s.get("local.one"), Value::Null, "nothing to pick");
    assert_eq!(s.popups(), 1, "the list stays open");
    assert_eq!(
        s.get("local.keys"),
        keys,
        "Enter went no further than the list"
    );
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

/// Home and End move the caret in the field, not the keys along the options.
fn home_and_end_stay_in_the_field() {
    let mut s = Shown::with(SRC, true, false);
    s.click("Combobox", 0);
    type_in(&mut s, "south");
    s.press("down");
    assert_eq!(active(&mut s), 1, "on South-east");
    s.press("home");
    assert_eq!(active(&mut s), 1, "Home left the options alone");
    s.press("end");
    assert_eq!(active(&mut s), 1, "End left the options alone");
    s.press("home");
    s.press("x");
    assert_eq!(
        search_text(&mut s).as_deref(),
        Some("xsouth"),
        "the caret went home"
    );
}

/// A search starts the keys on the first option it left, not on one already chosen.
fn a_search_starts_on_its_first_match() {
    let mut s = Shown::with(SRC, true, false);
    s.set("local.many", Value::list(vec![Value::str("Green")]));
    s.click("Combobox", 1);
    assert_eq!(
        active(&mut s),
        1,
        "an opened list starts on the chosen option"
    );
    type_in(&mut s, "e");
    assert_eq!(rows(&mut s), 3);
    assert_eq!(active(&mut s), 0, "on Red, the first match");
    s.press("enter");
    assert_eq!(
        s.get("local.many"),
        Value::list(vec![Value::str("Green"), Value::str("Red")])
    );
}

/// Escape, or a press beside the list, gives the focus back to the opener: Enter opens the
/// list again.
fn closing_gives_the_focus_back_to_the_opener() {
    let mut s = Shown::with(SRC, true, false);
    s.click("Combobox", 0);
    s.press("escape");
    assert_eq!(s.popups(), 0);
    s.press("enter");
    assert_eq!(s.popups(), 1, "the opener had the focus after Escape");
    // A press on the pane beside the list.
    let (x, y) = (
        contained_support::PANE.0 + contained_support::PANE.2 - 8.,
        contained_support::PANE.1 + contained_support::PANE.3 - 8.,
    );
    let at = ui::point(ui::px(x), ui::px(y));
    for input in [
        ui::MouseDownEvent {
            button: ui::MouseButton::Left,
            position: at,
            click_count: 1,
            ..Default::default()
        }
        .to_platform_input(),
        ui::MouseUpEvent {
            button: ui::MouseButton::Left,
            position: at,
            click_count: 1,
            ..Default::default()
        }
        .to_platform_input(),
    ] {
        s.send(input);
    }
    assert_eq!(s.popups(), 0, "the press closed the list");
    s.press("enter");
    assert_eq!(s.popups(), 1, "the opener had the focus after the press");
}

/// A multiple `Select` in a contained pane searches like a combobox.
fn a_multiple_select_searches_too() {
    let mut s = Shown::with(SRC, true, false);
    s.click("Select", 0);
    assert_eq!(search_text(&mut s).as_deref(), Some(""));
    type_in(&mut s, "mm");
    assert_eq!(rows(&mut s), 1, "Gamma alone");
    s.press("backspace");
    s.press("backspace");
    type_in(&mut s, "a");
    assert_eq!(rows(&mut s), 3, "every label holds an a");
    s.press("down");
    s.press("enter");
    assert_eq!(s.get("local.tags"), Value::list(vec![Value::str("Beta")]));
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
            (
                "home_and_end_stay_in_the_field",
                home_and_end_stay_in_the_field,
            ),
            (
                "a_search_starts_on_its_first_match",
                a_search_starts_on_its_first_match,
            ),
            (
                "closing_gives_the_focus_back_to_the_opener",
                closing_gives_the_focus_back_to_the_opener,
            ),
            (
                "a_multiple_select_searches_too",
                a_multiple_select_searches_too,
            ),
        ],
    );
}
