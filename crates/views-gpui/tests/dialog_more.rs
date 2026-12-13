// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Dialogs, in a pane that contains its dialogs and in one whose dialogs go over the window:
//! a `DialogFooter` stays at the bottom while the content above it scrolls, and a menu or a
//! select inside a dialog opens above it and takes the first Escape.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod focus_support;
mod runner;

use field_support::*;
use focus_support::*;

fn src() -> String {
    let rows: String = (0..60)
        .map(|i| format!("    <Text>Row {i}</Text>\n"))
        .collect();
    format!(
        r#"<View version="0.1" local={{{{ open: true, n: 0 }}}}>
  <Dialog bind={{local.open}} title="Many rows">
{rows}    <DialogFooter>
      <Button onClick={{set(local.n, 1)}}>Keep</Button>
      <Button onClick={{set(local.open, false)}}>Done</Button>
    </DialogFooter>
  </Dialog>
</View>"#
    )
}

/// Given an open dialog whose sixty rows are far taller than the window, with a footer of two
/// buttons after them, when it is drawn, then the footer's buttons are in sight inside the
/// window, side by side (the rows scroll above them), and a press on each works.
fn the_footer_stays_while_the_content_scrolls() {
    for c in MODES {
        let mut s = shown(&src(), c);
        assert!(s.codes().is_empty(), "{:?}", s.codes());
        let keep = s.snap("Button", 0);
        let done = s.snap("Button", 1);
        assert!(keep.visible() && done.visible(), "{}: in sight", mode(c));
        assert!(done.bounds().bottom() <= ui::px(HEIGHT), "{}", mode(c));
        assert!(
            keep.bounds().left() < done.bounds().left(),
            "{}: a row",
            mode(c)
        );
        s.press("Button", 0);
        assert_eq!(s.local("n"), Value::Num(1.0), "{}", mode(c));
        s.press("Button", 1);
        assert_eq!(s.local("open"), Value::Bool(false), "{}", mode(c));
    }
}

const INSIDE: &str = r#"<View version="0.1" local={{ open: true, picked: "", size: "S" }}>
  <Dialog bind={local.open} title="Edit">
    <Menu label="Actions">
      <MenuItem label="Copy" onClick={set(local.picked, "copy")} />
      <MenuItem label="Cut" onClick={set(local.picked, "cut")} />
    </Menu>
    <Select bind={local.size} label="Size" options={["S", "M", "L"]} />
  </Dialog>
</View>"#;

fn dialogs(s: &mut Shown) -> usize {
    s.read(|p, _| p.open_dialogs())
}

/// The menus open above the dialog: the contained popups, or the window's menus.
fn menu_open(s: &mut Shown, contained: bool) -> usize {
    if contained {
        return s.read(|p, _| p.contained_popups());
    }
    s.window(|window, _| window.find_all_by_role(ui::Role::Menu).len())
}

/// Given a menu inside an open dialog, when it is opened, then it is drawn above the dialog
/// and its item is chosen with the keys; opened again, the first Escape closes the menu only and the
/// second the dialog.
fn a_menu_in_a_dialog_takes_the_first_escape() {
    for c in MODES {
        let mut s = shown(INSIDE, c);
        s.press("Menu", 0);
        assert_eq!(menu_open(&mut s, c), 1, "{}: the menu is open", mode(c));
        if !c {
            s.key("down");
        }
        s.key("enter");
        next_frames(&mut s);
        assert_eq!(s.local("picked"), Value::str("copy"), "{}", mode(c));
        assert_eq!(dialogs(&mut s), 1, "{}: the dialog stays", mode(c));
        s.press("Menu", 0);
        s.key("escape");
        next_frames(&mut s);
        assert_eq!(
            menu_open(&mut s, c),
            0,
            "{}: Escape closed the menu",
            mode(c)
        );
        assert_eq!(dialogs(&mut s), 1, "{}: and not the dialog", mode(c));
        s.key("escape");
        next_frames(&mut s);
        assert_eq!(
            s.local("open"),
            Value::Bool(false),
            "{}: then the dialog",
            mode(c)
        );
    }
}

fn main() {
    runner::run(
        "dialog_more",
        &[
            (
                "the_footer_stays_while_the_content_scrolls",
                the_footer_stays_while_the_content_scrolls,
            ),
            (
                "a_menu_in_a_dialog_takes_the_first_escape",
                a_menu_in_a_dialog_takes_the_first_escape,
            ),
        ],
    );
}
