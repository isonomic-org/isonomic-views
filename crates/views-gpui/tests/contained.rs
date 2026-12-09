// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A contained pane draws every popup inside its own bounds: a pane smaller than the window and
//! placed away from its corner opens popovers, menus, tooltips, lists, calendars, dialogs,
//! questions and notifications near its edges, and not one pixel outside the pane changes.
//! The popups take the keys, and are placed again when the pane moves.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod contained_support;
mod runner;

use contained_support::{Shown, changed, stays_inside};
use ui::{InputEvent, point, px};
use views_gpui::{Value, ViewPane};

const SRC: &str = r#"<View version="0.1" local={{ p: false, d: false, pick: "a", many: [], one: null, picked: "", inner: "x", dsel: "a", keys: 0 }} onKey={set(local.keys, local.keys + 1)}>
  <Col gap="2">
    <Row justify="between">
      <Menu label="Actions">
        <MenuItem label="First action of the menu" onClick={set(local.picked, "first")} />
        <MenuItem label="Second action of the menu" onClick={set(local.picked, "second")} />
        <MenuItem label="Third action of the menu" onClick={set(local.picked, "third")} />
      </Menu>
      <Tooltip text="A tooltip whose words run on for a good while past the edge"><Button>Info</Button></Tooltip>
    </Row>
    <Select bind={local.pick} options={["a", "b", "c", "d", "e", "f", "g", "h"]} />
    <Row justify="end">
      <Popover label="Details" bind={local.p}>
        <Text>A popover body with a few words in it.</Text>
        <Select bind={local.inner} options={["x", "y", "z"]} />
      </Popover>
    </Row>
    <Row gap="2">
      <Button onClick={confirm("Delete the draft?")}>Ask</Button>
      <Button onClick={notify("Saved the draft to the shared folder")}>Tell</Button>
    </Row>
    <Select multiple bind={local.many} options={["one", "two", "three", "four"]} />
    <Combobox bind={local.one} options={["north", "south", "east", "west"]} />
    <Dialog bind={local.d} title="A dialog">
      <Text>Its body.</Text>
      <Select bind={local.dsel} options={["a", "b", "c"]} />
    </Dialog>
  </Col>
</View>"#;

const FIELDS: &str = r#"<View version="0.1" local={{ name: "", d: null, dt: null, t: "" }}>
  <Col gap="2">
    <TextField bind={local.name} />
    <DatePicker bind={local.d} />
    <DatePicker bind={local.dt} time />
    <TimePicker bind={local.t} />
  </Col>
</View>"#;

const CHART: &str = r#"<View version="0.1" local={{ rows: [{m: "Jan", v: 3}, {m: "Feb", v: 5}, {m: "Mar", v: 4}] }}>
  <Col gap="2">
    <Chart type="bar" label="Sales" data={local.rows} x="m" y={["v"]} height="sm" />
    <For each={range(0, 30)} as="i"><Text>Line {i}</Text></For>
  </Col>
</View>"#;

fn a_menu_opens_inside_the_pane_and_is_chosen_with_the_keys() {
    let mut s = stays_inside(SRC, "menu", |s| s.click("Menu", 0));
    assert_eq!(s.popups(), 1, "the menu is open");
    s.press("down");
    s.press("enter");
    assert_eq!(s.get("local.picked"), Value::str("second"));
    assert_eq!(s.popups(), 0, "choosing closes the menu");
}

fn escape_closes_a_list() {
    let mut s = stays_inside(SRC, "select list", |s| s.click("Select", 0));
    assert_eq!(s.popups(), 1);
    s.press("escape");
    assert_eq!(s.popups(), 0);
    assert_eq!(s.get("local.pick"), Value::str("a"), "nothing was chosen");
}

fn a_popover_at_the_pane_edge_opens_inside_it() {
    let mut s = stays_inside(SRC, "popover", |s| s.set("local.p", Value::Bool(true)));
    assert_eq!(s.popups(), 1);
    let mut s2 = stays_inside(SRC, "popover", |s| s.click("Popover", 0));
    assert_eq!(s2.popups(), 1);
    s2.press("escape");
    assert_eq!(s2.popups(), 0, "Escape closes the popover");
}

fn a_list_inside_a_popover_keeps_the_popover_open() {
    let mut s = stays_inside(SRC, "list over a popover", |s| {
        s.set("local.p", Value::Bool(true));
        s.click("Select", 1);
    });
    assert_eq!(s.popups(), 2, "the popover and its list");
    s.press("down");
    s.press("enter");
    assert_eq!(s.get("local.inner"), Value::str("y"));
    assert_eq!(s.popups(), 1, "the popover stays open");
    assert_eq!(s.get("local.p"), Value::Bool(true));
}

fn a_tooltip_at_the_pane_edge_shows_inside_it() {
    let mut s = stays_inside(SRC, "tooltip", |s| s.hover("Button", 0));
    assert_eq!(s.popups(), 1, "the tooltip is drawn");
}

fn several_choices_and_a_combobox_open_inside() {
    let mut s = stays_inside(SRC, "multiple select list", |s| s.click("Select", 2));
    assert_eq!(s.popups(), 1);
    s.press("enter");
    assert_eq!(s.get("local.many"), Value::list(vec![Value::str("one")]));
    assert_eq!(s.popups(), 1, "a choice of several stays open");
    let mut s = stays_inside(SRC, "combobox list", |s| s.click("Combobox", 0));
    assert_eq!(s.popups(), 1);
}

fn a_dialog_covers_only_the_pane_and_keeps_the_focus() {
    let mut s = stays_inside(SRC, "dialog", |s| s.set("local.d", Value::Bool(true)));
    assert_eq!(s.with_pane(|p| p.open_dialogs()), 1);
    for _ in 0..4 {
        s.press("tab");
    }
    s.press("a");
    assert_eq!(s.get("local.keys"), Value::Num(0.0), "the view's keys wait");
    // Escape reaches the dialog: the focus stayed inside it.
    s.press("escape");
    assert_eq!(s.with_pane(|p| p.open_dialogs()), 0);
    assert_eq!(s.get("local.d"), Value::Bool(false));
}

fn a_list_inside_a_dialog_is_drawn_above_it() {
    let mut s = Shown::with(SRC, true, false);
    s.set("local.d", Value::Bool(true));
    let before = s.pixels();
    s.click("Select", 3);
    let after = s.pixels();
    let (outside, inside) = changed(&before, &after, 0.);
    assert!(
        inside > 0 && outside == 0,
        "{outside} outside, {inside} inside"
    );
    assert_eq!(s.popups(), 1, "the list is open over the dialog");
    s.press("down");
    s.press("enter");
    assert_eq!(s.get("local.dsel"), Value::str("b"));
    assert_eq!(
        s.with_pane(|p| p.open_dialogs()),
        1,
        "the dialog stays open"
    );
}

fn a_question_and_a_notification_stay_inside() {
    let mut s = stays_inside(SRC, "question", |s| s.click("Button", 1));
    assert!(s.with_pane(|p| p.runtime().asking().is_some()));
    s.press("escape");
    assert!(
        s.with_pane(|p| p.runtime().asking().is_none()),
        "Escape declines"
    );
    let mut s = stays_inside(SRC, "notification", |s| s.click("Button", 2));
    assert_eq!(s.with_pane(|p| p.contained_notes_shown()), 1);
}

fn a_date_picker_calendar_opens_inside_the_pane() {
    let mut s = stays_inside(FIELDS, "calendar", |s| s.click("DatePicker", 0));
    assert_eq!(s.popups(), 1);
    s.press("escape");
    assert_eq!(s.popups(), 0);
    let mut s = stays_inside(FIELDS, "calendar with a time", |s| s.click("DatePicker", 1));
    assert_eq!(s.popups(), 1);
}

fn a_time_picker_opens_nothing_and_takes_keys() {
    let mut s = stays_inside(FIELDS, "time field", |s| {
        s.cx.update_window(s.h, |_, window, cx| {
            ui::test::TestWindowExt::click(window, "hour", cx)
        })
        .expect("click");
        s.press("up");
    });
    assert_eq!(s.popups(), 0, "no list opens");
    let t = s.get("local.t");
    assert!(
        t.as_str().is_some_and(|t| t.len() == 5),
        "the typed field set a time: {t:?}"
    );
}

/// A right click on the text field, near its end.
fn right_click_the_text_field(s: &mut Shown) {
    s.cx.update_window(s.h, |_, window, cx| {
        let options = ui::test::ClickOptions::new()
            .with_button(ui::MouseButton::Right)
            .with_offset(point(px(280.), px(12.)));
        ui::test::TestWindowExt::click_with_options(window, "input-state", options, cx)
    })
    .expect("right click");
    s.frames();
}

fn a_text_field_right_click_opens_no_menu_outside() {
    stays_inside(FIELDS, "text field", right_click_the_text_field);
}

/// Without containment the right click opens the field's menu, and it reaches past the pane:
/// the check above can fail.
fn an_uncontained_text_field_menu_reaches_past_the_pane() {
    let mut s = Shown::with(FIELDS, false, false);
    let before = s.pixels();
    right_click_the_text_field(&mut s);
    let after = s.pixels();
    let (outside, _) = changed(&before, &after, 0.);
    assert!(outside > 0, "the field's menu is drawn over the window");
}

fn a_popup_is_placed_again_when_the_pane_moves() {
    let mut s = Shown::with(SRC, true, false);
    s.set("local.p", Value::Bool(true));
    // The frame that sees the move asks for another, which places the popover again: no frame
    // is drawn here but the ones the window asks for itself.
    s.move_pane(60.);
    s.cx.run_until_parked();
    let moved = s.capture();
    let mut fresh = Shown::at(SRC, true, false, 60.);
    fresh.set("local.p", Value::Bool(true));
    let placed = fresh.pixels();
    assert_eq!(
        changed(&moved, &placed, 60.),
        (0, 0),
        "the moved popover is where a fresh one opens"
    );
}

fn a_chart_shows_no_hover_box_and_the_wheel_still_scrolls() {
    let mut s = Shown::with(CHART, true, false);
    let before = s.pixels();
    let at = point(
        px(contained_support::PANE.0 + 120.),
        px(contained_support::PANE.1 + 60.),
    );
    s.send(
        ui::MouseMoveEvent {
            position: at,
            ..Default::default()
        }
        .to_platform_input(),
    );
    let hovered = s.pixels();
    assert_eq!(changed(&before, &hovered, 0.), (0, 0), "no hover box");
    s.send(
        ui::ScrollEvent {
            position: at,
            delta: ui::ScrollDelta::Pixels(point(px(0.), px(-120.))),
            ..Default::default()
        }
        .to_platform_input(),
    );
    let scrolled = s.pixels();
    let (outside, inside) = changed(&hovered, &scrolled, 0.);
    assert!(
        inside > 0 && outside == 0,
        "the pane scrolled: {inside} inside"
    );
}

fn the_app_can_contain_a_pane_the_host_does_not() {
    let mut s = Shown::with(SRC, false, true);
    assert!(s.with_pane(|p| p.contained()));
    let before = s.pixels();
    s.set("local.p", Value::Bool(true));
    let after = s.pixels();
    let (outside, inside) = changed(&before, &after, 0.);
    assert!(
        inside > 0 && outside == 0,
        "{outside} outside, {inside} inside"
    );
}

fn the_app_cannot_turn_off_what_the_host_requires() {
    let mut s = Shown::with(SRC, true, false);
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.update(cx, |p, cx| p.set_contained(false, cx)));
    assert!(s.with_pane(|p| p.contained()));
}

fn a_pane_is_contained_by_default() {
    assert!(ViewPane::new(SRC).contained());
}

/// Without containment the same popover reaches past the pane: the check above can fail.
fn an_uncontained_popover_reaches_past_the_pane() {
    let mut s = Shown::with(SRC, false, false);
    assert!(!s.with_pane(|p| p.contained()));
    let before = s.pixels();
    s.set("local.p", Value::Bool(true));
    let after = s.pixels();
    let (outside, _) = changed(&before, &after, 0.);
    assert!(
        outside > 0,
        "the library's popover is drawn over the window"
    );
}

const MOVING: &str = r#"<View version="0.1" local={{ p: false, more: false }}>
  <Col gap="2">
    <If when={local.more}><Text>One more line</Text><Text>And another</Text><Text>And a third</Text></If>
    <Popover label="Details" bind={local.p}><Text>A popover body.</Text></Popover>
  </Col>
</View>"#;

const NESTED: &str = r#"<View version="0.1" local={{ d1: false, d2: false, s: "a" }}>
  <Dialog bind={local.d1} title="Outer">
    <Select bind={local.s} options={["a", "b"]} />
  </Dialog>
  <Dialog bind={local.d2} title="Inner"><Text>On top.</Text></Dialog>
</View>"#;

const TALL: &str = r#"<View version="0.1" local={{ d: false }}>
  <Dialog bind={local.d} title="A long dialog">
    <For each={range(0, 40)} as="i"><Text>Line {i} of the dialog</Text></For>
  </Dialog>
</View>"#;

const WORDS: &str = r#"<View version="0.1" local={{ name: "some words in a field" }}>
  <Col gap="2">
    <TextField bind={local.name} />
    <Text>Plain words a reader could select by holding a finger on them</Text>
  </Col>
</View>"#;

fn frames_drawn(s: &mut Shown) -> u64 {
    s.with_pane(|p| p.frames())
}

/// A popup's opener moved inside the pane (content above it grew): the frame that sees it asks
/// for the one that places the popup again. With no popup open, nothing more is asked for.
fn a_moved_opener_asks_for_the_frame_that_places_its_popup() {
    let mut s = Shown::with(MOVING, true, false);
    let before = frames_drawn(&mut s);
    s.set("local.more", Value::Bool(true));
    assert_eq!(frames_drawn(&mut s) - before, 1, "no popup: one frame");
    s.set("local.more", Value::Bool(false));
    s.set("local.p", Value::Bool(true));
    let before = frames_drawn(&mut s);
    s.set("local.more", Value::Bool(true));
    assert!(
        frames_drawn(&mut s) - before >= 2,
        "the moved opener asked for another frame"
    );
}

fn a_moved_opener_takes_its_popup_along() {
    let mut s = Shown::with(MOVING, true, false);
    s.set("local.p", Value::Bool(true));
    s.set("local.more", Value::Bool(true));
    let moved = s.pixels();
    let mut fresh = Shown::with(MOVING, true, false);
    fresh.set("local.more", Value::Bool(true));
    fresh.set("local.p", Value::Bool(true));
    let placed = fresh.pixels();
    assert_eq!(
        changed(&moved, &placed, 0.),
        (0, 0),
        "the popover is where it opens beside the moved opener"
    );
}

/// Escape on a list inside a dialog gives the focus back to the dialog: Tab stays inside it
/// and a second Escape closes it.
fn the_focus_goes_back_to_where_a_popup_was_opened() {
    let mut s = Shown::with(NESTED, true, false);
    s.set("local.d1", Value::Bool(true));
    s.click("Select", 0);
    assert_eq!(s.popups(), 1);
    s.press("escape");
    assert_eq!(s.popups(), 0);
    s.press("tab");
    s.press("tab");
    s.press("escape");
    assert_eq!(
        s.get("local.d1"),
        Value::Bool(false),
        "the dialog had the focus"
    );
    // A list in a popover: Escape closes the list and the popover keeps the focus.
    let mut s = Shown::with(SRC, true, false);
    s.click("Popover", 0);
    s.click("Select", 1);
    assert_eq!(s.popups(), 2);
    s.press("escape");
    assert_eq!(s.popups(), 1, "the popover stays");
    s.press("escape");
    assert_eq!(s.popups(), 0, "the popover had the focus");
}

/// Closing the inner of two dialogs gives the focus to the outer one.
fn closing_the_inner_dialog_focuses_the_outer() {
    let mut s = Shown::with(NESTED, true, false);
    s.set("local.d1", Value::Bool(true));
    s.set("local.d2", Value::Bool(true));
    assert_eq!(s.with_pane(|p| p.open_dialogs()), 2);
    s.press("escape");
    assert_eq!(s.get("local.d2"), Value::Bool(false));
    s.press("escape");
    assert_eq!(
        s.get("local.d1"),
        Value::Bool(false),
        "the outer dialog had the focus"
    );
}

/// A dialog taller than the pane stays inside it and its body scrolls.
fn a_tall_dialog_scrolls_inside_the_pane() {
    let mut s = stays_inside(TALL, "tall dialog", |s| s.set("local.d", Value::Bool(true)));
    let before = s.pixels();
    let at = point(
        px(contained_support::PANE.0 + 170.),
        px(contained_support::PANE.1 + 200.),
    );
    s.send(
        ui::ScrollEvent {
            position: at,
            delta: ui::ScrollDelta::Pixels(point(px(0.), px(-200.))),
            ..Default::default()
        }
        .to_platform_input(),
    );
    let after = s.pixels();
    let (outside, inside) = changed(&before, &after, 0.);
    assert!(
        inside > 0 && outside == 0,
        "the body scrolled: {inside} inside"
    );
}

/// Hold a finger on the text field and on the text under it.
fn long_press_the_words(s: &mut Shown) {
    let field =
        s.cx.update_window(s.h, |_, window, _| {
            ui::test::TestWindowExt::find(window, "input-state").bounds()
        })
        .expect("field");
    let at_field = field.origin + point(px(30.), field.size.height / 2.);
    let at_text = field.origin + point(px(30.), field.size.height + px(18.));
    for at in [at_field, at_text] {
        s.send(
            ui::MouseMoveEvent {
                position: at,
                ..Default::default()
            }
            .to_platform_input(),
        );
        for phase in [ui::TouchPhase::Started, ui::TouchPhase::Ended] {
            s.send(
                ui::LongPressEvent {
                    phase,
                    start_position: at,
                    position: at,
                }
                .to_platform_input(),
            );
        }
    }
}

/// What a long press left: a touch selection in the field, and in the window's text.
fn touch_selections(s: &mut Shown) -> (bool, bool) {
    let pane = s.pane.clone();
    s.cx.update_window(s.h, |_, window, cx| {
        let p = pane.read(cx);
        let field = p
            .find("TextField")
            .and_then(|id| p.input(id))
            .is_some_and(|i| i.read(cx).touch_selection().is_some());
        let text = ui::base::TextSelection::touch_selection(window, cx).is_some();
        (field, text)
    })
    .expect("window")
}

/// A long press in a contained pane selects no text, so no touch handles or edit menu are
/// placed by the window; outside containment the same press selects in the field. (The pane
/// holds back every long press inside it before a field or the window's text selection sees
/// it, so one check covers both.)
fn a_long_press_opens_no_touch_menu_in_the_pane() {
    let mut s = Shown::with(WORDS, true, false);
    long_press_the_words(&mut s);
    assert_eq!(touch_selections(&mut s), (false, false));
    let mut s = Shown::with(WORDS, false, false);
    long_press_the_words(&mut s);
    let (field, _) = touch_selections(&mut s);
    assert!(field, "the press selects in the field without containment");
}

fn main() {
    runner::run(
        "contained",
        &[
            (
                "a_menu_opens_inside_the_pane_and_is_chosen_with_the_keys",
                a_menu_opens_inside_the_pane_and_is_chosen_with_the_keys,
            ),
            ("escape_closes_a_list", escape_closes_a_list),
            (
                "a_popover_at_the_pane_edge_opens_inside_it",
                a_popover_at_the_pane_edge_opens_inside_it,
            ),
            (
                "a_list_inside_a_popover_keeps_the_popover_open",
                a_list_inside_a_popover_keeps_the_popover_open,
            ),
            (
                "a_tooltip_at_the_pane_edge_shows_inside_it",
                a_tooltip_at_the_pane_edge_shows_inside_it,
            ),
            (
                "several_choices_and_a_combobox_open_inside",
                several_choices_and_a_combobox_open_inside,
            ),
            (
                "a_dialog_covers_only_the_pane_and_keeps_the_focus",
                a_dialog_covers_only_the_pane_and_keeps_the_focus,
            ),
            (
                "a_list_inside_a_dialog_is_drawn_above_it",
                a_list_inside_a_dialog_is_drawn_above_it,
            ),
            (
                "a_question_and_a_notification_stay_inside",
                a_question_and_a_notification_stay_inside,
            ),
            (
                "a_date_picker_calendar_opens_inside_the_pane",
                a_date_picker_calendar_opens_inside_the_pane,
            ),
            (
                "a_time_picker_opens_nothing_and_takes_keys",
                a_time_picker_opens_nothing_and_takes_keys,
            ),
            (
                "a_text_field_right_click_opens_no_menu_outside",
                a_text_field_right_click_opens_no_menu_outside,
            ),
            (
                "an_uncontained_text_field_menu_reaches_past_the_pane",
                an_uncontained_text_field_menu_reaches_past_the_pane,
            ),
            (
                "a_popup_is_placed_again_when_the_pane_moves",
                a_popup_is_placed_again_when_the_pane_moves,
            ),
            (
                "a_chart_shows_no_hover_box_and_the_wheel_still_scrolls",
                a_chart_shows_no_hover_box_and_the_wheel_still_scrolls,
            ),
            (
                "a_moved_opener_asks_for_the_frame_that_places_its_popup",
                a_moved_opener_asks_for_the_frame_that_places_its_popup,
            ),
            (
                "a_moved_opener_takes_its_popup_along",
                a_moved_opener_takes_its_popup_along,
            ),
            (
                "the_focus_goes_back_to_where_a_popup_was_opened",
                the_focus_goes_back_to_where_a_popup_was_opened,
            ),
            (
                "closing_the_inner_dialog_focuses_the_outer",
                closing_the_inner_dialog_focuses_the_outer,
            ),
            (
                "a_tall_dialog_scrolls_inside_the_pane",
                a_tall_dialog_scrolls_inside_the_pane,
            ),
            (
                "a_long_press_opens_no_touch_menu_in_the_pane",
                a_long_press_opens_no_touch_menu_in_the_pane,
            ),
            (
                "the_app_can_contain_a_pane_the_host_does_not",
                the_app_can_contain_a_pane_the_host_does_not,
            ),
            (
                "the_app_cannot_turn_off_what_the_host_requires",
                the_app_cannot_turn_off_what_the_host_requires,
            ),
            (
                "a_pane_is_contained_by_default",
                a_pane_is_contained_by_default,
            ),
            (
                "an_uncontained_popover_reaches_past_the_pane",
                an_uncontained_popover_reaches_past_the_pane,
            ),
        ],
    );
}
