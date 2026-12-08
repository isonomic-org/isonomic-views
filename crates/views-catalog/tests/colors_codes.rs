// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on a `ColorPicker`, which offers palette colors only, and a `CodeInput`, which
//! takes 1 to 12 digits.

use views_catalog::{PALETTE, PICKER_COLORS, check, component};

fn view(body: &str) -> String {
    format!(
        r#"<View version="0.1" local={{{{ color: null, code: "", n: 6, tried: false, names: ["red"] }}}}>{body}</View>"#
    )
}

fn codes(body: &str) -> Vec<String> {
    let found = check(&view(body)).diagnostics;
    found.into_iter().map(|d| d.code).collect()
}

/// The message and the hint of the one thing wrong with `body`.
fn said(body: &str) -> (String, String) {
    let mut found = check(&view(body)).diagnostics;
    assert_eq!(found.len(), 1, "{body}: {found:?}");
    let d = found.remove(0);
    (d.message, d.hint.unwrap_or_default())
}

fn has_props(tag: &str, props: &[&str]) {
    let c = component(tag).expect(tag);
    for prop in props {
        assert!(c.props.iter().any(|p| p.name == *prop), "{tag}.{prop}");
    }
}

#[test]
fn a_color_picker_offers_palette_names_only() {
    has_props(
        "ColorPicker",
        &[
            "bind",
            "colors",
            "label",
            "description",
            "required",
            "error",
            "disabled",
            "onChange",
        ],
    );
    for name in PICKER_COLORS {
        assert!(PALETTE.contains(name), "{name}");
    }
    for ok in [
        r#"<ColorPicker bind={local.color} />"#,
        r#"<ColorPicker bind={local.color} label="Color" colors={["blue", "chart-3", "gray"]} required />"#,
        r#"<ColorPicker bind={local.color} colors={local.names} onChange={set(local.tried, true)} />"#,
        r#"<ColorPicker bind={local.color} colors={[local.color, "red"]} disabled />"#,
        r#"<Form><ColorPicker bind={local.color} required /><Button type="submit">Save</Button></Form>"#,
        r#"<Icon name="star" color={local.color} />"#,
    ] {
        assert!(codes(ok).is_empty(), "{ok}: {:?}", codes(ok));
    }
    let (msg, hint) = said(r##"<ColorPicker bind={local.color} colors={["blue", "#ff0000"]} />"##);
    assert_eq!(
        msg,
        "colors: '#ff0000' is not a palette color; raw colors are not allowed"
    );
    assert!(hint.starts_with("use one of: blue, green"), "{hint}");
    assert_eq!(
        codes(r#"<ColorPicker bind={local.color} colors={["teal", "navy"]} />"#),
        ["bad-value", "bad-value"],
        "one report for each name that is no palette color, and no second one for the list"
    );
    let (msg, _) = said(r##"<ColorPicker bind={local.color} colors={["#fff"]} />"##);
    assert_eq!(
        msg,
        "colors: '#fff' is not a palette color; raw colors are not allowed"
    );
    assert_eq!(
        codes(r##"<ColorPicker bind={local.color} colors={["#fff"]} />"##),
        ["bad-value"]
    );
    // An empty list offers nothing to pick.
    let (msg, hint) = said(r#"<ColorPicker bind={local.color} colors={[]} required />"#);
    assert_eq!(
        msg,
        "colors: the list is empty, so there is nothing to pick"
    );
    assert!(hint.contains("leave colors out"), "{hint}");
    assert!(codes(r#"<ColorPicker bind={local.color} colors={["blue"]} />"#).is_empty());
}

#[test]
fn a_code_input_takes_one_to_twelve_digits() {
    has_props(
        "CodeInput",
        &[
            "bind",
            "length",
            "groups",
            "masked",
            "label",
            "description",
            "required",
            "error",
            "disabled",
            "onChange",
            "onComplete",
        ],
    );
    for ok in [
        r#"<CodeInput bind={local.code} />"#,
        r#"<CodeInput bind={local.code} length={4} groups={1} masked label="PIN" required />"#,
        r#"<CodeInput bind={local.code} length={12} onComplete={set(local.tried, true)} />"#,
        r#"<CodeInput bind={local.code} length={local.n} error={local.tried ? "Wrong code." : null} />"#,
        r#"<Form><CodeInput bind={local.code} required /><Button type="submit">Verify</Button></Form>"#,
    ] {
        assert!(codes(ok).is_empty(), "{ok}: {:?}", codes(ok));
    }
    for bad in ["0", "13", "4.5", "-6"] {
        let src = format!("<CodeInput bind={{local.code}} length={{{bad}}} />");
        let (msg, hint) = said(&src);
        assert!(msg.starts_with("length: "), "{msg}");
        assert!(msg.ends_with("is not a number of digits"), "{msg}");
        assert_eq!(hint, "use a whole number from 1 to 12");
    }
    // A constant that is not a number at all, written as text or as a literal.
    for src in [
        r#"<CodeInput bind={local.code} length="six" />"#,
        r#"<CodeInput bind={local.code} length={"six"} />"#,
        r#"<CodeInput bind={local.code} length={true} />"#,
    ] {
        assert_eq!(codes(src), ["bad-value"], "{src}");
    }
    let (msg, hint) = said(r#"<CodeInput bind={local.code} length={"six"} />"#);
    assert_eq!(msg, "length: 'six' is not a number of digits");
    assert_eq!(hint, "use a whole number from 1 to 12");
    let (msg, _) = said(r#"<CodeInput bind={local.code} length="six" />"#);
    assert_eq!(msg, "length: 'six' is not a number");
    assert_eq!(
        codes(r#"<CodeInput bind={local.code} onComplete={nope()} />"#).len(),
        1
    );
}
