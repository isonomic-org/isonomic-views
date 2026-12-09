// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The containers that show part of their children, in a hidden window: `Tabs` `onChange`,
//! an `Accordion`'s sections opened by a press, by Enter and by Space, and kept open by
//! section; and the view's `title`, which names the view and is not drawn.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::ElementId;

fn tabs(props: &str) -> String {
    format!(
        r#"<View version="0.1" local={{{{ tab: "b", got: "", runs: 0, held: "" }}}}><Tabs{props}><Tab label="One" value="a"><Text>first panel</Text></Tab><Tab label="Two" value="b"><Text>second panel</Text></Tab><Tab label="Three" value="c"><Text>third panel</Text></Tab></Tabs></View>"#
    )
}

const ON_CHANGE: &str = " onChange={set(local.got, event); set(local.runs, local.runs + 1); set(local.held, local.tab)}";

/// Given bound `Tabs` with `onChange`, when the reader presses the third tab, then the
/// actions run once, after the bound value was written, with the new value as `event`.
fn tabs_on_change_runs_after_the_change_with_the_new_value() {
    let mut s = Shown::of(tabs(&format!(" bind={{local.tab}}{ON_CHANGE}")));
    s.press_part("Tabs", 0, 2usize);
    assert_eq!(s.local("got"), Value::str("c"));
    assert_eq!(
        s.local("held"),
        Value::str("c"),
        "the value was written first"
    );
    assert_eq!(s.local("runs"), Value::Num(1.0));
    assert_eq!(s.shown("Text", 2), "third panel");
}

/// Given `Tabs` with `onChange`, bound or not, when the reader presses the tab already
/// selected, then nothing changed and the actions do not run; a write by an action to the
/// bound value does not run them either.
fn tabs_on_change_waits_for_a_change() {
    let mut s = Shown::of(tabs(&format!(" bind={{local.tab}}{ON_CHANGE}")));
    s.press_part("Tabs", 0, 1usize);
    assert_eq!(s.local("runs"), Value::Num(0.0), "the selected tab again");
    s.set("local.tab", Value::str("a"));
    assert_eq!(s.local("runs"), Value::Num(0.0), "a write by an action");
    assert_eq!(s.shown("Text", 0), "first panel");
    let mut s = Shown::of(tabs(ON_CHANGE));
    s.press_part("Tabs", 0, 0usize);
    assert_eq!(
        s.local("runs"),
        Value::Num(0.0),
        "the first tab, shown unbound"
    );
    s.press_part("Tabs", 0, 1usize);
    assert_eq!(
        (s.local("got"), s.local("runs")),
        (Value::str("b"), Value::Num(1.0))
    );
    s.press_part("Tabs", 0, 1usize);
    assert_eq!(
        s.local("runs"),
        Value::Num(1.0),
        "unbound, the same tab again"
    );
}

const TWO: &str = r#"<View version="0.1">
  <Accordion>
    <Section title="One"><Text>first body</Text></Section>
    <Section title="Two"><Text>second body</Text></Section>
  </Accordion>
  <Text>after</Text>
</View>"#;

fn trigger(i: usize) -> ElementId {
    ElementId::NamedInteger("trigger".into(), i as u64)
}

/// Which of the first `n` texts were drawn in the last frame.
fn drawn(s: &mut Shown, n: usize) -> Vec<bool> {
    (0..n).map(|i| s.is_drawn("Text", i)).collect()
}

/// Given an accordion of closed sections, when the reader presses the first header, then
/// its section opens and the header reports expanded; a second press closes it.
fn a_press_on_a_header_opens_and_closes_its_section() {
    let mut s = Shown::of(TWO);
    assert_eq!(drawn(&mut s, 2), [false, false]);
    s.press_part("Accordion", 0, trigger(0));
    assert_eq!(drawn(&mut s, 2), [true, false]);
    let open = s.snap_part("Accordion", 0, trigger(0)).expanded();
    assert_eq!(open, Some(true));
    s.press_part("Accordion", 0, trigger(0));
    assert_eq!(drawn(&mut s, 2), [false, false]);
    assert_eq!(
        s.snap_part("Accordion", 0, trigger(0)).expanded(),
        Some(false)
    );
}

/// Given an accordion of closed sections, when the reader moves the focus to the first
/// header and presses Enter, then Space, then its section opens on Enter and closes on
/// Space; Tab moves on to the second header, where Enter opens that section and closes the
/// first (without `multiple`).
fn enter_and_space_on_a_focused_header_open_and_close_it() {
    let mut s = Shown::of(TWO);
    s.tab();
    let focused = s
        .window(|w, _| w.elements())
        .into_iter()
        .find(|e| e.focused() == Some(true))
        .expect("a header has the focus");
    let head = s.snap_part("Accordion", 0, trigger(0)).bounds();
    assert!(head.intersects(&focused.bounds()), "the first header");
    s.key("enter");
    assert_eq!(drawn(&mut s, 2), [true, false], "Enter opens");
    s.key("space");
    assert_eq!(drawn(&mut s, 2), [false, false], "Space closes");
    s.key("enter");
    s.tab();
    s.key("enter");
    assert_eq!(drawn(&mut s, 2), [false, true], "one section at a time");
}

/// The element ID of the focusable title in the header of the `nth` section.
fn head(s: &mut Shown, nth: usize) -> ElementId {
    let ElementId::Name(v) = s.eid("Section", nth) else {
        panic!("a named element ID")
    };
    ElementId::Name(format!("head{}", &v[1..]).into())
}

/// Given an accordion of closed sections, when the reader presses the title inside a
/// header, then its section opens once (the press is the header's), and a second press
/// closes it.
fn a_press_on_the_title_toggles_its_section_once() {
    let mut s = Shown::of(TWO);
    let id = head(&mut s, 0);
    let t = id.clone();
    s.window(move |w, cx| w.click(t, cx));
    assert_eq!(drawn(&mut s, 2), [true, false], "opened once");
    s.window(move |w, cx| w.click(id, cx));
    assert_eq!(drawn(&mut s, 2), [false, false], "closed again");
}

/// Given an `Accordion multiple`, when the reader opens both sections from the keyboard,
/// then both stay open.
fn with_multiple_the_keys_keep_other_sections_open() {
    let mut s = Shown::of(TWO.replace("<Accordion>", "<Accordion multiple>"));
    s.tab();
    s.key("enter");
    s.tab();
    s.key("space");
    assert_eq!(drawn(&mut s, 2), [true, true]);
}

/// Given the reader opened the second section, when an edit changes the text after the
/// accordion and then a new section is added before the open one, then the section titled
/// "Two" is still the one open: open sections are kept by section, not by position.
fn the_open_section_follows_its_section_across_edits() {
    let mut s = Shown::of(TWO);
    s.press_part("Accordion", 0, trigger(1));
    let edit = |find: &str, replace: &str| Edit {
        find: find.into(),
        replace: replace.into(),
    };
    let e = edit("<Text>after</Text>", "<Text>later</Text>");
    s.update(|p, cx| p.apply_edits(&[e], cx)).expect("edit");
    assert_eq!(drawn(&mut s, 2), [false, true], "kept across an edit");
    let e = edit(
        r#"<Section title="Two">"#,
        r#"<Section title="New"><Text>new body</Text></Section><Section title="Two">"#,
    );
    s.update(|p, cx| p.apply_edits(&[e], cx)).expect("edit");
    assert_eq!(drawn(&mut s, 3), [false, false, true]);
    assert_eq!(s.shown("Text", 2), "second body");
    let open: Vec<_> = (0..3)
        .map(|i| s.snap_part("Accordion", 0, trigger(i)).expanded())
        .collect();
    assert_eq!(open, [Some(false), Some(false), Some(true)]);
}

/// Given a `View title="Budget"`, when it is drawn, then the title is the accessible name of
/// the view's root and `ViewPane::title` reads it, and no text in the view shows it.
fn the_title_names_the_view_and_is_not_drawn() {
    let mut s = Shown::of(r#"<View version="0.1" title=" Budget "><Text>Body</Text></View>"#);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(s.read(|p, _| p.title()), Some("Budget".to_string()));
    let root = s.snap("View", 0);
    assert_eq!(root.label(), Some("Budget"));
    assert_eq!(root.role(), Some(ui::Role::Group));
    assert_eq!(s.shown("Text", 0), "Body");
    let root = s.node("View", 0);
    assert_eq!(s.read(|p, _| p.shown(root).map(str::to_string)), None);
}

/// Given a title written as a formula over local state, when the state changes, then the
/// title follows it; given no title or a blank one, then there is none and the root has no
/// name.
fn a_title_follows_its_state_and_may_be_absent() {
    let mut s = Shown::of(
        r#"<View version="0.1" local={{ n: 2 }} title={"Cart (" + local.n + ")"}><Text>x</Text></View>"#,
    );
    assert_eq!(s.read(|p, _| p.title()), Some("Cart (2)".to_string()));
    s.set("local.n", Value::Num(3.0));
    assert_eq!(s.read(|p, _| p.title()), Some("Cart (3)".to_string()));
    assert_eq!(s.snap("View", 0).label(), Some("Cart (3)"));
    for src in [
        r#"<View version="0.1"><Text>x</Text></View>"#,
        r#"<View version="0.1" title="  "><Text>x</Text></View>"#,
    ] {
        let mut s = Shown::of(src);
        assert_eq!(s.read(|p, _| p.title()), None, "{src}");
        let eid = s.eid("View", 0);
        let root = s.window(move |w, _| w.try_find(eid));
        assert!(root.is_none_or(|r| r.label().is_none()), "{src}");
    }
}

/// Given a title that reads state and a button that has the keyboard focus, when the title
/// goes blank and comes back, then the button keeps the focus: the root keeps its element
/// ID, so what the controls below keep by it stays.
fn a_title_that_comes_and_goes_keeps_the_state_below() {
    let mut s = Shown::of(
        r#"<View version="0.1" local={{ t: "Notes" }} title={local.t}><Button>Save</Button></View>"#,
    );
    s.tab();
    assert_eq!(s.snap("Button", 0).focused(), Some(true), "focused");
    s.set("local.t", Value::str(""));
    assert_eq!(s.snap("Button", 0).focused(), Some(true), "no title");
    assert_eq!(s.snap("View", 0).label(), None);
    s.set("local.t", Value::str("Notes"));
    assert_eq!(s.snap("View", 0).label(), Some("Notes"));
    assert_eq!(s.snap("Button", 0).focused(), Some(true), "the title back");
}

fn main() {
    runner::run(
        "containers",
        &[
            (
                "tabs_on_change_runs_after_the_change_with_the_new_value",
                tabs_on_change_runs_after_the_change_with_the_new_value,
            ),
            (
                "tabs_on_change_waits_for_a_change",
                tabs_on_change_waits_for_a_change,
            ),
            (
                "a_press_on_a_header_opens_and_closes_its_section",
                a_press_on_a_header_opens_and_closes_its_section,
            ),
            (
                "enter_and_space_on_a_focused_header_open_and_close_it",
                enter_and_space_on_a_focused_header_open_and_close_it,
            ),
            (
                "a_press_on_the_title_toggles_its_section_once",
                a_press_on_the_title_toggles_its_section_once,
            ),
            (
                "with_multiple_the_keys_keep_other_sections_open",
                with_multiple_the_keys_keep_other_sections_open,
            ),
            (
                "the_open_section_follows_its_section_across_edits",
                the_open_section_follows_its_section_across_edits,
            ),
            (
                "the_title_names_the_view_and_is_not_drawn",
                the_title_names_the_view_and_is_not_drawn,
            ),
            (
                "a_title_follows_its_state_and_may_be_absent",
                a_title_follows_its_state_and_may_be_absent,
            ),
            (
                "a_title_that_comes_and_goes_keeps_the_state_below",
                a_title_that_comes_and_goes_keeps_the_state_below,
            ),
        ],
    );
}
