// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Nearest-name hints for components, props, functions and icons; the root of a view; and
//! literal values and locations the validator refuses.

use views_catalog::check;

fn view(body: &str) -> String {
    format!(r#"<View version="0.1">{body}</View>"#)
}

/// The hint of the first diagnostic with `code`.
fn hint(body: &str, code: &str) -> Option<String> {
    check(&view(body))
        .diagnostics
        .into_iter()
        .find(|d| d.code == code)
        .unwrap_or_else(|| panic!("no {code} for {body}"))
        .hint
}

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

#[test]
fn a_near_name_carries_a_hint() {
    let h = |body, code| hint(body, code).unwrap_or_default();
    assert!(h("<Buton>Go</Buton>", "unknown-component").contains("Button"));
    assert!(h(r#"<Text tne="muted">x</Text>"#, "unknown-prop").contains("tone"));
    assert!(h("<Text>{uper(\"a\")}</Text>", "unknown-function").contains("upper"));
    assert!(h(r#"<Icon name="trash-22" />"#, "bad-value").contains("trash"));
}

#[test]
fn a_name_of_one_or_two_letters_gets_no_hint() {
    assert_eq!(hint("<Bx>Go</Bx>", "unknown-component"), None);
    assert_eq!(hint(r#"<Text q="1">x</Text>"#, "unknown-prop"), None);
}

#[test]
fn the_root_is_one_view() {
    assert_eq!(codes("<Row/>"), ["root-not-view"]);
    assert!(codes("words <View version=\"0.1\"/>").contains(&"outside-root".to_string()));
    assert!(
        codes(r#"<View version="0.1"/><View version="0.1"/>"#).contains(&"extra-root".to_string())
    );
    assert_eq!(
        codes(&view(r#"<Col><View version="0.1"/></Col>"#)),
        ["nested-view"]
    );
}

#[test]
fn a_child_a_component_does_not_take_is_invalid() {
    assert_eq!(
        codes(&view(r#"<Text><Button>Go</Button></Text>"#)),
        ["invalid-child"]
    );
}

#[test]
fn a_literal_outside_its_type_enum_or_range_is_a_bad_value() {
    for body in [
        r#"<Text lines="many">x</Text>"#,
        r#"<NumberInput bind={local.n} min="NaN" />"#,
        r#"<NumberInput bind={local.n} max="1e999" />"#,
        r#"<Text size="huge">x</Text>"#,
    ] {
        assert!(
            codes(&view(body)).contains(&"bad-value".to_string()),
            "{body}: {:?}",
            codes(&view(body))
        );
    }
}

#[test]
fn a_location_outside_the_view_is_not_allowed() {
    for src in [
        "https://example.com/a.png",
        "data:image/png;base64,AAAA",
        "/etc/passwd",
        "../a.png",
    ] {
        let body = format!(r#"<Image asset="{src}" alt="a" />"#);
        assert!(
            codes(&view(&body)).contains(&"url-not-allowed".to_string()),
            "{src}: {:?}",
            codes(&view(&body))
        );
    }
}

#[test]
fn a_short_name_that_differs_only_in_case_keeps_its_hint() {
    let h = hint(r#"<Avatar name="A" size="LG" />"#, "bad-value");
    assert!(h.as_deref().is_some_and(|h| h.contains("lg")), "{h:?}");
}
