// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A number prop written as a literal takes only finite numbers.

use views_catalog::check;

fn codes(body: &str) -> Vec<String> {
    let src = format!(r#"<View version="0.1">{body}</View>"#);
    check(&src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

const NOT_NUMBERS: [&str; 7] = ["NaN", "nan", "inf", "-inf", "infinity", "1e400", "-1e400"];

#[test]
fn a_number_prop_takes_only_finite_numbers() {
    for v in NOT_NUMBERS {
        let body = format!(r#"<Slider bind={{local.x}} max="{v}" />"#);
        assert_eq!(codes(&body), ["bad-value"], "{body}");
        let body = format!(r#"<Slider bind={{local.x}} min="{v}" max="5" />"#);
        assert_eq!(codes(&body), ["bad-value"], "{body}");
    }
    assert!(codes(r#"<Slider bind={local.x} min="-2.5" max="1e3" />"#).is_empty());
}

#[test]
fn props_with_their_own_checks_report_a_word_once() {
    for v in NOT_NUMBERS {
        for body in [
            format!(r#"<TagInput bind={{local.t}} max="{v}" />"#),
            format!(r#"<CodeInput bind={{local.c}} length="{v}" />"#),
            format!(r#"<Text lines="{v}">a</Text>"#),
        ] {
            assert_eq!(codes(&body), ["bad-value"], "{body}");
        }
    }
}

#[test]
fn a_word_in_a_binding_is_a_name_not_a_number() {
    for body in [
        r#"<TagInput bind={local.t} max={inf} />"#,
        r#"<Text lines={NaN}>a</Text>"#,
        r#"<CodeInput bind={local.c} length={inf} />"#,
        r#"<CodeInput bind={local.c} length={NaN} />"#,
    ] {
        assert_eq!(codes(body), ["unknown-name"], "{body}");
    }
    // Formulas have no exponent: only the syntax error, no second report of the value.
    for body in [
        r#"<TagInput bind={local.t} max={1e400} />"#,
        r#"<CodeInput bind={local.c} length={1e400} />"#,
        r#"<Text lines={1e400}>a</Text>"#,
        r#"<CodeInput bind={local.c} length={+20} />"#,
        r#"<CodeInput bind={local.c} length={20.} />"#,
        r#"<Text lines={.5}>a</Text>"#,
        r#"<TagInput bind={local.t} max={-.5} />"#,
    ] {
        assert_eq!(codes(body), ["expr-syntax"], "{body}");
    }
    // A binding of digits is still checked.
    assert_eq!(
        codes(r#"<CodeInput bind={local.c} length={20} />"#),
        ["bad-value"]
    );
    assert_eq!(
        codes(r#"<TagInput bind={local.t} max={-1} />"#),
        ["bad-value"]
    );
}
