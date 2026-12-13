// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Kbd` and `Badge` drawn in a headless window: keystrokes and their keys, the minus key,
//! spaces around a separator, symbols for named keys, the shortcut read out in words, and a
//! long badge in a narrow row. What is drawn is read from the frame's pixels and compared
//! between frames, never with a colour.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod kbd_support;

use kbd_support::{Pic, Shown, run};
use ui::test::TestWindowExt;

fn pic(body: &str) -> Pic {
    Shown::new(body).pic()
}

/// Key caps drawn for a `Kbd` holding `keys`.
fn caps(keys: &str) -> usize {
    pic(&format!("<Kbd>{keys}</Kbd>")).runs_mid()
}

/// given badges and key caps holding random runs of separators, spaces,
/// symbols and letters, when each is drawn, then nothing panics.
fn random_badge_and_kbd_text_never_panics() {
    let parts = [
        "-", "+", " ", "cmd", "K", "é", "😀", "--", "++", "\t", "&amp;",
    ];
    let mut seed: u64 = 0x6b62_6164;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let mut body = String::new();
    for _ in 0..60 {
        let len = next(8);
        let text: String = (0..len).map(|_| parts[next(parts.len())]).collect();
        body.push_str(&format!("<Kbd>{text}</Kbd><Badge>{text}</Badge>"));
    }
    let mut s = Shown::sized(&body, 400., 2400., std::rc::Rc::new(views_runtime::DenyAll));
    s.frames();
    assert!(s.pic().ink().is_some());
}

/// given `cmd-k`, `ctrl-shift-p` and `Cmd+K`, when each is drawn, then each key
/// has its own cap (two, three, two), and `Cmd+K` looks exactly like `cmd-k`.
fn each_key_of_a_chord_gets_its_own_cap() {
    assert_eq!(caps("cmd-k"), 2);
    assert_eq!(caps("ctrl-shift-p"), 3);
    assert_eq!(pic("<Kbd>Cmd+K</Kbd>"), pic("<Kbd>cmd-k</Kbd>"));
}

/// given `ctrl--` (control and the minus key) and `-` alone, when each is drawn,
/// then the minus key has its own cap: two caps and one cap.
fn the_minus_key_is_a_key_not_a_separator() {
    assert_eq!(caps("ctrl--"), 2, "ctrl--");
    assert_eq!(caps("-"), 1, "-");
}

/// given `Ctrl + K` written with spaces, when it is drawn, then it looks
/// exactly like `ctrl+k`.
fn spaces_around_a_separator_do_not_change_the_caps() {
    assert_eq!(pic("<Kbd>Ctrl + K</Kbd>"), pic("<Kbd>ctrl+k</Kbd>"));
}

/// given the sequence `cmd-k cmd-s` (two keystrokes), when it is drawn, then
/// there are four caps, one per key of each keystroke.
fn a_sequence_of_two_keystrokes_draws_four_caps() {
    assert_eq!(caps("cmd-k cmd-s"), 4);
}

/// given a `Badge` with a long text in a `Row` 24 spacing steps wide, next to
/// the same row holding a one-word text, when both are drawn, then the badge ends inside
/// the row (cut with an ellipsis), on one line.
fn a_long_badge_stays_inside_a_narrow_row() {
    let long = pic(
        "<Row class=\"w-24\"><Badge>A very long badge text that does not fit the row</Badge></Row>",
    );
    let short = pic("<Row class=\"w-24\"><Badge>Paid</Badge></Row>");
    // The row itself, filled, shows how wide it is.
    let row = pic("<Row class=\"w-24 bg-muted\"><Text>x</Text></Row>").ink_width();
    let [_, y0, _, y1] = long.ink().expect("drawn");
    let [_, s0, _, s1] = short.ink().expect("drawn");
    assert!(
        long.ink_width() <= row,
        "the badge is {} wide in a row {row} wide",
        long.ink_width()
    );
    assert_eq!(y1 - y0, s1 - s0, "the badge wrapped");
}

/// given `enter`, `backspace` and `delete`, when each is drawn alone, then
/// each is one narrow cap holding a symbol: no cap is wider than two caps of one
/// letter.
fn named_keys_with_a_symbol_draw_as_one_symbol() {
    let letter = pic("<Kbd>k</Kbd>").ink_width();
    for key in ["enter", "backspace", "delete"] {
        let w = pic(&format!("<Kbd>{key}</Kbd>")).ink_width();
        assert!(w <= 2 * letter, "{key} is {w} wide, a letter {letter}");
    }
}

/// given `<Kbd>ctrl-shift-p</Kbd>`, when the accessibility tree is read, then
/// the shortcut is one element named in words, "Control Shift P", not by its symbols.
fn a_shortcut_is_read_out_in_words() {
    let mut s = Shown::new("<Kbd>ctrl-shift-p</Kbd>");
    let id = s.eid("Kbd", 0);
    let node =
        s.cx.update_window(s.h, |_, window, _| window.try_find(id))
            .expect("window")
            .expect("the shortcut is not in the accessibility tree");
    let name = node.label().or(node.value()).map(str::to_string);
    assert_eq!(name.as_deref(), Some("Control Shift P"));
}

const TESTS: &[(&str, fn())] = &[
    (
        "random_badge_and_kbd_text_never_panics",
        random_badge_and_kbd_text_never_panics,
    ),
    (
        "each_key_of_a_chord_gets_its_own_cap",
        each_key_of_a_chord_gets_its_own_cap,
    ),
    (
        "the_minus_key_is_a_key_not_a_separator",
        the_minus_key_is_a_key_not_a_separator,
    ),
    (
        "spaces_around_a_separator_do_not_change_the_caps",
        spaces_around_a_separator_do_not_change_the_caps,
    ),
    (
        "a_sequence_of_two_keystrokes_draws_four_caps",
        a_sequence_of_two_keystrokes_draws_four_caps,
    ),
    (
        "a_long_badge_stays_inside_a_narrow_row",
        a_long_badge_stays_inside_a_narrow_row,
    ),
    (
        "named_keys_with_a_symbol_draw_as_one_symbol",
        named_keys_with_a_symbol_draw_as_one_symbol,
    ),
    (
        "a_shortcut_is_read_out_in_words",
        a_shortcut_is_read_out_in_words,
    ),
];

fn main() {
    run(TESTS);
}
