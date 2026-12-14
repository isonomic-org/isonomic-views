// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The web address and phone number fields (`TextField type="url"` and `type="tel"`), driven
//! in a hidden window as a reader does: typing into each, a change running its action, a
//! reset putting back the starting text, and a text that stays visible (neither field hides
//! it). Each case checks the state, what the field shows and what the frame drew.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>\n{body}\n</View>")
}

const FIELDS: &str = r#"<TextField label="Site" type="url" bind={local.site} onChange={set(local.edits, local.edits + 1)} />
<TextField label="Phone" type="tel" bind={local.phone} />
<Button onClick={reset()}>Reset</Button>
<Text>{local.site} / {local.phone}</Text>"#;

/// Given a web address field and a phone field, when the reader types into each, then the
/// state holds the text, the field shows it unmasked, and the line below follows both.
fn typing_fills_both_fields() {
    let mut s = Shown::of(view("site: \"\", phone: \"\", edits: 0", FIELDS));
    s.focus("TextField", 0);
    s.type_text("example.org/a");
    assert_eq!(s.local("site"), Value::Str("example.org/a".into()));
    assert_eq!(s.text("TextField", 0), "example.org/a");
    assert!(!s.masked("TextField", 0), "a web address is shown");
    assert_eq!(
        s.local("edits"),
        Value::Num(13.0),
        "one change per typed character"
    );
    assert_eq!(
        s.local("phone"),
        Value::Str("".into()),
        "the other is not touched"
    );
    s.focus("TextField", 1);
    s.type_text("+1 555 0100");
    assert_eq!(s.local("phone"), Value::Str("+1 555 0100".into()));
    assert_eq!(s.text("TextField", 1), "+1 555 0100");
    assert!(!s.masked("TextField", 1), "a phone number is shown");
    assert_eq!(
        s.local("edits"),
        Value::Num(13.0),
        "the phone has no action"
    );
    assert_eq!(s.shown("Text", 0), "example.org/a / +1 555 0100");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given typed text in both fields, when the reader presses Reset, then both go back to
/// what the view declared, in state and in the field, and the change action ran for each typed character.
fn reset_puts_back_the_declared_text() {
    let mut s = Shown::of(view(
        "site: \"a.example\", phone: \"123\", edits: 0",
        FIELDS,
    ));
    s.focus("TextField", 0);
    s.key("end");
    s.type_text("/x");
    s.focus("TextField", 1);
    s.key("end");
    s.type_text("4");
    assert_eq!(s.local("site"), Value::Str("a.example/x".into()));
    assert_eq!(s.local("phone"), Value::Str("1234".into()));
    assert_eq!(
        s.local("edits"),
        Value::Num(2.0),
        "one change per typed character"
    );
    s.press("Button", 0);
    assert_eq!(s.local("site"), Value::Str("a.example".into()));
    assert_eq!(s.local("phone"), Value::Str("123".into()));
    assert_eq!(s.text("TextField", 0), "a.example");
    assert_eq!(s.text("TextField", 1), "123");
    assert_eq!(s.shown("Text", 0), "a.example / 123");
}

fn main() {
    runner::run(
        "shown_fields",
        &[
            ("typing_fills_both_fields", typing_fills_both_fields),
            (
                "reset_puts_back_the_declared_text",
                reset_puts_back_the_declared_text,
            ),
        ],
    );
}
