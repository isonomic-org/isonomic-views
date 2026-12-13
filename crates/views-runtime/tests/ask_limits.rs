// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The lengths a question keeps: its title and its two labels are cut to `MAX_LABEL_CHARS`
//! characters and its text to `MAX_NOTICE_CHARS`, each cut ending in an ellipsis.

use std::rc::Rc;

use views_ir::{Doc, Limits};
use views_runtime::{
    Ask, Effect, FixtureHost, MAX_LABEL_CHARS, MAX_NOTICE_CHARS, MemoryStore, Runtime,
};

/// The question an `onLoad` of `confirm(arg)` asks.
fn ask(arg: &str) -> Ask {
    let src = format!(r#"<View onLoad={{confirm({arg})}}><Text>Hi</Text></View>"#);
    let rt = Runtime::new(
        Doc::parse(&src, &Limits::default()),
        Rc::new(FixtureHost::default()),
        MemoryStore::handle(),
        Limits::default(),
    );
    match rt.load().as_slice() {
        [Effect::Confirm(a)] => a.clone(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn labels_are_cut_to_forty_characters_and_the_text_to_two_hundred_and_forty() {
    assert_eq!(MAX_LABEL_CHARS, 40);
    assert_eq!(MAX_NOTICE_CHARS, 240);
    let at = "a".repeat(40);
    let over = "é".repeat(41);
    let long = "b".repeat(300);
    let a = ask(&format!(
        r#"{{title: "{over}", text: "{long}", ok: "{at}", cancel: "{over}"}}"#
    ));
    assert_eq!(a.ok, at, "exactly 40 stays");
    let cut = format!("{}…", "é".repeat(39));
    assert_eq!(a.title, cut, "cut by characters, not bytes");
    assert_eq!(a.cancel, cut);
    assert_eq!(a.text.chars().count(), 240);
    assert!(a.text.ends_with('…'));
}

#[test]
fn empty_labels_are_the_defaults() {
    let a = ask(r#"{text: "Sure?"}"#);
    assert_eq!((a.ok.as_str(), a.cancel.as_str()), ("OK", "Cancel"));
}
