// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Tabs` at its edges and from the keyboard: the arrows, Home and End move between tabs and
//! Enter shows one, Tab goes on into the panel, two tabs with one value are reported, the
//! reader's tab is kept by node when a tab comes before it, the selected tab of a bar wider
//! than its pane is scrolled into sight, and what is inside a hidden tab keeps no state.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod layout_support;

use layout_support::*;
use ui::ElementId;

const W: f32 = 480.;

fn three() -> String {
    r#"<View version="0.1"><Tabs><Tab label="One"><Text>first</Text></Tab><Tab label="Two"><Text>second</Text></Tab><Tab label="Three"><Text>third</Text></Tab></Tabs></View>"#.into()
}

/// The texts built in the last frame, by what they say.
fn built(s: &mut Shown) -> Vec<String> {
    (0..s.nodes("Text").len())
        .filter_map(|i| s.shown("Text", i))
        .collect()
}

fn tab(s: &mut Shown, ix: usize) -> Option<ui::test::ElementSnapshot> {
    let bar = s.eid("Tabs", 0);
    s.part(bar, ElementId::from(ix))
}

fn press_tab(s: &mut Shown, ix: usize) {
    let bar = s.eid("Tabs", 0);
    s.click_part(bar, ElementId::from(ix));
}

fn arrows_home_and_end_move_between_tabs() {
    let mut s = Shown::open(&three(), W, 400.);
    // The bar is one stop of the focus order: the first Tab press reaches the selected tab.
    s.window(|w, cx| w.focus_next(cx));
    assert_eq!(tab(&mut s, 0).and_then(|t| t.focused()), Some(true));
    for (key, want) in [("right", "second"), ("end", "third"), ("home", "first")] {
        s.press(key);
        s.press("enter");
        assert_eq!(built(&mut s), [want], "after {key}");
    }
    s.press("left");
    s.press("enter");
    assert_eq!(built(&mut s), ["third"], "left wraps to the last tab");
}

fn the_tab_key_goes_on_into_the_panel() {
    let src = r#"<View version="0.1" local={{ x: "" }}><Tabs><Tab label="One"><TextField bind={local.x} placeholder="inside" /></Tab><Tab label="Two"><Text>2</Text></Tab></Tabs></View>"#;
    let mut s = Shown::open(src, W, 400.);
    s.window(|w, cx| w.focus_next(cx));
    s.press("tab");
    let id = s.node("TextField", 0);
    let pane = s.pane.clone();
    let focused = s.cx.update_window(s.h, |_, window, cx| {
        let input = pane.read(cx).input(id).expect("the field's input");
        ui::Focusable::focus_handle(input.read(cx), cx).is_focused(window)
    });
    assert_eq!(focused.ok(), Some(true), "the panel's field has the focus");
}

fn two_tabs_with_one_value_are_reported() {
    let src = r#"<View version="0.1" local={{ t: "x" }}><Tabs bind={local.t}><Tab label="A" value="x"><Text>a</Text></Tab><Tab label="B" value="x"><Text>b</Text></Tab><Tab label="C"><Text>c</Text></Tab><Tab label="C"><Text>d</Text></Tab></Tabs></View>"#;
    let mut s = Shown::open(src, W, 400.);
    let dup = s.codes().iter().filter(|c| *c == "duplicate-key").count();
    assert_eq!(dup, 2, "the second B and the second C");
    assert_eq!(built(&mut s), ["a"], "the first of them shows");
}

fn a_tab_added_before_the_pressed_one_keeps_it() {
    let mut s = Shown::open(&three(), W, 400.);
    press_tab(&mut s, 1);
    assert_eq!(built(&mut s), ["second"]);
    s.edit(
        "<Tabs>",
        "<Tabs><Tab label=\"Zero\"><Text>zero</Text></Tab>",
    );
    assert_eq!(
        built(&mut s),
        ["second"],
        "kept by the tab, not by its place"
    );
    s.edit("<Tab label=\"Two\"><Text>second</Text></Tab>", "");
    assert_eq!(
        built(&mut s),
        ["third"],
        "a removed tab gives way to the next"
    );
}

fn the_selected_tab_is_scrolled_into_sight() {
    let all: String = (0..10)
        .map(|i| format!("<Tab label=\"Section {i}\"><Text>p{i}</Text></Tab>"))
        .collect();
    let src = format!(
        r#"<View version="0.1" local={{{{ tab: "Section 9" }}}}><Tabs bind={{local.tab}}>{all}</Tabs></View>"#
    );
    let mut s = Shown::open(&src, 300., 400.);
    let last = tab(&mut s, 9).expect("the tenth tab").bounds();
    assert!(
        f(last.left()) >= 0. && f(last.right()) <= 300.,
        "at {last:?}"
    );
    let first = tab(&mut s, 0).expect("the first tab").bounds();
    assert!(
        f(first.left()) < 0.,
        "the bar scrolled: the first tab is at {first:?}"
    );
}

fn a_hidden_tab_keeps_no_state() {
    let panel = |i: usize| {
        format!(r#"<Tab label="P{i}"><Text>t{i}</Text><TextField placeholder="f{i}" /></Tab>"#)
    };
    let src = format!(
        r#"<View version="0.1"><Tabs>{}{}{}</Tabs></View>"#,
        panel(0),
        panel(1),
        panel(2)
    );
    let mut s = Shown::open(&src, W, 600.);
    let count = |s: &mut Shown| s.cx.update(|cx| s.pane.read(cx).state_count());
    assert_eq!(built(&mut s), ["t0"]);
    assert_eq!(count(&mut s), 1, "one field's state");
    press_tab(&mut s, 2);
    assert_eq!(built(&mut s), ["t2"]);
    assert_eq!(count(&mut s), 1, "the hidden field let go");
}

fn main() {
    run(
        "tabs_edges",
        &[
            (
                "arrows_home_and_end_move_between_tabs",
                arrows_home_and_end_move_between_tabs,
            ),
            (
                "the_tab_key_goes_on_into_the_panel",
                the_tab_key_goes_on_into_the_panel,
            ),
            (
                "two_tabs_with_one_value_are_reported",
                two_tabs_with_one_value_are_reported,
            ),
            (
                "a_tab_added_before_the_pressed_one_keeps_it",
                a_tab_added_before_the_pressed_one_keeps_it,
            ),
            (
                "the_selected_tab_is_scrolled_into_sight",
                the_selected_tab_is_scrolled_into_sight,
            ),
            ("a_hidden_tab_keeps_no_state", a_hidden_tab_keeps_no_state),
        ],
    );
}
