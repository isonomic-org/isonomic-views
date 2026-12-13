// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The same notification twice in a row collapses into one with a count, in a pane that
//! contains its popups and in one whose notifications go to the window's corner; and a
//! contained `danger` question starts on Cancel.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod focus_support;
mod runner;

use std::time::Duration;

use field_support::*;
use focus_support::*;
use ui::{Role, component::WindowExt};

const SRC: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <Button onClick={notify("Saved", "success")}>Save</Button>
  <Button onClick={notify("Saved", "danger")}>Fail</Button>
  <Button onClick={notify("Copied")}>Copy</Button>
</View>"#;

fn shown_notes(s: &mut Shown) -> usize {
    if s.read(|p, _| p.contained()) {
        return s.read(|p, _| p.contained_notes_shown());
    }
    s.window(|window, cx| window.notifications(cx).len())
}

/// The texts of the contained notifications, as assistive technology reads them.
fn texts(s: &mut Shown) -> Vec<String> {
    s.window(|window, _| {
        ui::base::test_support::snapshots(window)
            .into_iter()
            .filter(|e| e.role() == Some(Role::Alert))
            .filter_map(|e| e.label().map(str::to_string))
            .collect()
    })
}

fn press(s: &mut Shown, nth: usize) {
    s.press_button(nth);
    next_frames(s);
}

/// Given a button that notifies "Saved", when it is pressed three times, then one
/// notification shows, counting three; another text or another tone shows beside it.
fn the_same_notice_collapses_with_a_count() {
    for c in MODES {
        let mut s = shown(SRC, c);
        for _ in 0..3 {
            press(&mut s, 0);
        }
        assert_eq!(shown_notes(&mut s), 1, "{}", mode(c));
        if c {
            assert_eq!(texts(&mut s), ["Saved (3)"]);
        }
        press(&mut s, 1);
        press(&mut s, 2);
        assert_eq!(
            shown_notes(&mut s),
            3,
            "{}: other tone, other text",
            mode(c)
        );
        press(&mut s, 2);
        assert_eq!(shown_notes(&mut s), 3, "{}: Copied again", mode(c));
    }
}

/// Given a notification that went by itself, when the same text comes again, then it shows
/// alone, with no count.
fn a_notice_after_the_last_went_starts_again() {
    let mut s = shown(SRC, true);
    press(&mut s, 0);
    press(&mut s, 0);
    s.cx.advance_clock(Duration::from_secs(6));
    s.cx.run_until_parked();
    next_frames(&mut s);
    assert_eq!(shown_notes(&mut s), 0);
    press(&mut s, 0);
    assert_eq!(texts(&mut s), ["Saved"]);
}

const ASK: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <Button onClick={confirm({title: "Delete it?", ok: "Delete", tone: "danger"}); set(local.n, 1)}>Delete</Button>
  <Button onClick={confirm("Go on?"); set(local.n, 2)}>Go</Button>
</View>"#;

fn cancel_focused(s: &mut Shown) -> bool {
    s.window(|window, _| window.try_find("contained-cancel"))
        .is_some_and(|e| e.focused() == Some(true))
}

/// Given a contained `danger` question, when it opens, then Cancel has the focus, so Enter
/// declines; a question of another tone does not start on Cancel.
fn a_danger_question_starts_on_cancel() {
    let mut s = shown(ASK, true);
    press(&mut s, 0);
    assert!(cancel_focused(&mut s), "on Cancel");
    s.key("enter");
    next_frames(&mut s);
    assert_eq!(s.local("n"), Value::Num(0.0), "Enter declined");
    press(&mut s, 1);
    assert!(!cancel_focused(&mut s), "another tone");
    s.key("escape");
}

fn main() {
    runner::run(
        "notice_runs",
        &[
            (
                "the_same_notice_collapses_with_a_count",
                the_same_notice_collapses_with_a_count,
            ),
            (
                "a_notice_after_the_last_went_starts_again",
                a_notice_after_the_last_went_starts_again,
            ),
            (
                "a_danger_question_starts_on_cancel",
                a_danger_question_starts_on_cancel,
            ),
        ],
    );
}
