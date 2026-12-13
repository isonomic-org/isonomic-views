// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Menus in a hidden window, in a pane that contains its popups and in one whose popups reach
//! over the window: submenus, key hints on items, a `MenuRadio`, a `ContextMenu` on a right
//! press, and a disabled item read as disabled.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod focus_support;
mod runner;

use field_support::*;
use focus_support::*;
use ui::{
    Bounds, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, PlatformInput, Point,
    Role,
};

/// Every menu row drawn, top to bottom: items, radio items and submenu rows.
fn rows(s: &mut Shown) -> Vec<ElementSnapshot> {
    let mut rows: Vec<ElementSnapshot> = s.window(|window, _| {
        ui::base::test_support::snapshots(window)
            .into_iter()
            .filter(|e| {
                matches!(e.role(), Some(Role::MenuItem | Role::MenuItemRadio)) && e.visible()
            })
            .collect()
    });
    rows.sort_by(|a, b| f32::from(a.bounds().top()).total_cmp(&f32::from(b.bounds().top())));
    rows
}

fn labels(s: &mut Shown) -> Vec<String> {
    rows(s)
        .iter()
        .filter_map(|r| r.label().map(str::to_string))
        .collect()
}

/// The menus open: the popups of a contained pane, else the window's menus.
fn menus(s: &mut Shown) -> usize {
    if s.read(|p, _| p.contained()) {
        return s.read(|p, _| p.contained_popups());
    }
    s.window(|window, _| window.find_all_by_role(Role::Menu).len())
}

fn open(s: &mut Shown) {
    s.press("Menu", 0);
}

const SUB: &str = r#"<View version="0.1" local={{ picked: "" }}>
  <Menu label="More">
    <MenuItem label="Open" onClick={set(local.picked, "open")} />
    <Menu label="Share">
      <MenuItem label="Email" onClick={set(local.picked, "email")} />
      <MenuItem label="Link" onClick={set(local.picked, "link")} />
    </Menu>
  </Menu>
</View>"#;

/// Go to "Share" from a menu just opened: in a contained menu the keys start on the first
/// item, over the window on none.
fn to_share(s: &mut Shown, c: bool) {
    s.key("down");
    if !c {
        s.key("down");
    }
}

/// Given a `Menu` inside a `Menu`, when the outer one opens, the keys go to "Share" and
/// Right is pressed, then its items show; Enter runs the first and closes every level.
fn a_submenu_opens_with_right_and_chooses() {
    for c in MODES {
        let mut s = shown(SUB, c);
        assert!(s.codes().is_empty(), "{:?}", s.codes());
        open(&mut s);
        assert_eq!(labels(&mut s), ["Open", "Share"], "{}", mode(c));
        to_share(&mut s, c);
        s.key("right");
        let shown = labels(&mut s);
        assert!(shown.contains(&"Email".into()), "{}: {shown:?}", mode(c));
        s.key("enter");
        next_frames(&mut s);
        assert_eq!(s.local("picked"), Value::str("email"), "{}", mode(c));
        assert_eq!(menus(&mut s), 0, "{}: every level closed", mode(c));
    }
}

/// Given an open submenu, when Left is pressed, then the keys are back in the outer menu,
/// which stays open: Up and Enter choose "Open". A contained submenu also folds away; over
/// the window the library leaves it drawn beside its row until the keys leave that row.
fn left_goes_back_to_the_outer_menu() {
    for c in MODES {
        let mut s = shown(SUB, c);
        open(&mut s);
        to_share(&mut s, c);
        s.key("right");
        assert!(labels(&mut s).contains(&"Link".into()), "{}", mode(c));
        s.key("left");
        if c {
            assert_eq!(labels(&mut s), ["Open", "Share"]);
        }
        assert!(menus(&mut s) >= 1, "{}: the outer menu", mode(c));
        s.key("up");
        s.key("enter");
        next_frames(&mut s);
        assert_eq!(s.local("picked"), Value::str("open"), "{}", mode(c));
    }
}

/// Given a contained menu, when the submenu's row is pressed, then it opens in place and
/// reads as expanded; pressed again, it closes.
fn a_contained_submenu_opens_in_place_on_a_press() {
    let mut s = shown(SUB, true);
    open(&mut s);
    let share = |s: &mut Shown| {
        rows(s)
            .into_iter()
            .find(|r| r.label() == Some("Share"))
            .expect("the submenu row")
    };
    assert_eq!(share(&mut s).expanded(), Some(false));
    let at = share(&mut s).bounds().center();
    s.press_at(at);
    assert_eq!(labels(&mut s), ["Open", "Share", "Email", "Link"]);
    assert_eq!(share(&mut s).expanded(), Some(true));
    assert_eq!(menus(&mut s), 1, "one popup, the submenu inside it");
    s.press_at(at);
    assert_eq!(labels(&mut s), ["Open", "Share"]);
}

const KEYS: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <Menu label="Edit">
    <MenuItem label="Copy" shortcut="ctrl+c" onClick={set(local.n, 1)} />
    <MenuItem label="Paste" onClick={set(local.n, 2)} />
  </Menu>
</View>"#;

/// Pixels in `area` that differ from the colour of its top-left corner.
fn ink(s: &mut Shown, area: Bounds<Pixels>) -> usize {
    s.frames();
    let scale = s.window(|window, _| window.scale_factor());
    let img = s.cx.capture_screenshot(s.h).expect("screenshot");
    let (w, h) = img.dimensions();
    let at = |v: Pixels| (f32::from(v) * scale).max(0.0) as u32;
    let (x0, y0) = (at(area.left()).min(w - 1), at(area.top()).min(h - 1));
    let (x1, y1) = (at(area.right()).min(w), at(area.bottom()).min(h));
    let bg = img.get_pixel(x0, y0).0;
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            n += usize::from(img.get_pixel(x, y).0 != bg);
        }
    }
    n
}

/// The right half of `b`, where a key hint is drawn.
fn right_half(mut b: Bounds<Pixels>) -> Bounds<Pixels> {
    b.origin.x += b.size.width / 2.;
    b.size.width /= 2.;
    b
}

/// Given an item with `shortcut="ctrl+c"`, when the menu opens, then the right half of that
/// row carries the key hint's ink, where the row without one carries none.
fn a_shortcut_hint_is_drawn_on_its_item() {
    for c in MODES {
        let mut s = shown(KEYS, c);
        assert!(s.codes().is_empty(), "{:?}", s.codes());
        open(&mut s);
        let r = rows(&mut s);
        let (copy, paste) = (right_half(r[0].bounds()), right_half(r[1].bounds()));
        let (with, without) = (ink(&mut s, copy), ink(&mut s, paste));
        assert!(with > without + 20, "{}: {with} against {without}", mode(c));
        s.key("escape");
    }
}

const RADIO: &str = r#"<View version="0.1" local={{ sort: "Name", changes: 0 }}>
  <Menu label="Sort">
    <MenuRadio bind={local.sort} options={["Name", "Date", "Size"]} onChange={set(local.changes, local.changes + 1)} />
  </Menu>
</View>"#;

/// Which rows read as checked. (Over the window an unchecked row says nothing either way.)
fn checked(s: &mut Shown) -> Vec<bool> {
    rows(s).iter().map(|r| r.checked() == Some(true)).collect()
}

/// Given a `MenuRadio` bound to "Name", when "Date" is chosen, then the bound value is
/// "Date" and, opened again, only "Date" reads as checked; choosing it again changes nothing.
fn a_radio_set_checks_one_item() {
    for c in MODES {
        let mut s = shown(RADIO, c);
        assert!(s.codes().is_empty(), "{:?}", s.codes());
        open(&mut s);
        let want = [true, false, false];
        assert_eq!(checked(&mut s), want, "{}", mode(c));
        let date = rows(&mut s)[1].bounds().center();
        s.press_at(date);
        next_frames(&mut s);
        assert_eq!(s.local("sort"), Value::str("Date"), "{}", mode(c));
        assert_eq!(s.local("changes"), Value::Num(1.0), "{}", mode(c));
        open(&mut s);
        let want = [false, true, false];
        assert_eq!(checked(&mut s), want, "{}", mode(c));
        let date = rows(&mut s)[1].bounds().center();
        s.press_at(date);
        next_frames(&mut s);
        assert_eq!(s.local("changes"), Value::Num(1.0), "{}: same", mode(c));
    }
}

const CONTEXT: &str = r#"<View version="0.1" local={{ picked: "" }}>
  <ContextMenu>
    <Button>Report.pdf</Button>
    <MenuItem label="Rename" onClick={set(local.picked, "rename")} />
    <MenuItem label="Delete" tone="danger" onClick={set(local.picked, "delete")} />
  </ContextMenu>
</View>"#;

/// A press and release of `button` at `at`.
fn pointer(s: &mut Shown, button: MouseButton, at: Point<Pixels>) {
    let down = PlatformInput::MouseDown(MouseDownEvent {
        button,
        position: at,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    });
    let up = PlatformInput::MouseUp(MouseUpEvent {
        button,
        position: at,
        modifiers: Modifiers::default(),
        click_count: 1,
    });
    s.send(down);
    s.send(up);
}

/// Given a `ContextMenu` around a button, when the button is pressed with the left button,
/// then no menu opens; with the right button, its items open near the pointer, and choosing
/// one runs it.
fn a_right_press_opens_the_context_menu() {
    for c in MODES {
        let mut s = shown(CONTEXT, c);
        assert!(s.codes().is_empty(), "{:?}", s.codes());
        let b = s.bounds("Button", 0);
        pointer(&mut s, MouseButton::Left, b.center());
        assert_eq!(menus(&mut s), 0, "{}: a left press", mode(c));
        pointer(&mut s, MouseButton::Right, b.center());
        assert_eq!(labels(&mut s), ["Rename", "Delete"], "{}", mode(c));
        // One corner of the menu at the pointer: its left edge, or its right edge when the
        // pointer is in the right half of the pane.
        let row = rows(&mut s)[0].bounds();
        let x = b.center().x;
        let gap = (row.left() - x).abs().min((row.right() - x).abs());
        assert!(gap < ui::px(24.), "{}: at the pointer {row:?}", mode(c));
        let rename = rows(&mut s)[0].bounds().center();
        s.press_at(rename);
        next_frames(&mut s);
        assert_eq!(s.local("picked"), Value::str("rename"), "{}", mode(c));
        assert_eq!(menus(&mut s), 0, "{}", mode(c));
    }
}

/// Given a disabled item in a contained menu, when the menu opens, then the item reads as
/// disabled to assistive technology; the others do not.
fn a_disabled_item_reads_disabled() {
    let src = r#"<View version="0.1" local={{ n: 0 }}>
  <Menu label="Edit">
    <MenuItem label="Copy" onClick={set(local.n, 1)} />
    <MenuItem label="Never" disabled onClick={set(local.n, 2)} />
  </Menu>
</View>"#;
    let mut s = shown(src, true);
    open(&mut s);
    let got: Vec<_> = rows(&mut s).iter().map(|r| r.disabled()).collect();
    assert_eq!(got, [None, Some(true)]);
}

fn main() {
    runner::run(
        "menu_more",
        &[
            (
                "a_submenu_opens_with_right_and_chooses",
                a_submenu_opens_with_right_and_chooses,
            ),
            (
                "left_goes_back_to_the_outer_menu",
                left_goes_back_to_the_outer_menu,
            ),
            (
                "a_contained_submenu_opens_in_place_on_a_press",
                a_contained_submenu_opens_in_place_on_a_press,
            ),
            (
                "a_shortcut_hint_is_drawn_on_its_item",
                a_shortcut_hint_is_drawn_on_its_item,
            ),
            ("a_radio_set_checks_one_item", a_radio_set_checks_one_item),
            (
                "a_right_press_opens_the_context_menu",
                a_right_press_opens_the_context_menu,
            ),
            (
                "a_disabled_item_reads_disabled",
                a_disabled_item_reads_disabled,
            ),
        ],
    );
}
