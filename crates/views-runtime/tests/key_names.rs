// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a press is named, from what each platform reports: the key and its modifiers name it,
//! and only Shift on a key that is no letter makes the name the character it types.

use std::rc::Rc;

use views_ir::{Doc, Limits};
use views_runtime::{
    FixtureHost, Frame, MAX_KEYS, MemoryStore, Runtime, Value, is_typing, key_name, option_key,
    parse_key,
};

const C: u8 = 1;
const A: u8 = 2;
const S: u8 = 4;
const M: u8 = 8;

/// A press as the platform reports it: key, typed character and held modifiers; the name it
/// gets; and a key a view may write for it.
struct Press {
    what: &'static str,
    key: &'static str,
    typed: Option<&'static str>,
    mods: u8,
    name: &'static str,
    written: &'static str,
}

const fn p(
    what: &'static str,
    key: &'static str,
    typed: Option<&'static str>,
    mods: u8,
    name: &'static str,
    written: &'static str,
) -> Press {
    Press {
        what,
        key,
        typed,
        mods,
        name,
        written,
    }
}

const PRESSES: &[Press] = &[
    // macOS Option: the key it is, not the character Option makes it type.
    p("option /", "/", Some("÷"), A, "alt+/", "option+/"),
    p("option 1", "1", Some("¡"), A, "alt+1", "alt+1"),
    p("option a", "a", Some("å"), A, "alt+a", "alt+a"),
    p("option e, a dead key", "e", None, A, "alt+e", "opt+e"),
    p(
        "option shift / as typed",
        "?",
        Some("¿"),
        A,
        "alt+?",
        "alt+?",
    ),
    p(
        "option shift / unshifted",
        "/",
        Some("¿"),
        A | S,
        "alt+?",
        "alt+?",
    ),
    p(
        "option shift a",
        "a",
        Some("Å"),
        A | S,
        "alt+shift+a",
        "alt+A",
    ),
    p(
        "cmd option /",
        "/",
        None,
        A | M,
        "alt+meta+/",
        "cmd+option+/",
    ),
    // Ctrl and Shift: Ctrl changes no character, Shift names it.
    p("ctrl shift / as typed", "?", None, C, "ctrl+?", "ctrl+?"),
    // The platform gives the key as `?` with Shift still held: Shift made it, it is no chord
    // of its own.
    p("ctrl shift ? as key", "?", None, C | S, "ctrl+?", "ctrl+?"),
    p(
        "ctrl shift ? typing ?",
        "?",
        Some("?"),
        C | S,
        "ctrl+?",
        "ctrl+?",
    ),
    p("cmd shift ? as key", "?", None, M | S, "meta+?", "cmd+?"),
    p(
        "cmd shift ? typing ?",
        "?",
        Some("?"),
        M | S,
        "meta+?",
        "cmd+?",
    ),
    p("shift ? as key", "?", None, S, "?", "?"),
    p(
        "option shift ? as key",
        "?",
        Some("¿"),
        A | S,
        "alt+?",
        "alt+?",
    ),
    p(
        "ctrl shift / unshifted",
        "/",
        None,
        C | S,
        "ctrl+?",
        "ctrl+?",
    ),
    p(
        "ctrl shift / with ?",
        "/",
        Some("?"),
        C | S,
        "ctrl+?",
        "ctrl+?",
    ),
    p("ctrl shift 1", "1", None, C | S, "ctrl+!", "ctrl+!"),
    // Ctrl or Cmd and Shift where the platform gives the key itself as the typed character:
    // Shift is not lost, the press is not the one without it.
    p(
        "ctrl shift / typing /",
        "/",
        Some("/"),
        C | S,
        "ctrl+?",
        "ctrl+?",
    ),
    p(
        "cmd shift / typing /",
        "/",
        Some("/"),
        M | S,
        "meta+?",
        "cmd+?",
    ),
    p(
        "ctrl shift 1 typing 1",
        "1",
        Some("1"),
        C | S,
        "ctrl+!",
        "ctrl+!",
    ),
    p("ctrl shift a", "a", None, C | S, "ctrl+shift+a", "ctrl+A"),
    p(
        "ctrl shift enter",
        "enter",
        None,
        C | S,
        "ctrl+shift+enter",
        "ctrl+shift+enter",
    ),
    p("ctrl /", "/", None, C, "ctrl+/", "ctrl+/"),
    // AltGr, which Windows reports as Ctrl and Alt on the key it is.
    p(
        "altgr q types @",
        "q",
        Some("@"),
        C | A,
        "ctrl+alt+q",
        "ctrl+alt+q",
    ),
    p(
        "altgr 8 types [",
        "8",
        Some("["),
        C | A,
        "ctrl+alt+8",
        "ctrl+alt+8",
    ),
    p(
        "altgr shift 8",
        "(",
        Some("]"),
        C | A,
        "ctrl+alt+(",
        "ctrl+alt+(",
    ),
    p(
        "altgr shift 8 unshifted",
        "8",
        Some("]"),
        C | A | S,
        "ctrl+alt+*",
        "ctrl+alt+*",
    ),
    // AltGr where the platform reports the character as the key, with no Alt.
    p("altgr 8 as the key", "[", Some("["), 0, "[", "["),
    // Plain Shift: the character it types, without shift; a letter keeps shift.
    p("shift /", "/", Some("?"), S, "?", "?"),
    p("shift / as typed", "?", Some("?"), 0, "?", "?"),
    p("shift / with no typed", "/", None, S, "?", "?"),
    p("shift 1", "1", Some("!"), S, "!", "!"),
    p(
        "shift 7 on a layout with / there",
        "7",
        Some("/"),
        S,
        "/",
        "/",
    ),
    p("shift a", "a", Some("A"), S, "shift+a", "A"),
    p("shift ö", "ö", Some("Ö"), S, "shift+ö", "Ö"),
    p(
        "shift space",
        "space",
        Some(" "),
        S,
        "shift+space",
        "shift+space",
    ),
    p("shift on a key with none", "§", None, S, "§", "§"),
    p("shift / typing itself", "/", Some("/"), S, "/", "/"),
];

#[test]
fn a_press_is_named_by_its_key_and_modifiers() {
    for t in PRESSES {
        let on = |m: u8| t.mods & m != 0;
        let name = key_name(t.key, t.typed, on(C), on(A), on(S), on(M));
        assert_eq!(name.as_deref(), Some(t.name), "{}", t.what);
        // A view can write the name, and what it writes runs on the press.
        assert_eq!(parse_key(t.name).as_deref(), Some(t.name), "{}", t.what);
        assert_eq!(parse_key(t.written).as_deref(), Some(t.name), "{}", t.what);
    }
}

#[test]
fn a_key_no_press_is_named_is_no_key() {
    // Shift with a character that is no letter: the press is named by what it types.
    for bad in [
        "shift+/",
        "shift+?",
        "ctrl+shift+1",
        "alt+shift+/",
        "Shift+1",
    ] {
        assert_eq!(parse_key(bad), None, "{bad}");
    }
    // Alt with a character only Option types: the press is named by the key.
    for (bad, key) in [
        ("alt+÷", "/"),
        ("option+≠", "="),
        ("ctrl+alt+—", "_"),
        ("alt+„", "W"),
        ("alt+meta+∑", "w"),
    ] {
        assert_eq!(parse_key(bad), None, "{bad}");
        let c = bad.chars().last().expect("char");
        assert_eq!(option_key(c), Some(key), "{bad}");
    }
    // A character a key on some layout types stays a key, with Alt too.
    for ok in ["alt+¡", "alt+¿", "alt+£", "alt+§", "alt+å", "÷", "ctrl+÷"] {
        assert!(parse_key(ok).is_some(), "{ok}");
    }
    // What Option types is never the name of a press with Alt.
    for t in PRESSES.iter().filter(|t| t.mods & A != 0) {
        let name = key_name(t.key, t.typed, false, true, false, false).expect("name");
        let last = name.chars().last().expect("char");
        assert_eq!(option_key(last), None, "{}", t.what);
    }
}

#[test]
fn a_list_from_a_formula_runs_on_its_first_keys_only() {
    let keys: Vec<String> = (0..MAX_KEYS)
        .map(|i| format!("\"f{}\"", i % 12 + 1))
        .collect();
    // Entries past the cap are not read: the last, "ctrl+k", runs on no key.
    let src = format!(
        r#"<View local={{{{ got: [], keys: [{}, "ctrl+k"] }}}} onKey={{append(local.got, event)}} keys={{local.keys}}><Text>x</Text></View>"#,
        keys.join(", ")
    );
    let rt = Runtime::new(
        Doc::parse(&src, &Limits::default()),
        Rc::new(FixtureHost::default()),
        MemoryStore::handle(),
        Limits::default(),
    );
    let root = rt.doc().preorder()[0];
    let f = Frame::root();
    assert!(rt.wants_key(root, &f, "f1", false));
    assert!(!rt.wants_key(root, &f, "ctrl+k", false));
    // As the last of the first MAX_KEYS entries it runs.
    let shorter: Vec<Value> = (1..=MAX_KEYS)
        .map(|i| Value::str(if i == MAX_KEYS { "ctrl+k" } else { "f1" }))
        .collect();
    rt.set(&["local".into(), "keys".into()], Value::list(shorter))
        .expect("set");
    assert!(rt.wants_key(root, &f, "ctrl+k", false));
}

#[test]
fn a_chord_with_shift_on_a_key_the_layout_does_not_know_keeps_shift() {
    for (typed, mods) in [(Some("§"), C), (None, C), (Some("§"), M)] {
        let with = key_name("§", typed, mods & C != 0, false, true, mods & M != 0);
        let without = key_name("§", typed, mods & C != 0, false, false, mods & M != 0);
        assert_ne!(with, without, "{typed:?}");
        assert!(with.expect("name").contains("shift+"), "{typed:?}");
    }
    // Shift on its own types there, so the press is named by what it typed.
    assert_eq!(
        key_name("§", Some("§"), false, false, true, false).as_deref(),
        Some("§")
    );
}

/// Presses that type a character in a field, also with Option or AltGr, and chords that do not.
#[test]
fn option_and_altgr_type_in_a_field() {
    for typing in [
        "a",
        "shift+a",
        "space",
        "?",
        "+",
        "alt+/",
        "alt+shift+a",
        "alt+?",
        "ctrl+alt+q",
        "ctrl+alt+8",
        "ctrl+alt+shift+a",
        "alt++",
    ] {
        assert!(is_typing(typing), "{typing}");
    }
    for chord in [
        "ctrl+a",
        "ctrl+?",
        "ctrl+shift+a",
        "meta+a",
        "alt+meta+/",
        "ctrl+alt+meta+q",
        "ctrl++",
        "escape",
        "alt+enter",
        "ctrl+alt+f1",
    ] {
        assert!(!is_typing(chord), "{chord}");
    }
    // Every Option and AltGr press in the table types, so in a field it is the field's, even
    // when `keys` lists it; out of a field a listed one runs.
    let src = r#"<View local={{ got: [] }} onKey={append(local.got, event)} keys={["alt+/", "ctrl+alt+q", "ctrl+k"]}><Text>x</Text></View>"#;
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(FixtureHost::default()),
        MemoryStore::handle(),
        Limits::default(),
    );
    let (root, f) = (rt.doc().preorder()[0], Frame::root());
    for t in PRESSES
        .iter()
        .filter(|t| t.mods & A != 0 && t.mods & M == 0)
    {
        assert!(is_typing(t.name), "{}", t.what);
        assert!(!rt.wants_key(root, &f, t.name, true), "{}", t.what);
    }
    assert!(rt.wants_key(root, &f, "alt+/", false));
    assert!(rt.wants_key(root, &f, "ctrl+alt+q", false));
    assert!(rt.wants_key(root, &f, "ctrl+k", true));
}
