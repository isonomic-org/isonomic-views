// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tooltips, dialogs and menus with the keyboard, in a hidden window, both in a pane that
//! draws its popups inside itself and in one whose popups reach over the window: a tooltip
//! shows on keyboard focus and hides on Escape, a press and the pointer leaving, and wraps a
//! long text; a dialog takes the focus, keeps Tab inside and gives the focus back; a menu
//! moves with the arrows, Home, End and a typed letter, and chooses with Enter or Space.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod focus_support;
mod runner;

use field_support::*;
use focus_support::*;

const LONG: &str = "A long explanation of what saving does: the row is checked, then written to the list, then the list is sorted again by name and by date, and every reader who has it open sees the new row at once, without having to reload anything at all.";

fn tooltips() -> String {
    format!(
        r#"<View version="0.1" local={{{{ n: 0 }}}}>
  <Button onClick={{set(local.n, 10)}}>Before</Button>
  <Tooltip text="Saves the row"><Button onClick={{set(local.n, local.n + 1)}}>Save</Button></Tooltip>
  <Tooltip text="{LONG}"><Button>Info</Button></Tooltip>
</View>"#
    )
}

/// The tooltips shown, by label.
fn tip_labels(s: &mut Shown) -> Vec<String> {
    tips(s).into_iter().map(|(l, _)| l).collect()
}

/// Given a button inside a `Tooltip`, when Tab gives it the focus, then its tooltip shows,
/// and it goes when Tab moves on.
fn keyboard_focus_shows_a_tooltip() {
    for c in MODES {
        let mut s = shown(&tooltips(), c);
        s.tab();
        s.key("tab");
        assert!(has_focus(&mut s, "Button", 1), "{}", mode(c));
        assert_eq!(tip_labels(&mut s), ["Saves the row"], "{}", mode(c));
        s.key("tab");
        assert!(has_focus(&mut s, "Button", 2), "{}", mode(c));
        assert_eq!(tip_labels(&mut s), [LONG], "{}: the next one", mode(c));
        s.key("shift-tab");
        s.key("shift-tab");
        assert!(tip_labels(&mut s).is_empty(), "{}: focus left", mode(c));
    }
}

/// Given a tooltip shown by keyboard focus, when Escape is pressed, then it hides and the
/// button keeps the focus; it comes back when the focus leaves and returns.
fn escape_hides_a_tooltip() {
    for c in MODES {
        let mut s = shown(&tooltips(), c);
        s.tab();
        s.key("tab");
        assert_eq!(tip_labels(&mut s).len(), 1, "{}", mode(c));
        s.key("escape");
        assert!(tip_labels(&mut s).is_empty(), "{}: Escape", mode(c));
        assert!(has_focus(&mut s, "Button", 1), "{}", mode(c));
        s.key("shift-tab");
        s.key("tab");
        assert_eq!(tip_labels(&mut s).len(), 1, "{}: back", mode(c));
    }
}

/// Show the first tooltip with the pointer.
fn hover_save(s: &mut Shown, c: bool) {
    s.hover("Button", 1);
    if !c {
        wait(s);
    }
}

/// Given a tooltip the pointer shows, when the button is pressed, then the tooltip hides
/// and the press reaches the button; when the pointer leaves, the tooltip hides too.
fn a_press_or_leaving_hides_a_tooltip() {
    for c in MODES {
        let mut s = shown(&tooltips(), c);
        hover_save(&mut s, c);
        assert_eq!(tip_labels(&mut s), ["Saves the row"], "{}", mode(c));
        s.press("Button", 1);
        assert!(tip_labels(&mut s).is_empty(), "{}: a press", mode(c));
        assert_eq!(s.local("n"), Value::Num(1.0), "{}", mode(c));
        let mut s = shown(&tooltips(), c);
        hover_save(&mut s, c);
        assert_eq!(tip_labels(&mut s).len(), 1, "{}", mode(c));
        s.hover("Button", 0);
        assert!(tip_labels(&mut s).is_empty(), "{}: leaving", mode(c));
    }
}

/// Given a tooltip the pointer shows, when Escape is pressed, then it hides.
fn escape_hides_a_tooltip_the_pointer_shows() {
    for c in MODES {
        let mut s = shown(&tooltips(), c);
        s.press("Button", 0);
        hover_save(&mut s, c);
        assert_eq!(tip_labels(&mut s).len(), 1, "{}", mode(c));
        s.key("escape");
        assert!(tip_labels(&mut s).is_empty(), "{}", mode(c));
    }
}

/// Given a tooltip of a long text, when it shows, then it wraps: narrower than half the
/// window, taller than a one-line tooltip, and inside the window.
fn a_long_tooltip_wraps() {
    for c in MODES {
        let mut s = shown(&tooltips(), c);
        s.tab();
        s.key("tab");
        let short = tips(&mut s)[0].1;
        s.key("tab");
        let long = tips(&mut s)[0].1;
        assert!(
            long.size.width < ui::px(WIDTH / 2.),
            "{}: {long:?}",
            mode(c)
        );
        assert!(
            long.size.height > short.size.height * 2.,
            "{}: {long:?} against {short:?}",
            mode(c)
        );
        assert!(long.left() >= ui::px(0.) && long.right() <= ui::px(WIDTH));
    }
}

const DIALOG: &str = r#"<View version="0.1" local={{ d: false, name: "", closed: 0 }}>
  <Button onClick={set(local.d, true)}>Open</Button>
  <Button>After</Button>
  <Dialog bind={local.d} title="Edit" onClose={set(local.closed, local.closed + 1)}>
    <TextField bind={local.name} label="Name" />
    <Button onClick={set(local.d, false)}>Done</Button>
  </Dialog>
</View>"#;

/// Open the dialog from its button with the keyboard.
fn open_with_keys(s: &mut Shown) {
    s.tab();
    assert!(has_focus(s, "Button", 0), "the opener has the focus");
    s.key("enter");
    s.frames();
    assert_eq!(s.read(|p, _| p.open_dialogs()), 1, "the dialog opened");
}

/// Given a dialog opened from a button, when it opens, then its first field has the focus;
/// Tab and Shift+Tab go round inside it and never reach the view behind.
fn a_dialog_takes_the_focus_and_keeps_tab_inside() {
    for c in MODES {
        let mut s = shown(DIALOG, c);
        open_with_keys(&mut s);
        assert!(
            has_focus(&mut s, "TextField", 0),
            "{}: first field",
            mode(c)
        );
        s.key("tab");
        assert!(
            has_focus(&mut s, "Button", 2),
            "{}: then its button",
            mode(c)
        );
        for key in ["tab", "shift-tab"] {
            let mut back = false;
            for _ in 0..6 {
                s.key(key);
                assert!(!has_focus(&mut s, "Button", 0), "{}: {key}", mode(c));
                assert!(!has_focus(&mut s, "Button", 1), "{}: {key}", mode(c));
                back |= has_focus(&mut s, "TextField", 0);
            }
            assert!(back, "{}: {key} came round to the field", mode(c));
        }
    }
}

/// Given a dialog opened from a button, when Escape closes it, or its own button sets its
/// value to false, then the focus goes back to that button.
fn closing_a_dialog_gives_the_focus_back() {
    for c in MODES {
        let mut s = shown(DIALOG, c);
        open_with_keys(&mut s);
        s.key("escape");
        assert_eq!(s.read(|p, _| p.open_dialogs()), 0, "{}", mode(c));
        assert_eq!(s.local("closed"), Value::Num(1.0), "{}", mode(c));
        assert!(has_focus(&mut s, "Button", 0), "{}: after Escape", mode(c));
        s.key("enter");
        s.frames();
        s.key("tab");
        assert!(has_focus(&mut s, "Button", 2), "{}", mode(c));
        s.press("Button", 2);
        // The window gives the focus back once its dialog has finished closing.
        wait(&mut s);
        assert_eq!(s.read(|p, _| p.open_dialogs()), 0, "{}", mode(c));
        assert_eq!(
            s.local("closed"),
            Value::Num(1.0),
            "{}: not by the reader",
            mode(c)
        );
        assert!(has_focus(&mut s, "Button", 0), "{}: after Done", mode(c));
    }
}

const MENU: &str = r#"<View version="0.1" local={{ picked: "" }}>
  <Menu label="Actions">
    <MenuItem label="Copy" onClick={set(local.picked, "copy")} />
    <MenuItem label="Cut" onClick={set(local.picked, "cut")} />
    <MenuItem label="Never" disabled onClick={set(local.picked, "never")} />
    <Divider />
    <MenuItem label="Paste" onClick={set(local.picked, "paste")} />
    <MenuItem label="Delete" onClick={set(local.picked, "delete")} />
  </Menu>
</View>"#;

fn open_menu(s: &mut Shown) {
    s.tab();
    assert!(has_focus(s, "Menu", 0), "the menu button has the focus");
    s.key("enter");
}

fn active(s: &mut Shown) -> usize {
    s.read(|p, _| p.contained_active())
}

/// Given an open contained menu, when the arrows, Home, End and letters are pressed, then the
/// keys move over the enabled items: a letter to the next item that starts with it, going
/// round, and one no item starts with leaves the keys where they are.
fn contained_menu_keys_move_over_the_items() {
    let mut s = shown(MENU, true);
    open_menu(&mut s);
    assert_eq!(s.read(|p, _| p.contained_popups()), 1, "open");
    assert_eq!(active(&mut s), 0, "on the first item");
    s.key("down");
    s.key("down");
    assert_eq!(
        active(&mut s),
        4,
        "Down passes the disabled item and the line"
    );
    s.key("end");
    assert_eq!(active(&mut s), 5);
    s.key("home");
    assert_eq!(active(&mut s), 0);
    s.key("c");
    assert_eq!(active(&mut s), 1, "c: Cut");
    s.key("c");
    assert_eq!(active(&mut s), 0, "c again: round to Copy");
    s.key("shift-d");
    assert_eq!(active(&mut s), 5, "D: Delete");
    s.key("n");
    assert_eq!(active(&mut s), 5, "n: only a disabled item starts with it");
    s.key("up");
    assert_eq!(active(&mut s), 4);
}

/// Given an open menu, when Enter or Space is pressed, then the item the keys are on runs
/// and the menu closes; Escape closes it with nothing run. Each time the menu's button has
/// the focus again.
fn a_menu_chooses_with_enter_or_space_and_escape_gives_the_focus_back() {
    for c in MODES {
        let mut s = shown(MENU, c);
        open_menu(&mut s);
        s.key("down");
        s.key("enter");
        next_frames(&mut s);
        let first = if c { "cut" } else { "copy" };
        assert_eq!(s.local("picked"), Value::str(first), "{}: Enter", mode(c));
        assert!(has_focus(&mut s, "Menu", 0), "{}: after Enter", mode(c));
        s.key("enter");
        s.key("p");
        s.key(if c { "space" } else { "enter" });
        next_frames(&mut s);
        assert_eq!(s.local("picked"), Value::str("paste"), "{}: p", mode(c));
        assert!(has_focus(&mut s, "Menu", 0), "{}: after a choice", mode(c));
        s.set("local.picked", Value::str(""));
        s.key("enter");
        s.key("down");
        s.key("escape");
        assert_eq!(s.local("picked"), Value::str(""), "{}: Escape", mode(c));
        assert_eq!(s.read(|p, _| p.contained_popups()), 0, "{}", mode(c));
        assert!(has_focus(&mut s, "Menu", 0), "{}: after Escape", mode(c));
    }
}

const BLANK: &str = r#"<View version="0.1" local={{ d: true, gone: false }}>
  <Dialog bind={local.d} title="Help">
    <Tooltip text=""><Button>Blank</Button></Tooltip>
    <If when={!local.gone}><Tooltip text="Goes"><Button>Shown</Button></Tooltip></If>
  </Dialog>
</View>"#;

/// Given an open dialog, when the pointer rests on a tooltip with no text, then the first
/// Escape closes the dialog: no hidden tooltip takes it. The same when the tooltip the pointer
/// was on has gone from the view.
fn escape_passes_a_tooltip_that_shows_nothing() {
    for c in MODES {
        let mut s = shown(BLANK, c);
        assert_eq!(s.read(|p, _| p.open_dialogs()), 1, "{}", mode(c));
        s.hover("Button", 0);
        assert!(tip_labels(&mut s).is_empty(), "{}", mode(c));
        s.key("escape");
        assert_eq!(s.read(|p, _| p.open_dialogs()), 0, "{}: blank", mode(c));
        let mut s = shown(BLANK, c);
        s.hover("Button", 1);
        s.set("local.gone", Value::Bool(true));
        s.key("escape");
        assert_eq!(s.read(|p, _| p.open_dialogs()), 0, "{}: gone", mode(c));
    }
}

/// Given an open contained menu, when a letter with an accent is typed, then the keys go to
/// the item that starts with it, in either case.
fn a_typed_accented_letter_finds_its_item() {
    let src = r#"<View version="0.1" local={{ picked: "" }}>
  <Menu label="Desserts">
    <MenuItem label="Cake" onClick={set(local.picked, "cake")} />
    <MenuItem label="Éclair" onClick={set(local.picked, "eclair")} />
    <MenuItem label="Eggs" onClick={set(local.picked, "eggs")} />
  </Menu>
</View>"#;
    let mut s = shown(src, true);
    open_menu(&mut s);
    s.type_text("é");
    assert_eq!(active(&mut s), 1, "é: Éclair");
    s.type_text("e");
    assert_eq!(active(&mut s), 2, "e: Eggs, not Éclair");
    s.key("enter");
    assert_eq!(s.local("picked"), Value::str("eggs"));
}

/// Given an open contained combobox, when a letter is typed in its search field, then it
/// narrows the options and the keys stay on the first one left: no row is jumped to.
fn typing_in_a_search_field_jumps_to_no_row() {
    let src = r#"<View version="0.1" local={{ one: "" }}>
  <Combobox bind={local.one} options={["Cherry", "Banana", "Cola"]} />
</View>"#;
    let mut s = shown(src, true);
    s.press("Combobox", 0);
    assert_eq!(
        s.read(|p, cx| p.contained_search_text(cx)),
        Some(String::new())
    );
    s.type_text("c");
    assert_eq!(
        s.read(|p, cx| p.contained_search_text(cx)),
        Some("c".into())
    );
    assert_eq!(s.read(|p, _| p.contained_rows()), 2, "Cherry and Cola left");
    assert_eq!(active(&mut s), 0, "on Cherry, not moved to Cola");
    s.key("enter");
    assert_eq!(s.local("one"), Value::str("Cherry"));
}

fn main() {
    runner::run(
        "overlay_keys",
        &[
            (
                "keyboard_focus_shows_a_tooltip",
                keyboard_focus_shows_a_tooltip,
            ),
            ("escape_hides_a_tooltip", escape_hides_a_tooltip),
            (
                "a_press_or_leaving_hides_a_tooltip",
                a_press_or_leaving_hides_a_tooltip,
            ),
            (
                "escape_hides_a_tooltip_the_pointer_shows",
                escape_hides_a_tooltip_the_pointer_shows,
            ),
            ("a_long_tooltip_wraps", a_long_tooltip_wraps),
            (
                "a_dialog_takes_the_focus_and_keeps_tab_inside",
                a_dialog_takes_the_focus_and_keeps_tab_inside,
            ),
            (
                "closing_a_dialog_gives_the_focus_back",
                closing_a_dialog_gives_the_focus_back,
            ),
            (
                "contained_menu_keys_move_over_the_items",
                contained_menu_keys_move_over_the_items,
            ),
            (
                "a_menu_chooses_with_enter_or_space_and_escape_gives_the_focus_back",
                a_menu_chooses_with_enter_or_space_and_escape_gives_the_focus_back,
            ),
            (
                "escape_passes_a_tooltip_that_shows_nothing",
                escape_passes_a_tooltip_that_shows_nothing,
            ),
            (
                "a_typed_accented_letter_finds_its_item",
                a_typed_accented_letter_finds_its_item,
            ),
            (
                "typing_in_a_search_field_jumps_to_no_row",
                typing_in_a_search_field_jumps_to_no_row,
            ),
        ],
    );
}
