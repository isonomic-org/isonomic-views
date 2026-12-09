// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The props of the overlay and feedback components in a hidden window: a tooltip with no
//! text shows nothing, the size of a popover's button and of a spinner, a disabled menu and
//! a disabled menu item, and the icon and colours of each callout tone.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;
mod theme_support;

use std::time::Duration;

use field_support::*;
use ui::{
    Bounds, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, PlatformInput, Role,
};

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// A hash of the window's pixels: two windows drawn alike give the same number.
fn picture(s: &mut Shown) -> u64 {
    s.frames();
    let img = s.cx.capture_screenshot(s.h).expect("capture");
    img.pixels().fold(17u64, |h, p| {
        h.wrapping_mul(1_000_003)
            .wrapping_add(u64::from(u32::from_le_bytes(p.0)))
    })
}

/// Move the fake clock past the tooltip delay; nothing waits on a real timer.
fn wait(s: &mut Shown) {
    s.cx.advance_clock(Duration::from_secs(2));
    s.cx.run_until_parked();
    s.frames();
}

/// The bounds of the button the `nth` `tag` node draws (a Button, a Menu or a Popover).
fn bounds(s: &mut Shown, tag: &str, nth: usize) -> Bounds<Pixels> {
    let id = s.eid(tag, nth);
    s.window(|window, _| window.find(id).bounds())
}

/// A press and release of the left button at the centre of `at`, as a pointer makes it.
fn press_at(s: &mut Shown, at: Bounds<Pixels>) {
    let position = at.center();
    let down = PlatformInput::MouseDown(MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    });
    let up = PlatformInput::MouseUp(MouseUpEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::default(),
        click_count: 1,
    });
    for e in [down, up] {
        s.window(|window, cx| {
            window.dispatch_event(e, cx);
        });
    }
}

/// A tooltip whose text is empty or blank shows nothing when the pointer rests on its child:
/// the window looks the same after the delay as before it. A tooltip with text does show,
/// so the comparison sees a tooltip when there is one.
fn a_tooltip_with_no_text_shows_nothing() {
    for (text, shows) in [
        ("\"Saves the row\"", true),
        ("\"\"", false),
        ("\"  \"", false),
    ] {
        let mut s = Shown::of(view(
            "n: 0",
            &format!("<Tooltip text={text}><Button>Save</Button></Tooltip>"),
        ));
        assert_eq!(s.codes(), Vec::<String>::new(), "{text}");
        let id = s.eid("Button", 0);
        s.window(|window, cx| window.hover(id, cx));
        let before = picture(&mut s);
        wait(&mut s);
        let after = picture(&mut s);
        assert_eq!(before != after, shows, "text {text}");
    }
}

/// A popover's `size` sets the height of its button: sm, md (also with no size) and lg grow
/// in that order.
fn popover_size_sets_the_buttons_height() {
    let mut s = Shown::of(view(
        "n: 0",
        r#"<Popover label="More" size="sm"><Text>a</Text></Popover>
           <Popover label="More" size="md"><Text>a</Text></Popover>
           <Popover label="More"><Text>a</Text></Popover>
           <Popover label="More" size="lg"><Text>a</Text></Popover>"#,
    ));
    assert_eq!(s.codes(), Vec::<String>::new());
    let h: Vec<_> = (0..4)
        .map(|i| bounds(&mut s, "Popover", i).size.height)
        .collect();
    assert!(h[0] < h[1] && h[1] < h[3], "{h:?}");
    assert_eq!(h[1], h[2], "md is the default");
}

/// A spinner's `size` sets the room it takes: a button after it in a row starts further
/// right for sm, md (also with no size) and lg in that order.
fn spinner_size_sets_its_room() {
    let start = |size: &str| {
        let mut s = Shown::of(view(
            "n: 0",
            &format!("<Row><Spinner {size} /><Button>After</Button></Row>"),
        ));
        assert_eq!(s.codes(), Vec::<String>::new(), "{size}");
        bounds(&mut s, "Button", 0).left()
    };
    let (sm, md, none, lg) = (
        start("size=\"sm\""),
        start("size=\"md\""),
        start(""),
        start("size=\"lg\""),
    );
    assert!(sm < md && md < lg, "sm {sm:?} md {md:?} lg {lg:?}");
    assert_eq!(md, none, "md is the default");
}

const MENUS: &str = r#"<Menu label="Actions">
    <MenuItem label="First" onClick={set(local.picked, "first")} />
    <MenuItem label="Never" disabled onClick={set(local.picked, "never")} />
    <MenuItem label="Third" onClick={set(local.picked, "third")} />
  </Menu>
  <Menu label="Off" disabled><MenuItem label="One" onClick={set(local.picked, "off")} /></Menu>
  <Menu label="Later" disabled={local.off}><MenuItem label="Two" onClick={set(local.picked, "two")} /></Menu>"#;

fn open_menus(s: &mut Shown) -> usize {
    s.window(|window, _| window.find_all_by_role(Role::Menu).len())
}

fn items(s: &mut Shown) -> Vec<ElementSnapshot> {
    s.window(|window, _| window.find_all_by_role(Role::MenuItem))
}

/// A disabled menu, by the bare prop or by a formula, draws its button disabled, and neither
/// a press nor the keys open it or run an item; enabled again, it opens.
fn a_disabled_menu_reads_disabled_and_opens_nothing() {
    let mut s = Shown::of(view("picked: \"\", off: true", MENUS));
    assert_eq!(s.codes(), Vec::<String>::new());
    for nth in [1, 2] {
        let id = s.eid("Menu", nth);
        assert_eq!(
            s.window(|window, _| window.find(id.clone()).disabled()),
            Some(true),
            "menu {nth}"
        );
        s.window(|window, cx| window.click(id, cx));
        assert_eq!(open_menus(&mut s), 0, "menu {nth} opened");
        s.window(|window, cx| window.press("down", cx));
        s.window(|window, cx| window.press("enter", cx));
        assert_eq!(s.local("picked"), Value::str(""), "menu {nth}");
    }
    s.set("local.off", Value::Bool(false));
    let id = s.eid("Menu", 2);
    s.window(|window, cx| window.click(id, cx));
    assert_eq!(open_menus(&mut s), 1, "enabled again, it opens");
}

/// A disabled item stays in the open menu, a press on it runs nothing and leaves the menu
/// open, and the arrow keys pass over it to the next item.
fn a_disabled_item_cannot_be_chosen() {
    let mut s = Shown::of(view("picked: \"\", off: true", MENUS));
    let id = s.eid("Menu", 0);
    s.window(|window, cx| window.click(id.clone(), cx));
    let labels: Vec<_> = items(&mut s)
        .iter()
        .filter_map(|i| i.label().map(str::to_string))
        .collect();
    assert_eq!(labels, ["First", "Never", "Third"]);
    let never = items(&mut s)
        .into_iter()
        .find(|i| i.label() == Some("Never"))
        .expect("the disabled item");
    press_at(&mut s, never.bounds());
    assert_eq!(s.local("picked"), Value::str(""));
    assert_eq!(open_menus(&mut s), 1, "the menu stays open");
    s.window(|window, cx| window.press("escape", cx));
    s.window(|window, cx| window.click(id, cx));
    for key in ["down", "down", "enter"] {
        s.window(|window, cx| window.press(key, cx));
    }
    assert_eq!(s.local("picked"), Value::str("third"));
}

/// The picture of a window showing one callout.
fn callout(props: &str) -> u64 {
    let mut s = Shown::of(view(
        "n: 0",
        &format!("<Callout {props}>Prices change in May.</Callout>"),
    ));
    assert_eq!(s.codes(), Vec::<String>::new(), "{props}");
    picture(&mut s)
}

/// With no `icon`, each tone draws its own icon: a callout looks exactly as the same callout
/// naming that icon, and unlike one naming another icon. So the tone is not told by colour
/// alone.
fn each_callout_tone_draws_its_own_icon() {
    let tones = [
        ("neutral", "info"),
        ("info", "info"),
        ("success", "circle-check"),
        ("warning", "triangle-alert"),
        ("danger", "circle-x"),
        ("accent", "sparkles"),
    ];
    for (tone, icon) in tones {
        let plain = callout(&format!("tone=\"{tone}\""));
        let named = callout(&format!("tone=\"{tone}\" icon=\"{icon}\""));
        let other = if icon == "star" { "info" } else { "star" };
        let wrong = callout(&format!("tone=\"{tone}\" icon=\"{other}\""));
        assert_eq!(plain, named, "{tone} draws {icon}");
        assert_ne!(plain, wrong, "{tone} with {other}");
    }
    assert_eq!(
        callout(""),
        callout("tone=\"neutral\""),
        "neutral is the default"
    );
}

/// Every tone draws in its own colours: with the same icon named, no two tones look alike,
/// so accent is not drawn as neutral.
fn each_callout_tone_draws_its_own_colours() {
    let pics: Vec<_> = ["neutral", "info", "success", "warning", "danger", "accent"]
        .iter()
        .map(|t| (*t, callout(&format!("tone=\"{t}\" icon=\"star\""))))
        .collect();
    for (i, (a, pa)) in pics.iter().enumerate() {
        for (b, pb) in &pics[i + 1..] {
            assert_ne!(pa, pb, "{a} and {b} look the same");
        }
    }
}

/// A callout's title is a first line of its own (the box grows taller), and a long text
/// wraps inside the window instead of running past it.
fn a_callout_has_a_title_line_and_wraps() {
    let height = |body: &str| {
        let mut s = Shown::of(view(
            "n: 0",
            &format!("<Button>a</Button>{body}<Button>b</Button>"),
        ));
        let (a, b) = (bounds(&mut s, "Button", 0), bounds(&mut s, "Button", 1));
        (b.top() - a.bottom(), s.shown("Callout", 0))
    };
    let (plain, text) = height("<Callout>Short.</Callout>");
    assert_eq!(text, "Short.");
    let (titled, _) = height("<Callout title=\"Heads up\">Short.</Callout>");
    assert!(titled > plain, "titled {titled:?} plain {plain:?}");
    let long = "word ".repeat(400);
    let (tall, _) = height(&format!("<Callout>{long}</Callout>"));
    assert!(tall > plain * 4., "long {tall:?} plain {plain:?}");
}

/// The corpus view that uses these props draws in light and in dark with no diagnostic and
/// no frame cut short.
fn the_release_status_view_draws_clean_in_both_themes() {
    let src = include_str!("../../../corpus/release-status.view");
    for dark in [false, true] {
        let mut s = theme_support::Shown::new(src, dark);
        assert!(s.codes().is_empty(), "dark {dark}: {:?}", s.codes());
        assert!(!s.truncated(), "dark {dark}: frame cut short");
    }
}

fn main() {
    runner::run(
        "overlay_props",
        &[
            (
                "a_tooltip_with_no_text_shows_nothing",
                a_tooltip_with_no_text_shows_nothing,
            ),
            (
                "popover_size_sets_the_buttons_height",
                popover_size_sets_the_buttons_height,
            ),
            ("spinner_size_sets_its_room", spinner_size_sets_its_room),
            (
                "a_disabled_menu_reads_disabled_and_opens_nothing",
                a_disabled_menu_reads_disabled_and_opens_nothing,
            ),
            (
                "a_disabled_item_cannot_be_chosen",
                a_disabled_item_cannot_be_chosen,
            ),
            (
                "each_callout_tone_draws_its_own_icon",
                each_callout_tone_draws_its_own_icon,
            ),
            (
                "each_callout_tone_draws_its_own_colours",
                each_callout_tone_draws_its_own_colours,
            ),
            (
                "a_callout_has_a_title_line_and_wraps",
                a_callout_has_a_title_line_and_wraps,
            ),
            (
                "the_release_status_view_draws_clean_in_both_themes",
                the_release_status_view_draws_clean_in_both_themes,
            ),
        ],
    );
}
