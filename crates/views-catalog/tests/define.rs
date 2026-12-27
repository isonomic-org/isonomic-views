// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Templates as the validator sees them: uses are checked as what they stand for, and the
//! misuses a model makes are reported with a code and a hint.

use views_catalog::check;

fn codes(src: &str) -> Vec<(String, Option<String>)> {
    check(src)
        .diagnostics
        .into_iter()
        .map(|d| (d.code, d.hint))
        .collect()
}

#[test]
fn a_template_and_its_uses_validate() {
    let src = r#"<View version="0.1">
<Define name="Metric" params="label value"><Stat label={label} value={value} /></Define>
<Row><Metric label="Users" value={shared.users} /><Metric label="Seats" value={3} /></Row>
</View>"#;
    let r = check(src);
    assert!(r.ok, "{:?}", r.diagnostics);
}

#[test]
fn a_use_is_checked_as_what_it_stands_for() {
    // The template's Stat lacks a required label when the use gives none: that is reported
    // where the template wrote it.
    let src = r#"<View version="0.1"><Define name="M" params="v"><Slider bind={v} /></Define><M v={1} /></View>"#;
    assert!(
        codes(src).iter().any(|(c, _)| c == "bad-bind"),
        "{:?}",
        codes(src)
    );
}

#[test]
fn misuses_are_reported() {
    let named_like = r#"<View version="0.1"><Define name="Text"><Badge>x</Badge></Define></View>"#;
    assert!(codes(named_like).iter().any(|(c, _)| c == "define-name"));
    let before =
        r#"<View version="0.1"><Metric /><Define name="Metric"><Text>m</Text></Define></View>"#;
    let c = codes(before);
    let unknown = c.iter().find(|(c, _)| c == "unknown-component").unwrap();
    assert!(
        unknown
            .1
            .as_deref()
            .unwrap()
            .contains("above its first use")
    );
    let nested = r#"<View version="0.1"><Card><Define name="Metric" /></Card></View>"#;
    assert!(
        codes(nested)
            .iter()
            .any(|(c, _)| c == "misplaced" || c == "define-name")
    );
    let looping = r#"<View version="0.1"><Define name="A"><A /></Define><A /></View>"#;
    assert!(codes(looping).iter().any(|(c, _)| c == "define-recursive"));
}
