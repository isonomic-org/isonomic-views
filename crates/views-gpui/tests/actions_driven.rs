// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The actions a press runs, in a hidden window, each driven as a reader would: `remove` by
//! a condition the reader typed, `reset` of one path and of all local state after typing in
//! fields, `open` through the host (and nothing else), `cancel` of a request the host
//! answers later, and `notify` drawn as a notification of the window. Each case checks the
//! state, what the frame drew and what the host was asked.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::component::WindowExt;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>\n{body}\n</View>")
}

/// Given a list and a field, when the reader types a word and presses Remove, then every
/// item equal to it goes, the others keep their order, and the list draws what is left.
fn remove_by_a_typed_condition() {
    let words = |items: &str| {
        view(
            &format!("words: {items}, w: \"\""),
            r#"<TextField label="Word" bind={local.w} />
<Button onClick={remove(local.words, x => x == local.w)}>Remove</Button>
<List items={local.words} empty="None left." />"#,
        )
    };
    let mut s = Shown::of(words(r#"["tea", "milk", "tea", "jam"]"#));
    s.focus("TextField", 0);
    s.type_text("tea");
    s.press("Button", 0);
    assert_eq!(s.local("words"), list(&["milk", "jam"]));
    let mut written = Shown::of(words(r#"["milk", "jam"]"#));
    written.focus("TextField", 0);
    written.type_text("tea");
    written.press("Button", 0);
    assert_eq!(s.picture(), written.picture());
    s.press("Button", 0);
    assert_eq!(
        s.local("words"),
        list(&["milk", "jam"]),
        "nothing more matches"
    );
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

const FORM: &str = r#"<TextField label="Name" bind={local.name} />
<NumberInput label="Seats" bind={local.seats} />
<Button onClick={reset(local.name)}>Reset name</Button>
<Button onClick={reset()}>Reset all</Button>"#;

/// Given two fields the reader changed, when they press Reset name, then only the name
/// goes back to its starting value, in state and in the field; Reset all puts back both.
fn reset_one_path_then_all() {
    let mut s = Shown::of(view("name: \"Ada\", seats: 2", FORM));
    s.focus("TextField", 0);
    s.key("end");
    s.type_text(" L");
    s.write("NumberInput", 0, "7");
    assert_eq!(s.local("name"), Value::str("Ada L"));
    assert_eq!(s.local("seats"), Value::Num(7.0));
    s.press("Button", 0);
    assert_eq!(s.local("name"), Value::str("Ada"));
    assert_eq!(s.text("TextField", 0), "Ada", "the field shows it");
    assert_eq!(
        s.local("seats"),
        Value::Num(7.0),
        "the other field keeps its value"
    );
    s.write("TextField", 0, "Grace");
    s.press("Button", 1);
    assert_eq!(s.local("name"), Value::str("Ada"));
    assert_eq!(s.local("seats"), Value::Num(2.0));
    assert_eq!(s.text("TextField", 0), "Ada");
    assert_eq!(s.text("NumberInput", 0), "2");
}

/// Given a button that opens a record named by a field, when the reader types an id and
/// presses it, then the host is asked to open exactly that target, once per press.
fn open_goes_through_the_host() {
    let mut s = Shown::with(
        view(
            "id: \"\"",
            r#"<TextField label="Record" bind={local.id} />
<Button onClick={open("record:" + local.id)}>Open</Button>"#,
        ),
        FixtureHost::default(),
    );
    s.focus("TextField", 0);
    s.type_text("42");
    s.press("Button", 0);
    s.tab();
    s.key("enter");
    let host = s.host.clone().expect("a fixture host");
    let opened = host.opened.borrow().clone();
    assert_eq!(opened, ["record:42", "record:42"]);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

const LOAD: &str = r#"<Button onClick={set(local.status, "loading"); query("orders", {}, local.rows); set(local.status, "loaded")}>Load</Button>
<Button onClick={cancel("orders"); set(local.status, "stopped")}>Stop</Button>
<Text>{local.status}: {count(local.rows)}</Text>"#;

/// Given a query the host answers later, when the reader presses Load and then Stop, then
/// nothing waits any more, the host hears the cancel, and a late answer changes nothing;
/// a second Load that is answered runs the rest.
fn cancel_drops_a_late_answer() {
    let host = FixtureHost::default().with_later("orders");
    let mut s = Shown::with(view("status: \"idle\", rows: []", LOAD), host);
    s.press("Button", 0);
    assert_eq!(s.shown("Text", 0), "loading: 0");
    let waiting = s.read(|p, _| p.waiting());
    assert_eq!(waiting.len(), 1, "{waiting:?}");
    let ticket = waiting[0].0;
    s.press("Button", 1);
    assert!(s.read(|p, _| p.waiting()).is_empty());
    let host = s.host.clone().expect("a fixture host");
    assert_eq!(host.cancelled.borrow().as_slice(), [ticket]);
    let rows = Value::list(vec![Value::Num(1.0), Value::Num(2.0)]);
    s.update(|p, cx| p.settle(ticket, Ok(rows.clone()), cx));
    assert_eq!(
        s.shown("Text", 0),
        "stopped: 0",
        "the late answer is ignored"
    );
    s.press("Button", 0);
    let again = s.read(|p, _| p.waiting())[0].0;
    assert_ne!(again, ticket);
    s.update(|p, cx| p.settle(again, Ok(rows), cx));
    assert_eq!(s.shown("Text", 0), "loaded: 2");
}

/// The notifications the window shows.
fn notes(s: &mut Shown) -> usize {
    s.window(|window, cx| window.notifications(cx).len())
}

/// Given a button that notifies with a typed text, when the reader presses it, then the
/// window shows a notification and the host was told the text; nothing shows before.
fn notify_shows_a_notification() {
    let mut s = Shown::with(
        view(
            "t: \"\"",
            r#"<TextField label="Message" bind={local.t} />
<Button onClick={notify("Saved " + local.t, "success")}>Save</Button>"#,
        ),
        FixtureHost::default(),
    );
    assert_eq!(notes(&mut s), 0);
    s.focus("TextField", 0);
    s.type_text("draft");
    s.press("Button", 0);
    assert_eq!(notes(&mut s), 1);
    let host = s.host.clone().expect("a fixture host");
    assert_eq!(host.said.borrow().as_slice(), ["Saved draft"]);
}

fn main() {
    runner::run(
        "actions_driven",
        &[
            ("remove_by_a_typed_condition", remove_by_a_typed_condition),
            ("reset_one_path_then_all", reset_one_path_then_all),
            ("open_goes_through_the_host", open_goes_through_the_host),
            ("cancel_drops_a_late_answer", cancel_drops_a_late_answer),
            ("notify_shows_a_notification", notify_shows_a_notification),
        ],
    );
}
