// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How the host presents views: the reading direction (for the app and per subtree), the
//! text scale and reduced motion, measured from what was drawn; and moving the items of a
//! `For reorder` by the keyboard and by dragging.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{Bounds, Pixels, point};
use views_gpui::{
    Direction, set_direction, set_reduce_motion, set_text_scale, style::enter_time, text_scale,
};

const PAD: f32 = 16.;

fn f(p: Pixels) -> f32 {
    f32::from(p)
}

#[track_caller]
fn near(a: f32, b: f32, what: &str) {
    assert!((a - b).abs() <= 1.0, "{what}: {a} is not {b}");
}

/// A text whose box is registered for measuring.
fn probe(label: &str) -> String {
    format!("<Text><Link>{label}</Link></Text>")
}

fn two_in_a_row(dir: &str) -> String {
    format!(
        "<View version=\"0.1\" {dir}><Row>{}{}</Row></View>",
        probe("One"),
        probe("Two")
    )
}

fn texts(s: &mut Shown) -> (Bounds<Pixels>, Bounds<Pixels>) {
    (s.bounds("Text", 0), s.bounds("Text", 1))
}

/// Given a view that says dir="rtl", when a row of two texts is drawn, then the first stands
/// at the right edge and the second to its left.
fn a_right_to_left_row_starts_at_the_right() {
    let mut s = Shown::of(two_in_a_row("dir=\"rtl\""));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let (a, b) = texts(&mut s);
    assert!(
        f(a.origin.x) > f(b.origin.x),
        "the first is right of the second"
    );
    near(
        f(a.right()),
        WIDTH - PAD,
        "the first ends at the right edge",
    );
}

/// Given a left-to-right row inside a right-to-left view, then it reads left to right.
fn a_left_to_right_part_inside_reads_left_to_right() {
    let src = format!(
        "<View version=\"0.1\" dir=\"rtl\"><Row dir=\"ltr\">{}{}</Row></View>",
        probe("One"),
        probe("Two")
    );
    let mut s = Shown::of(src);
    let (a, b) = texts(&mut s);
    assert!(f(a.origin.x) < f(b.origin.x), "left to right again");
    near(f(a.origin.x), PAD, "from the left edge");
}

/// Given the app's direction set right to left, when a view that says nothing is drawn,
/// then its rows start at the right; set back, they start at the left.
fn the_apps_direction_reaches_every_view() {
    let mut s = Shown::of(two_in_a_row(""));
    s.window(|_, cx| set_direction(Direction::Rtl, cx));
    let (a, b) = texts(&mut s);
    assert!(f(a.origin.x) > f(b.origin.x), "right to left");
    s.window(|_, cx| set_direction(Direction::Ltr, cx));
    let (a, b) = texts(&mut s);
    assert!(f(a.origin.x) < f(b.origin.x), "left to right");
    assert_eq!(Direction::of_locale("ar-EG"), Direction::Rtl);
    assert_eq!(Direction::of_locale("he"), Direction::Rtl);
    assert_eq!(Direction::of_locale("en-US"), Direction::Ltr);
}

/// Given a right-to-left column that aligns its children to the start, then a text stands
/// at the right edge.
fn a_right_to_left_start_is_the_right() {
    let src = format!(
        "<View version=\"0.1\" dir=\"rtl\"><Col align=\"start\">{}</Col></View>",
        probe("One")
    );
    let mut s = Shown::of(src);
    let a = s.bounds("Text", 0);
    near(f(a.right()), WIDTH - PAD, "at the right edge");
    assert!(f(a.origin.x) > WIDTH / 2., "not stretched across");
}

/// Given a column with a gap of four steps, when the text scale is 2, then the gap is twice
/// as wide and the texts twice as tall; at 1 again, they are as before.
fn the_text_scale_multiplies_every_size() {
    let src = format!(
        "<View version=\"0.1\"><Col class=\"gap-4\">{}{}</Col></View>",
        probe("One"),
        probe("Two")
    );
    let mut s = Shown::of(src);
    let (a, b) = texts(&mut s);
    let (gap, tall) = (f(b.top()) - f(a.bottom()), f(a.size.height));
    near(gap, 16., "four steps at 1");
    s.window(|_, cx| set_text_scale(2.0, cx));
    let (a2, b2) = texts(&mut s);
    near(f(b2.top()) - f(a2.bottom()), 32., "four steps at 2");
    assert!(
        f(a2.size.height) >= tall * 1.8,
        "text at 2: {} against {tall}",
        f(a2.size.height)
    );
    assert!(
        f(a2.right()) <= WIDTH - PAD + 1.,
        "the text still fits the pane"
    );
    s.window(|_, cx| set_text_scale(1.0, cx));
    let (a3, _) = texts(&mut s);
    near(f(a3.size.height), tall, "back at 1");
}

/// Given a scale out of range or not a number, then it is held to 50 to 300 percent, or 1.
fn the_text_scale_is_held_to_its_range() {
    let mut s = Shown::of(two_in_a_row(""));
    let scales = s.window(|_, cx| {
        let mut got = vec![];
        for want in [10.0, 0.1, f32::NAN, 1.5, 1.0] {
            set_text_scale(want, cx);
            got.push(text_scale(cx));
        }
        got
    });
    assert_eq!(scales, [3.0, 0.5, 1.0, 1.5, 1.0]);
}

fn list_view(extra: &str) -> String {
    format!(
        "<View version=\"0.1\" local={{{{ items: [\"a\", \"b\", \"c\"], to: -1 }}}}><Col><For each={{local.items}} {extra}><Text>{{item}}</Text></For></Col></View>"
    )
}

fn button_list() -> String {
    "<View version=\"0.1\" local={{ items: [\"a\", \"b\", \"c\"] }}><Col><For each={local.items}><Button>{item}</Button></For></Col></View>".to_string()
}

/// Given motion allowed, when a list is drawn, then it fades in with the theme's token and
/// is laid out as with motion reduced; reduced again, a fade takes no time.
fn motion_switches_live_and_a_fade_moves_nothing() {
    let mut s = Shown::of(button_list());
    let still: Vec<_> = (0..3).map(|i| item_box(&mut s, i)).collect();
    let time = s.window(|_, cx| {
        set_reduce_motion(false, cx);
        enter_time(cx)
    });
    assert!(!time.is_zero(), "a fade takes the token's time");
    let moving: Vec<_> = (0..3).map(|i| item_box(&mut s, i)).collect();
    assert_eq!(still, moving, "the fade moves nothing");
    let time = s.window(|_, cx| {
        set_reduce_motion(true, cx);
        enter_time(cx)
    });
    assert!(time.is_zero(), "reduced, a fade is instant");
}

/// The box of the button that shows item `i`.
fn item_box(s: &mut Shown, i: usize) -> Bounds<Pixels> {
    let want = ["a", "b", "c"][i];
    let all = s.window(|w, _| w.elements());
    all.into_iter()
        .find(|e| e.label() == Some(want))
        .unwrap_or_else(|| panic!("no button {want}"))
        .bounds()
}

/// The box of the reorderable item whose label starts with `name`.
fn grip(s: &mut Shown, name: &str) -> Bounds<Pixels> {
    let all = s.window(|w, _| w.elements());
    let at = format!("{name}, ");
    all.into_iter()
        .find(|e| e.label().is_some_and(|l| l.starts_with(&at)))
        .unwrap_or_else(|| panic!("no item {name}"))
        .bounds()
}

fn items(s: &mut Shown) -> Vec<String> {
    match s.local("items") {
        Value::List(l) => l.iter().map(Value::to_text).collect(),
        v => panic!("not a list: {v:?}"),
    }
}

/// Given a list the reader may reorder, when the first item has the focus and alt+down is
/// pressed twice, then it moves to the end and onReorder hears each move; alt+up moves it
/// back one.
fn the_keyboard_moves_a_focused_item() {
    let mut s = Shown::of(list_view(
        "reorder key={item} onReorder={set(local.to, event.to)}",
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    s.tab();
    s.key("alt-down");
    assert_eq!(items(&mut s), ["b", "a", "c"]);
    assert_eq!(s.local("to"), Value::Num(1.));
    s.key("alt-down");
    assert_eq!(items(&mut s), ["b", "c", "a"]);
    s.key("alt-down");
    assert_eq!(items(&mut s), ["b", "c", "a"], "the last stays last");
    s.key("alt-up");
    assert_eq!(items(&mut s), ["b", "a", "c"]);
    assert_eq!(s.local("to"), Value::Num(1.));
}

/// Given a list the reader may reorder, when the first item is dragged onto the last, then
/// it takes the last place; dropped on itself, nothing moves.
fn dragging_an_item_onto_another_moves_it_there() {
    let mut s = Shown::of(list_view("reorder"));
    let (from, to) = (grip(&mut s, "a").center(), grip(&mut s, "c").center());
    s.window(move |w, cx| w.drag(from, to, cx));
    assert_eq!(items(&mut s), ["b", "c", "a"]);
    let at = grip(&mut s, "b").center();
    let near_by = point(at.x + ui::px(2.), at.y);
    s.window(move |w, cx| w.drag(at, near_by, cx));
    assert_eq!(items(&mut s), ["b", "c", "a"], "dropped on itself");
}

/// Given a list whose each names no state, when an item is moved, then nothing moves and
/// the view is told why.
fn a_list_that_is_no_state_says_it_cannot_move() {
    let src = "<View version=\"0.1\"><Col><For each={[\"a\", \"b\"]} reorder><Text>{item}</Text></For></Col></View>";
    let mut s = Shown::of(src);
    s.tab();
    s.key("alt-down");
    assert!(s.codes().iter().any(|c| c == "bad-bind"), "{:?}", s.codes());
}

/// Given every component's example, when each is drawn right to left, at 200 percent and
/// with motion allowed, then none fails and none reports a problem it does not report as
/// drawn by default.
fn every_component_holds_in_every_presentation() {
    for c in views_catalog::COMPONENTS.iter() {
        let body = if c.tag == "View" { "" } else { c.example };
        let mut s = Shown::of(format!("<View version=\"0.1\">{body}</View>"));
        let mut plain = s.codes();
        s.window(|_, cx| {
            set_direction(Direction::Rtl, cx);
            set_text_scale(2.0, cx);
            set_reduce_motion(false, cx);
        });
        let mut shown = s.codes();
        s.window(|_, cx| {
            set_direction(Direction::Ltr, cx);
            set_text_scale(1.0, cx);
            set_reduce_motion(true, cx);
        });
        plain.sort();
        shown.sort();
        assert_eq!(plain, shown, "{}", c.tag);
    }
}

/// Arrows and chevrons that point along the line point the other way right to left; other
/// icons, and arrows that point up or down, do not.
fn pointing_icons_are_mirrored() {
    use views_gpui::style::mirrored;
    assert_eq!(mirrored("arrow-right").as_deref(), Some("arrow-left"));
    assert_eq!(mirrored("chevron-left").as_deref(), Some("chevron-right"));
    assert_eq!(mirrored("chevron-up"), None);
    assert_eq!(mirrored("user"), None);
    assert_eq!(mirrored("align-left"), None, "not a pointer");
}

fn main() {
    runner::run(
        "presentation",
        &[
            (
                "a_right_to_left_row_starts_at_the_right",
                a_right_to_left_row_starts_at_the_right,
            ),
            (
                "a_left_to_right_part_inside_reads_left_to_right",
                a_left_to_right_part_inside_reads_left_to_right,
            ),
            (
                "the_apps_direction_reaches_every_view",
                the_apps_direction_reaches_every_view,
            ),
            (
                "a_right_to_left_start_is_the_right",
                a_right_to_left_start_is_the_right,
            ),
            (
                "the_text_scale_multiplies_every_size",
                the_text_scale_multiplies_every_size,
            ),
            (
                "the_text_scale_is_held_to_its_range",
                the_text_scale_is_held_to_its_range,
            ),
            (
                "motion_switches_live_and_a_fade_moves_nothing",
                motion_switches_live_and_a_fade_moves_nothing,
            ),
            (
                "the_keyboard_moves_a_focused_item",
                the_keyboard_moves_a_focused_item,
            ),
            (
                "dragging_an_item_onto_another_moves_it_there",
                dragging_an_item_onto_another_moves_it_there,
            ),
            ("pointing_icons_are_mirrored", pointing_icons_are_mirrored),
            (
                "every_component_holds_in_every_presentation",
                every_component_holds_in_every_presentation,
            ),
            (
                "a_list_that_is_no_state_says_it_cannot_move",
                a_list_that_is_no_state_says_it_cannot_move,
            ),
        ],
    );
}
