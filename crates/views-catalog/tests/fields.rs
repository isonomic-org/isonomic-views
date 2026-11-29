// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on what stands around a form field: help text, the required mark and the error.

use views_catalog::{check, component};

fn codes(src: &str) -> Vec<String> {
    check(src).diagnostics.into_iter().map(|d| d.code).collect()
}

#[test]
fn fields_take_help_a_mark_and_an_error() {
    let view = |body: &str| {
        format!(
            r#"<View version="0.1" local={{{{ s: "", n: 0, d: null, tried: false }}}}>{body}</View>"#
        )
    };
    for tag in [
        "TextField",
        "TextArea",
        "NumberInput",
        "Select",
        "DatePicker",
    ] {
        let c = component(tag).expect(tag);
        for prop in ["description", "required", "error"] {
            assert!(c.props.iter().any(|p| p.name == prop), "{tag}.{prop}");
        }
    }
    for ok in [
        r#"<TextField bind={local.s} label="Name" required description="Shown to others." error={local.tried && local.s == "" ? "Enter a name." : null} />"#,
        r#"<NumberInput bind={local.n} required={local.tried} error="Too low" />"#,
        r#"<Select bind={local.s} options={["a", "b"]} description="Pick one" error={null} />"#,
        r#"<DatePicker bind={local.d} required error={local.d == null ? "Pick a day." : ""} />"#,
        r#"<Slider bind={local.n} description="From 0 to 100." />"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"<Slider bind={local.n} error="No" />"#, "unknown-prop"),
        (
            r#"<Checkbox bind={local.tried} label="x" required />"#,
            "unknown-prop",
        ),
        (
            r#"<TextField bind={local.s} error={locals.s} />"#,
            "unknown-name",
        ),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    assert!(views_catalog::authoring_guide(&[]).contains("error={"));
}
