// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The display components a reader changes by using the view, in a hidden window: an `If`
//! and its `Else` switched by a press, an `Avatar` and a `Kbd` that follow typed text, a
//! `Badge`, a `Card` `Title` and a `Callout` that follow a field, an `Icon` whose name and
//! label come from state, an `Image` and a `Slot` the host provides, and a `List` that grows
//! and shrinks by presses. Each case acts as a reader does (press, type, keys), then checks
//! what the frame drew and the state it left.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>\n{body}\n</View>")
}

/// Given an `If` and its `Else`, when the reader presses the button that flips the flag
/// (with the pointer, then with Space after Tab), then one branch is drawn at a time.
fn a_press_switches_if_and_else() {
    let mut s = Shown::of(view(
        "on: false",
        r#"<Button onClick={toggle(local.on)}>Switch</Button>
<If when={local.on}><Text>On now</Text></If>
<Else><Text>Off now</Text></Else>"#,
    ));
    assert_eq!(s.shown("Text", 1), "Off now");
    assert!(!s.is_drawn("Text", 0), "the If branch waits");
    s.press("Button", 0);
    assert_eq!(s.local("on"), Value::Bool(true));
    assert_eq!(s.shown("Text", 0), "On now");
    assert!(!s.is_drawn("Text", 1), "the Else branch went");
    s.tab();
    s.key("space");
    assert_eq!(s.local("on"), Value::Bool(false), "Space presses it too");
    assert_eq!(s.shown("Text", 1), "Off now");
    assert!(!s.is_drawn("Text", 0));
}

/// Type `text` into the first text field of `src`, then the window's picture.
fn typed_picture(src: &str, text: &str) -> u64 {
    let mut s = Shown::of(src);
    s.focus("TextField", 0);
    s.type_text(text);
    s.picture()
}

/// Given an `Avatar` named by a field, when the reader types a name, then the window draws
/// exactly as one whose avatar was written with that name, and not as before.
fn an_avatar_follows_a_typed_name() {
    let field = "<TextField label=\"Name\" bind={local.who} />";
    let bound = view(
        "who: \"\"",
        &format!("{field}\n<Avatar name={{local.who}} />"),
    );
    let mut s = Shown::of(&bound);
    let before = s.picture();
    s.focus("TextField", 0);
    s.type_text("Ada Lovelace");
    assert_eq!(s.local("who"), Value::str("Ada Lovelace"));
    let typed = s.picture();
    assert_ne!(typed, before, "the avatar changed");
    let written = |name: &str| view("who: \"\"", &format!("{field}\n<Avatar name=\"{name}\" />"));
    assert_eq!(
        typed,
        typed_picture(&written("Ada Lovelace"), "Ada Lovelace")
    );
    assert_ne!(
        typed,
        typed_picture(&written("Grace Hopper"), "Ada Lovelace")
    );
}

/// Given a `Kbd` that shows a field's text, when the reader types a chord, then the node
/// notes the chord and the window draws exactly as one whose `Kbd` was written with it.
fn a_kbd_follows_a_typed_chord() {
    let field = "<TextField label=\"Shortcut\" bind={local.keys} />";
    let kbd = |body: &str| view("keys: \"\"", &format!("{field}\n<Kbd>{body}</Kbd>"));
    let mut s = Shown::of(kbd("{local.keys}"));
    s.focus("TextField", 0);
    s.type_text("Ctrl+Shift+K");
    assert_eq!(s.shown("Kbd", 0), "Ctrl+Shift+K");
    let typed = s.picture();
    assert_eq!(typed, typed_picture(&kbd("Ctrl+Shift+K"), "Ctrl+Shift+K"));
    assert_ne!(typed, typed_picture(&kbd("Ctrl+K"), "Ctrl+Shift+K"));
}

/// Given a `Badge`, a `Card` with a `Title` and a `Callout` that read one field, when the
/// reader types, then all three show the new text in the same frame; a clear by the
/// keyboard empties them.
fn texts_follow_a_field() {
    let mut s = Shown::of(view(
        "t: \"Draft\"",
        r#"<TextField label="Title" bind={local.t} />
<Badge tone="info">{local.t}</Badge>
<Card><Title>Plan: {local.t}</Title><Text>Body</Text></Card>
<Callout tone="warning">Check {local.t} before sending.</Callout>"#,
    ));
    assert_eq!(s.shown("Badge", 0), "Draft");
    s.focus("TextField", 0);
    s.key("end");
    s.type_text(" two");
    assert_eq!(s.local("t"), Value::str("Draft two"));
    assert_eq!(s.shown("Badge", 0), "Draft two");
    assert_eq!(s.shown("Title", 0), "Plan: Draft two");
    assert_eq!(s.shown("Callout", 0), "Check Draft two before sending.");
    let all = s.secondary("a");
    s.key(&all);
    s.key("backspace");
    assert_eq!(s.local("t"), Value::str(""));
    assert_eq!(s.shown("Title", 0), "Plan:");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given an `Icon` whose name and label come from state, when the reader presses the
/// button, then the label a reader hears changes with it; a typed name that is not an icon
/// warns, and fixing it clears the warning.
fn an_icon_follows_state() {
    let mut s = Shown::of(view(
        "done: false, name: \"star\"",
        r#"<Button onClick={toggle(local.done)}>Mark</Button>
<Icon name={local.done ? "check" : "x"} label={local.done ? "Done" : "Open"} />
<TextField label="Icon" bind={local.name} />
<Icon name={local.name} label="Typed" />"#,
    ));
    assert!(s.painted(true).contains(&"Open".to_string()));
    s.press("Button", 0);
    let alt = s.painted(true);
    assert!(alt.contains(&"Done".to_string()), "{alt:?}");
    assert!(!alt.contains(&"Open".to_string()), "{alt:?}");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    s.write("TextField", 0, "no-such-icon");
    assert!(!s.codes().is_empty(), "an unknown name warns");
    s.write("TextField", 0, "heart");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given an `Image` whose asset a press picks and a host that grants one of the two, when
/// the reader presses, then the granted picture is drawn and the refused one shows its alt.
fn an_image_follows_a_press() {
    let host = FixtureHost::default().with_image("harbour", [0u8; 8].to_vec());
    let mut s = Shown::with(
        view(
            "pic: \"harbour\"",
            r#"<Button onClick={set(local.pic, local.pic == "harbour" ? "secret" : "harbour")}>Next</Button>
<Image asset={local.pic} alt={"Picture " + local.pic} />"#,
        ),
        host,
    );
    let first = s.shown("Image", 0);
    s.press("Button", 0);
    assert_eq!(s.local("pic"), Value::str("secret"));
    assert_eq!(
        s.shown("Image", 0),
        "no image: Picture secret",
        "was {first:?}"
    );
    s.press("Button", 0);
    assert_eq!(s.shown("Image", 0), first, "back to the first");
}

/// Given a `Slot` behind an `If`, when the reader opens it with a press, then a granted
/// slot is drawn and a refused one says it is not available; closing removes both.
fn a_slot_shown_by_a_press() {
    let host = FixtureHost::default().with_slot("notes");
    let mut s = Shown::with(
        view(
            "open: false",
            r#"<Button onClick={toggle(local.open)}>Notes</Button>
<If when={local.open}>
  <Slot name="notes" label="Meeting notes" />
  <Slot name="secret" label="Private draft" />
</If>"#,
        ),
        host,
    );
    assert!(!s.is_drawn("Slot", 0));
    s.press("Button", 0);
    assert_eq!(s.shown("Slot", 0), "slot notes");
    let refused = s.shown("Slot", 1);
    assert!(refused.contains("Private draft"), "{refused:?}");
    s.press("Button", 0);
    assert!(!s.is_drawn("Slot", 0) && !s.is_drawn("Slot", 1));
}

/// A list driven by a field and two buttons, drawn from `items`.
fn shopping(items: &str) -> String {
    view(
        "items: [], draft: \"\"",
        &format!(
            r#"<TextField label="Item" bind={{local.draft}} />
<Button onClick={{append(local.items, local.draft); set(local.draft, "")}}>Add</Button>
<Button onClick={{remove(local.items, 0)}}>Drop first</Button>
<List items={{{items}}} empty="Nothing yet." />"#
        ),
    )
}

/// Add each of `items` by typing it and pressing Add, then press Drop first `drop` times.
fn shop(src: &str, items: &[&str], drop: usize) -> Shown {
    let mut s = Shown::of(src);
    for item in items {
        s.focus("TextField", 0);
        s.type_text(item);
        s.press("Button", 0);
    }
    for _ in 0..drop {
        s.press("Button", 1);
    }
    s
}

/// Given a `List` of a local list, when the reader adds items by typing and pressing Add,
/// and removes the first by a press, then the state holds the items in order, the field is
/// cleared after each, and the window draws as a list written with those items; with none
/// left it draws its empty text again, and a remove from an empty list does nothing.
fn a_list_grows_and_shrinks_by_presses() {
    let three = ["Bread", "Milk", "Eggs"];
    let mut s = shop(&shopping("local.items"), &three, 0);
    assert_eq!(s.local("items"), list(&three));
    assert_eq!(s.text("TextField", 0), "", "the field was cleared");
    let written = r#"["Bread", "Milk", "Eggs"]"#;
    let full = s.picture();
    assert_eq!(full, shop(&shopping(written), &three, 0).picture());
    s.press("Button", 1);
    assert_ne!(s.picture(), full, "the first item went");
    assert_eq!(s.local("items"), list(&["Milk", "Eggs"]));
    let two = r#"["Milk", "Eggs"]"#;
    assert_eq!(s.picture(), shop(&shopping(two), &three, 1).picture());
    s.press("Button", 1);
    s.press("Button", 1);
    s.press("Button", 1);
    assert_eq!(
        s.local("items"),
        list(&[]),
        "removing from an empty list does nothing"
    );
    assert_eq!(s.picture(), shop(&shopping("[]"), &three, 4).picture());
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

fn main() {
    runner::run(
        "shown_display",
        &[
            ("a_press_switches_if_and_else", a_press_switches_if_and_else),
            (
                "an_avatar_follows_a_typed_name",
                an_avatar_follows_a_typed_name,
            ),
            ("a_kbd_follows_a_typed_chord", a_kbd_follows_a_typed_chord),
            ("texts_follow_a_field", texts_follow_a_field),
            ("an_icon_follows_state", an_icon_follows_state),
            ("an_image_follows_a_press", an_image_follows_a_press),
            ("a_slot_shown_by_a_press", a_slot_shown_by_a_press),
            (
                "a_list_grows_and_shrinks_by_presses",
                a_list_grows_and_shrinks_by_presses,
            ),
        ],
    );
}
