// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The icon names in the item records of a `List` written as a constant are checked like the
//! name of an `Icon`: an unknown one is a `bad-value` warning with the same message and hint.

use views_catalog::check;
use views_ir::Severity;

/// The `bad-value` diagnostics of a view with this body: severity, message and hint.
fn bad(body: &str) -> Vec<(Severity, String, Option<String>)> {
    check(&format!(
        "<View version=\"0.1\" local={{{{ i: \"nope\" }}}}>{body}</View>"
    ))
    .diagnostics
    .into_iter()
    .filter(|d| d.code == "bad-value")
    .map(|d| (d.severity, d.message, d.hint))
    .collect()
}

#[test]
fn an_unknown_icon_in_a_constant_list_is_a_warning() {
    let found =
        bad(r#"<List items={[{title: "A", icon: "nope"}, {title: "B", icon: "trash-22"}]} />"#);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found.iter().all(|(s, ..)| *s == Severity::Warning),
        "{found:?}"
    );
    assert_eq!(found[0].1, "items: 'nope' is not a known icon");
    assert_eq!(found[1].1, "items: 'trash-22' is not a known icon");
    // The hint is the one an `Icon name` gets.
    let icon = bad(r#"<Icon name="trash-22" />"#);
    assert_eq!(found[1].2, icon[0].2);
    assert!(found[1].2.as_deref().unwrap_or_default().contains("trash"));
}

#[test]
fn known_empty_and_computed_icons_are_not_reported() {
    for body in [
        r#"<List items={[{title: "A", icon: "star"}, "Plain", {title: "B"}]} />"#,
        r#"<List items={[{title: "A", icon: ""}]} />"#,
        r#"<List items={[{title: "A", icon: local.i}]} />"#,
        r#"<List items={local.rows} />"#,
        r#"<List items={[{title: "A", badge: "nope"}]} />"#,
    ] {
        assert!(bad(body).is_empty(), "{body}: {:?}", bad(body));
    }
}
