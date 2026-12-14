// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The actions a view written in a conversation declares: read when they are sound, refused
//! with one `view-action` diagnostic when they are not, and outside the base tier.

use views_catalog::{MAX_ACTIONS, Tier, check, check_in, view_actions};
use views_ir::{Doc, Limits};

fn view(actions: &str) -> String {
    format!(
        "<View version=\"0.1\" local={{{{ n: 1 }}}} actions={{{actions}}}><Button onClick={{call(\"book\", {{flight: \"AB1\"}})}}>Book</Button></View>"
    )
}

fn faults(actions: &str) -> Vec<String> {
    check_in(&view(actions), Tier::Conversation)
        .diagnostics
        .into_iter()
        .filter(|d| d.code == "view-action")
        .map(|d| d.message)
        .collect()
}

const SOUND: &str = r#"[{name: "book", label: "Book this flight", values: {flight: "text", seats: "number", window: "boolean"}}, {name: "more", label: "Show me more"}]"#;

#[test]
fn a_sound_declaration_is_read_and_checks_clean() {
    let src = view(SOUND);
    let r = check_in(&src, Tier::Conversation);
    assert!(r.ok, "{:?}", r.diagnostics);
    let actions = view_actions(&Doc::parse(&src, &Limits::default()));
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].name, "book");
    assert_eq!(actions[0].label, "Book this flight");
    assert_eq!(
        actions[0].values,
        [
            ("flight".to_string(), "text"),
            ("seats".to_string(), "number"),
            ("window".to_string(), "boolean"),
        ]
    );
    assert_eq!(actions[0].kind("seats"), Some("number"));
    assert_eq!(actions[0].kind("price"), None);
    assert!(actions[1].values.is_empty());
}

#[test]
fn the_base_tier_refuses_a_declaration() {
    let r = check(&view(SOUND));
    assert!(!r.ok);
    assert!(r.diagnostics.iter().any(|d| d.code == "outside-tier"));
    let plain = "<View version=\"0.1\"><Text>x</Text></View>";
    assert!(view_actions(&Doc::parse(plain, &Limits::default())).is_empty());
    assert!(check(plain).ok);
}

#[test]
fn each_fault_is_named_and_declares_nothing() {
    let many = (0..=MAX_ACTIONS)
        .map(|i| format!("{{name: \"a{i}\", label: \"A\"}}"))
        .collect::<Vec<_>>()
        .join(", ");
    let cases = [
        ("local.n", "written out in full"),
        ("{name: \"book\"}", "a list of records"),
        (&format!("[{many}]") as &str, "at most"),
        ("[1]", "must be a record"),
        (
            "[{name: \"book\", label: \"B\", colour: \"red\"}]",
            "not a field",
        ),
        ("[{name: \"Book\", label: \"B\"}]", "lower case"),
        ("[{name: 3, label: \"B\"}]", "must be text"),
        ("[{name: \"approve_payment\", label: \"Pay\"}]", "consent"),
        ("[{name: \"grant_permission\", label: \"Yes\"}]", "consent"),
        (
            "[{name: \"book\", label: \"B\"}, {name: \"book\", label: \"C\"}]",
            "repeats",
        ),
        ("[{name: \"book\", label: \"  \"}]", "label"),
        (
            "[{name: \"book\", label: \"B\", values: {seats: \"many\"}}]",
            "one of",
        ),
        (
            "[{name: \"book\", label: \"B\", values: [\"text\"]}]",
            "record of kinds",
        ),
        (
            "[{name: \"book\", label: \"B\", values: {\"Seat No\": \"text\"}}]",
            "the name",
        ),
    ];
    for (actions, words) in cases {
        let f = faults(actions);
        assert_eq!(f.len(), 1, "{actions}: {f:?}");
        assert!(f[0].contains(words), "{actions}: {f:?}");
        let src = view(actions);
        assert!(
            view_actions(&Doc::parse(&src, &Limits::default())).is_empty(),
            "{actions}"
        );
    }
    let long = format!("[{{name: \"book\", label: \"{}\"}}]", "a".repeat(81));
    assert_eq!(faults(&long).len(), 1);
}

#[test]
fn a_text_declaration_is_refused() {
    let src = r#"<View version="0.1" actions="book"><Text>x</Text></View>"#;
    let r = check_in(src, Tier::Conversation);
    let f: Vec<_> = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "view-action")
        .collect();
    assert_eq!(f.len(), 1, "{:?}", r.diagnostics);
    assert!(f[0].hint.is_some());
}
