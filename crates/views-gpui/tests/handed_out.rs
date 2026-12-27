// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a press hands out through the host, in a hidden window: `copy` puts the text on the
//! clipboard and says so, a refused copy leaves the clipboard alone, and a `FileInput` shows
//! the file the host gave and says it with the control.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use std::collections::BTreeMap;
use std::rc::Rc;

use field_support::*;
use ui::component::WindowExt;
use views_ir::Limits;
use views_runtime::{DenyAll, FixtureHost, Value};

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>\n{body}\n</View>")
}

fn clipboard(s: &mut Shown) -> Option<String> {
    s.cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()))
}

fn notes(s: &mut Shown) -> usize {
    s.window(|window, cx| window.notifications(cx).len())
}

/// Given a copy button the host allows, when the reader presses it, then the text is on the
/// clipboard and a notification says it was copied.
fn a_press_copies_and_says_so() {
    let mut s = Shown::with(
        view(
            "code: \"A-17\"",
            r#"<Button icon="copy" onClick={copy("Code " + local.code)}>Copy code</Button>"#,
        ),
        FixtureHost::default(),
    );
    assert_eq!(notes(&mut s), 0);
    s.press("Button", 0);
    assert_eq!(clipboard(&mut s).as_deref(), Some("Code A-17"));
    assert_eq!(notes(&mut s), 1);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given the default host, when the reader presses a copy button, then nothing reaches the
/// clipboard and the button carries the refusal.
fn a_refused_copy_leaves_the_clipboard() {
    let src = view("", r#"<Button onClick={copy("secret")}>Copy</Button>"#);
    let mut s = Shown::open(src, Rc::new(DenyAll), Limits::default(), 400.0);
    s.press("Button", 0);
    assert_ne!(clipboard(&mut s).as_deref(), Some("secret"));
    assert_eq!(notes(&mut s), 0);
    assert_eq!(s.codes(), ["action"]);
}

fn file(name: &str) -> Value {
    let mut m = BTreeMap::new();
    m.insert("name".to_string(), Value::str(name));
    m.insert("size".to_string(), Value::Num(120.0));
    m.insert("type".to_string(), Value::str("text/csv"));
    m.insert("asset".to_string(), Value::str("upload:1"));
    Value::map(m)
}

/// Given a file input the host answers, when the reader presses it, then the file is stored
/// as a name, a size, a type and an asset, its name is drawn, and the control says it.
fn a_chosen_file_is_drawn_and_said() {
    let host = FixtureHost::default().with_files(Value::list(vec![file("/files/a/rows.csv")]));
    let mut s = Shown::with(
        view(
            "f: null",
            r#"<FileInput bind={local.f} label="Data" accept=".csv" />"#,
        ),
        host,
    );
    assert!(s.shown("FileInput", 0).contains("No file chosen"));
    s.press("FileInput", 0);
    assert_eq!(s.local("f").field("name"), Value::str("rows.csv"));
    assert_eq!(s.local("f").field("asset"), Value::str("upload:1"));
    assert!(s.shown("FileInput", 0).contains("rows.csv"));
    assert!(s.painted(false).iter().any(|t| t.contains("rows.csv")));
}

/// Given a file input the host answers later, when the answer comes, then the file is stored.
fn a_later_answer_is_stored() {
    let mut s = Shown::with(
        view("f: null", r#"<FileInput bind={local.f} label="Data" />"#),
        FixtureHost::default(),
    );
    s.press("FileInput", 0);
    let host = s.host.clone().expect("a fixture host");
    let ticket = host.asked.borrow()[0].0;
    s.update(|p, cx| p.files_chosen(ticket, Ok(file("b.csv")), cx));
    assert_eq!(s.local("f").field("name"), Value::str("b.csv"));
}

fn main() {
    runner::run(
        "handed_out",
        &[
            ("a_press_copies_and_says_so", a_press_copies_and_says_so),
            (
                "a_refused_copy_leaves_the_clipboard",
                a_refused_copy_leaves_the_clipboard,
            ),
            (
                "a_chosen_file_is_drawn_and_said",
                a_chosen_file_is_drawn_and_said,
            ),
            ("a_later_answer_is_stored", a_later_answer_is_stored),
        ],
    );
}
