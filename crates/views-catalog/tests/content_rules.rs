// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Content rules: warnings, so the view is still drawn, for a button with only an icon and no
//! name, a field with no label, a heading that skips a level and a password in shared state.

use views_catalog::{check, content_rules};
use views_ir::{Doc, Limits, Severity};

fn view(body: &str) -> String {
    format!(
        r#"<View version="0.1" local={{{{ pw: "", n: 1 }}}} shared={{{{ pw: "" }}}}>{body}</View>"#
    )
}

/// What a check says of `body`, with the field-label rule added, as a host that wants every
/// field labelled does.
fn codes(body: &str) -> Vec<String> {
    let src = view(body);
    let r = check(&src);
    assert!(r.ok, "{body}: {:?}", r.diagnostics);
    let mut all = r.diagnostics;
    let extra = content_rules(&Doc::parse(&src, &Limits::default()));
    all.extend(
        extra
            .into_iter()
            .filter(|d| d.code == "field-without-label"),
    );
    assert!(all.iter().all(|d| d.severity == Severity::Warning));
    all.into_iter().map(|d| d.code).collect()
}

#[test]
fn content_rules_warn() {
    for (body, code) in [
        (r#"<Button icon="plus" />"#, "icon-button-without-label"),
        (
            r#"<Button icon="plus" label="" />"#,
            "icon-button-without-label",
        ),
        (
            r#"<Button icon="plus" label="  " />"#,
            "icon-button-without-label",
        ),
        (r#"<TextField bind={local.pw} />"#, "field-without-label"),
        (r#"<Checkbox bind={local.pw} />"#, "field-without-label"),
        (
            r#"<Heading level={1}>A</Heading><Heading level={3}>B</Heading>"#,
            "heading-skip",
        ),
        (
            r#"<Heading level="1">A</Heading><Heading>B</Heading><Heading level={4}>C</Heading>"#,
            "heading-skip",
        ),
        (
            r#"<TextField type="password" label="Password" bind={shared.pw} />"#,
            "secret-in-shared",
        ),
    ] {
        assert_eq!(codes(body), vec![code.to_string()], "{body}");
    }
}

#[test]
fn content_rules_stay_quiet_on_good_content() {
    for body in [
        r#"<Button icon="plus">Add</Button>"#,
        r#"<Tooltip text="Add a row"><Button icon="plus" /></Tooltip>"#,
        r#"<Button icon="plus">{"Add"}</Button>"#,
        r#"<Button icon="plus" label="Add a row" />"#,
        r#"<ButtonGroup label="Rows"><Button icon="plus" label="Add" /></ButtonGroup>"#,
        r#"<TextField label="Name" bind={local.pw} />"#,
        r#"<Heading level={1}>A</Heading><Heading level={2}>B</Heading><Heading level={1}>C</Heading><Heading level={2}>D</Heading>"#,
        r#"<Heading level={3}>Starts low</Heading><Heading level={4}>B</Heading>"#,
        r#"<Heading level={local.n}>A</Heading><Heading level={4}>B</Heading>"#,
        r#"<TextField type="password" label="Password" bind={local.pw} />"#,
        r#"<TextField label="Shared note" bind={shared.pw} />"#,
    ] {
        assert!(codes(body).is_empty(), "{body}: {:?}", codes(body));
    }
}

#[test]
fn a_check_leaves_the_field_label_rule_to_the_host() {
    let src = view(r#"<TextField bind={local.pw} placeholder="Search" />"#);
    assert!(check(&src).diagnostics.is_empty());
    let all = content_rules(&Doc::parse(&src, &Limits::default()));
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].code, "field-without-label");
}

#[test]
fn headings_are_counted_through_if_and_for() {
    let body = r#"<Heading level={1}>A</Heading><If when={true}><For each={[1]} as="i"><Heading level={3}>{i}</Heading></For></If>"#;
    assert_eq!(codes(body), vec!["heading-skip".to_string()]);
}

#[test]
fn an_icon_only_button_without_a_name_still_draws() {
    // A warning, not an error: stored views with such a button must keep drawing.
    for body in [
        r#"<Button icon="plus" />"#,
        r#"<Button icon="plus" label="" />"#,
        r#"<Toggle icon="text-bold" bind={local.b} />"#,
        r#"<Toggle icon="text-bold" label="" bind={local.b} />"#,
        r#"<Toggle icon="text-bold" iconOnly label=" " bind={local.b} />"#,
    ] {
        let r = check(&view(body));
        assert!(r.ok, "{body}: {:?}", r.diagnostics);
        let d = r
            .diagnostics
            .iter()
            .find(|d| d.code == "icon-button-without-label")
            .unwrap_or_else(|| panic!("{body}: {:?}", r.diagnostics));
        assert_eq!(d.severity, Severity::Warning);
        assert!(d.hint.as_deref().is_some_and(|h| h.contains("label=")));
    }
    let named = check(&view(
        r#"<Toggle icon="text-bold" label="Bold" bind={local.b} />"#,
    ));
    assert!(named.diagnostics.is_empty(), "{:?}", named.diagnostics);
}

#[test]
fn each_warning_says_what_a_reader_hears_and_how_to_fix_it() {
    let r = check(&view(r#"<Button icon="plus" />"#));
    let d = &r.diagnostics[0];
    assert!(d.message.contains("screen reader"), "{}", d.message);
    assert!(d.hint.as_deref().is_some_and(|h| h.contains("Tooltip")));
}
