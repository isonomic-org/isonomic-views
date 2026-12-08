// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Events that come from the pointer and the keyboard rather than from a press on a control:
//! `onHover` on containers and buttons, `onFocus` and `onBlur` on text fields, and `onKey` on
//! the root.
//!
//! A key is named as a view writes it: the modifiers that are held, in the order `ctrl`,
//! `alt`, `shift`, `meta`, then the key, joined by `+`: `"ctrl+k"`, `"shift+enter"`,
//! `"escape"`, `"a"`. Letters are lower case, and a capital is `shift` with its letter:
//! `"A"` is `"shift+a"`. Any other character is named by what it types, with no `shift`:
//! Shift and `/` is `"?"`, Ctrl, Shift and `/` is `"ctrl+?"`, and `"shift+/"` names no key.
//! Alt changes no name: Option and `/` is `"alt+/"`, though it types `÷`. In a field a key
//! that may type stays the field's, Option and AltGr ones too (see [`is_typing`]).
//!
//! The pointer passing over something is not a press, so `onHover` follows the `onLoad` rule:
//! `call` and `open` need a `confirm` first. Focus and keys come from the reader's own hand.

use views_expr::Value;
use views_ir::NodeId;

use crate::{Effect, Frame, Runtime};

pub const ON_HOVER: &str = "onHover";
pub const ON_FOCUS: &str = "onFocus";
pub const ON_BLUR: &str = "onBlur";
pub const ON_KEY: &str = "onKey";

/// Keys with a name, as a view writes them.
pub const NAMED_KEYS: &[&str] = &[
    "enter",
    "escape",
    "tab",
    "backspace",
    "delete",
    "space",
    "up",
    "down",
    "left",
    "right",
    "home",
    "end",
    "pageup",
    "pagedown",
    "insert",
    "f1",
    "f2",
    "f3",
    "f4",
    "f5",
    "f6",
    "f7",
    "f8",
    "f9",
    "f10",
    "f11",
    "f12",
];

/// Modifiers in the order a key name lists them.
pub const MODIFIERS: &[&str] = &["ctrl", "alt", "shift", "meta"];

/// Most keys one `keys` list may name.
pub const MAX_KEYS: usize = 32;

fn modifier(word: &str) -> Option<usize> {
    let m = match word {
        "ctrl" | "control" => "ctrl",
        "alt" | "option" | "opt" => "alt",
        "shift" => "shift",
        "meta" | "cmd" | "command" | "super" | "win" | "platform" => "meta",
        _ => return None,
    };
    MODIFIERS.iter().position(|x| *x == m)
}

/// The name of a key without modifiers, or None when it is no key a view can name.
fn base(word: &str) -> Option<String> {
    let w = word.to_lowercase();
    let named = match w.as_str() {
        "esc" => "escape",
        "return" => "enter",
        "del" => "delete",
        " " => "space",
        "arrowup" => "up",
        "arrowdown" => "down",
        "arrowleft" => "left",
        "arrowright" => "right",
        "pgup" => "pageup",
        "pgdn" | "pgdown" => "pagedown",
        other => other,
    };
    if NAMED_KEYS.contains(&named) {
        return Some(named.to_string());
    }
    match single(named) {
        Some(c) if !c.is_whitespace() && !c.is_control() => Some(c.to_string()),
        _ => None,
    }
}

/// The one character of `name`, when it is a single character.
fn single(name: &str) -> Option<char> {
    let mut chars = name.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Some(c),
        _ => None,
    }
}

/// A letter with an upper and a lower case, which `shift` tells apart.
fn cased(c: char) -> bool {
    c.is_lowercase() || c.is_uppercase()
}

/// Index of `alt` in [`MODIFIERS`].
const ALT: usize = 1;
/// Index of `shift` in [`MODIFIERS`].
const SHIFT: usize = 2;

fn join(mods: [bool; 4], key: String) -> String {
    let mut out: Vec<&str> = MODIFIERS
        .iter()
        .zip(mods)
        .filter(|(_, on)| *on)
        .map(|(m, _)| *m)
        .collect();
    out.push(&key);
    out.join("+")
}

/// Read a key as a view writes it, such as `"Ctrl+K"`, `"cmd+enter"` or `"Esc"`, and give its
/// name. None when it names no key, only modifiers, or a key no press is named: `shift` with
/// a character that is no letter (write the character it types instead), or `alt` with a
/// character only Option types (write the key, see [`option_key`]).
pub fn parse_key(text: &str) -> Option<String> {
    let t = text.trim();
    let (mods, key) = match t {
        "+" => ("", "+"),
        _ if t.ends_with("++") => (&t[..t.len() - 2], "+"),
        _ => match t.rsplit_once('+') {
            Some((m, k)) => (m, k),
            None => ("", t),
        },
    };
    let mut on = [false; 4];
    for word in mods.split('+').filter(|w| !w.is_empty()) {
        on[modifier(&word.trim().to_lowercase())?] = true;
    }
    let key = key.trim();
    let name = base(key)?;
    match single(key) {
        // A capital is its letter with `shift`.
        Some(c) if c.is_uppercase() => on[SHIFT] = true,
        // Any other character already says what `shift` made of it: `"?"`, not `"shift+/"`.
        Some(c) if !cased(c) && on[SHIFT] => return None,
        // With Alt a key is named by the key, not by what Option makes it type.
        Some(c) if on[ALT] && option_key(c).is_some() => return None,
        _ => {}
    }
    Some(join(on, name))
}

/// What Shift types on the key that types `c` without it, on the standard US layout. Only
/// used when the platform says neither: most give the typed character themselves.
fn shifted(c: char) -> Option<char> {
    US_SHIFT.iter().find(|(k, _)| *k == c).map(|(_, s)| *s)
}

/// Each key of the standard US layout that is no letter, with what Shift types on it.
const US_SHIFT: &[(char, char)] = &[
    ('`', '~'),
    ('1', '!'),
    ('2', '@'),
    ('3', '#'),
    ('4', '$'),
    ('5', '%'),
    ('6', '^'),
    ('7', '&'),
    ('8', '*'),
    ('9', '('),
    ('0', ')'),
    ('-', '_'),
    ('=', '+'),
    ('[', '{'),
    (']', '}'),
    ('\\', '|'),
    (';', ':'),
    ('\'', '"'),
    (',', '<'),
    ('.', '>'),
    ('/', '?'),
];

/// Whether `c` is what Shift types on some key of the standard US layout, such as `?`.
fn is_shifted(c: char) -> bool {
    US_SHIFT.iter().any(|(_, s)| *s == c)
}

/// The name of a key the reader pressed: `key` as the platform names it, `typed` the
/// character it types when the platform says, with the modifiers held. A key is named by
/// the key it is and the modifiers held, never by what Alt (Option, AltGr) makes it type:
/// Option and `/` is `"alt+/"`, though it types `÷`. Only Shift changes the name, of a key
/// that is no letter: the name is then the character Shift makes it type, without `shift`
/// (Shift and `/` is `"?"`, with Ctrl `"ctrl+?"`). When the platform gives that key unshifted
/// and the typed character says nothing (none, Alt is held too, or the key itself with Ctrl
/// or Meta held), the character is the one Shift types on that key on the US layout; a key
/// given as a character Shift types there (`?`) stays that character, and a chord on a key
/// that layout does not know keeps `shift`. None for a modifier on its own, or a key
/// a view cannot name.
pub fn key_name(
    key: &str,
    typed: Option<&str>,
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
) -> Option<String> {
    let mut name = base(key)?;
    let mut shift = shift;
    if let Some(c) = single(&name).filter(|c| !cased(*c)) {
        let shift_held = std::mem::replace(&mut shift, false);
        // With Alt held the typed character is what Alt made of the key, not what Shift did.
        let typed = typed
            .filter(|_| !alt)
            .and_then(single)
            .filter(|t| !t.is_whitespace() && !t.is_control());
        // With Ctrl or Meta a platform may give the key itself as the typed character, which
        // then says nothing of Shift; without them it is what the press typed.
        let chord = ctrl || meta;
        // A key the platform already gives as a character Shift types (`?`) is that
        // character: Shift made it, so the name keeps it without `shift`.
        let to = match typed {
            Some(t) if t != c || !chord => Some(t),
            _ => shifted(c).or_else(|| is_shifted(c).then_some(c)),
        };
        if shift_held {
            match to {
                Some(t) => {
                    name = base(&t.to_string())?;
                    shift = t.is_uppercase();
                }
                // A chord on a key the US layout does not know keeps `shift`, so it is not
                // the chord without Shift.
                None => shift = chord,
            }
        }
    }
    Some(join([ctrl, alt, shift, meta], name))
}

/// The key, as a view writes it, that types `c` with Option on the standard US Mac layout,
/// when no common layout has a key that types `c` without Alt. A press with Alt is named by
/// its key, so `"alt+÷"` names no key a reader can press: it is `"alt+/"`.
pub fn option_key(c: char) -> Option<&'static str> {
    const OPTION: &[(char, &str)] = &[
        ('™', "2"),
        ('∞', "5"),
        ('¶', "7"),
        ('•', "8"),
        ('–', "-"),
        ('≠', "="),
        ('∑', "w"),
        ('®', "r"),
        ('†', "t"),
        ('“', "["),
        ('‘', "]"),
        ('∂', "d"),
        ('©', "g"),
        ('∆', "j"),
        ('…', ";"),
        ('≈', "x"),
        ('√', "v"),
        ('∫', "b"),
        ('≤', ","),
        ('≥', "."),
        ('÷', "/"),
        ('⁄', "!"),
        ('‹', "#"),
        ('›', "$"),
        ('‡', "&"),
        ('—', "_"),
        ('„', "W"),
        ('‰', "R"),
        ('∏', "P"),
        ('”', "{"),
        ('’', "}"),
        ('◊', "V"),
    ];
    OPTION.iter().find(|(o, _)| *o == c).map(|(_, k)| *k)
}

/// A key that may type a character in a field: one character or space, with no modifier,
/// `shift`, `alt` (Option types `÷` on macOS), or `ctrl` and `alt` together (AltGr on
/// Windows), with or without `shift`. `ctrl` or `meta` otherwise makes it a chord.
pub fn is_typing(name: &str) -> bool {
    let (mods, key) = match name.strip_suffix("++") {
        _ if name == "+" => ("", "+"),
        Some(m) => (m, "+"),
        None => name.rsplit_once('+').unwrap_or(("", name)),
    };
    if key != "space" && key.chars().count() != 1 {
        return false;
    }
    let mut on = [false; 4];
    for word in mods.split('+').filter(|w| !w.is_empty()) {
        match MODIFIERS.iter().position(|m| *m == word) {
            Some(i) => on[i] = true,
            None => return false,
        }
    }
    let [ctrl, alt, _, meta] = on;
    !meta && (!ctrl || alt)
}

impl Runtime {
    /// The pointer came over `id` (`inside` true) or left it: run its `onHover` with `inside`
    /// as `event`. Nobody pressed anything, so `call` and `open` need a `confirm` first.
    pub fn hover(&self, id: NodeId, frame: &Frame, inside: bool) -> Vec<Effect> {
        let _by = self.started(true);
        self.dispatch_list(id, ON_HOVER, frame, Value::Bool(inside))
    }

    /// Whether the `onKey` of `id` runs for the key `name`. With a `keys` list only the keys
    /// it names run it; without one every key does but those that type a character. A key
    /// that types never runs it while a field has the focus (`in_field`): the field takes it.
    pub fn wants_key(&self, id: NodeId, frame: &Frame, name: &str, in_field: bool) -> bool {
        if !self.has(id, ON_KEY) || (in_field && is_typing(name)) {
            return false;
        }
        match self.eval(id, "keys", frame) {
            Value::Null => !is_typing(name),
            Value::Str(s) => parse_key(&s).as_deref() == Some(name),
            // Only text names a key: the validator reports `1` or `true` in the list.
            v => v.as_list().is_some_and(|list| {
                list.iter().take(MAX_KEYS).any(|k| match k {
                    Value::Str(s) => parse_key(s).as_deref() == Some(name),
                    _ => false,
                })
            }),
        }
    }

    /// The reader pressed the key `name`: run the `onKey` of `id` with the name as `event`,
    /// if it wants that key (see [`Runtime::wants_key`]).
    pub fn key(&self, id: NodeId, frame: &Frame, name: &str, in_field: bool) -> Vec<Effect> {
        if !self.wants_key(id, frame, name, in_field) {
            return vec![];
        }
        self.dispatch(id, ON_KEY, frame, Value::str(name))
    }
}
