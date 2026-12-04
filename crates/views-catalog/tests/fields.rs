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

#[test]
fn radios_stars_field_types_and_help_on_toggles() {
    let view = |body: &str| {
        format!(
            r#"<View version="0.1" local={{{{ plan: "m", stars: 0, pw: "", on: false, tried: false }}}}>{body}</View>"#
        )
    };
    for tag in ["RadioGroup", "Rating", "SegmentedControl"] {
        let c = component(tag).expect(tag);
        for prop in ["label", "description", "required", "error"] {
            assert!(c.props.iter().any(|p| p.name == prop), "{tag}.{prop}");
        }
    }
    for ok in [
        r#"<RadioGroup bind={local.plan} label="Plan" required options={[{label: "Monthly", value: "m", description: "Cancel any time."}, "Yearly"]} direction="horizontal" onChange={set(local.tried, true)} />"#,
        r#"<Rating bind={local.stars} max={10} label="How was it?" error={local.tried && local.stars == 0 ? "Pick a rating." : null} />"#,
        r#"<TextField bind={local.pw} type="password" label="Password" />"#,
        r#"<TextField bind={local.pw} type="email" error={isEmail(local.pw) ? null : "Enter an address."} />"#,
        r#"<TextField bind={local.pw} type="search" placeholder="Search" />"#,
        r#"<Checkbox bind={local.on} label="I agree" description="Read the terms first." error={local.tried && !local.on ? "Agree to go on." : null} />"#,
        r#"<Switch bind={local.on} label="Alerts" description="By email." />"#,
        r#"<SegmentedControl bind={local.plan} options={["m", "y"]} label="Billing" description="Change it later." />"#,
    ] {
        assert!(codes(&view(ok)).is_empty(), "{ok}: {:?}", codes(&view(ok)));
    }
    for (bad, code) in [
        (r#"<RadioGroup bind={local.plan} />"#, "missing-prop"),
        (
            r#"<RadioGroup bind={local.plan} options={["a"]} direction="diagonal" />"#,
            "bad-value",
        ),
        (
            r#"<TextField bind={local.pw} type="secret" />"#,
            "bad-value",
        ),
        (r#"<Rating bind={local.stars} max="lots" />"#, "bad-value"),
        (r#"<Switch bind={local.on} required />"#, "unknown-prop"),
    ] {
        assert_eq!(codes(&view(bad)), [code], "{bad}");
    }
    let guide = views_catalog::authoring_guide(&[]);
    for word in ["<RadioGroup", "<Rating", "type=\"password\"", "isEmail("] {
        assert!(guide.contains(word), "{word}");
    }
}
