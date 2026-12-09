// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The `label` of `Icon` and `Slot`: optional text, a literal or an expression, documented as
//! the name read out rather than drawn text; and the icon hint the validator and the renderer
//! share.

use views_catalog::{Type, check, component, icon_hint, suggest_icons};

/// The codes and hints of a view with this body.
fn diags(body: &str) -> Vec<(String, Option<String>)> {
    check(&format!(
        "<View version=\"0.1\" local={{{{ l: \"Due soon\" }}}}>{body}</View>"
    ))
    .diagnostics
    .into_iter()
    .map(|d| (d.code, d.hint))
    .collect()
}

/// Given the catalog, when `Icon label` is read, then it is optional text, the icon's role is
/// `img`, a literal and an expression label validate, and the doc says the label is read out
/// and not drawn, not that it is a visible label.
#[test]
fn icon_label_is_optional_text_read_out_not_drawn() {
    let c = component("Icon").expect("Icon");
    let p = c.prop("label").expect("label");
    assert_eq!(p.ty, Type::Text);
    assert!(!p.required);
    assert_eq!(c.role, "img");
    assert_ne!(p.doc, "Visible label.");
    assert!(
        p.doc.contains("read out") && p.doc.contains("not drawn"),
        "{}",
        p.doc
    );
    assert!(p.doc.contains("decorative"), "{}", p.doc);
    for body in [
        r#"<Icon name="star" label="Favourite" />"#,
        r#"<Icon name="star" label={local.l} />"#,
        r#"<Icon name="star" />"#,
    ] {
        assert!(diags(body).is_empty(), "{body}: {:?}", diags(body));
    }
}

/// Given the catalog, when `Slot label` is read, then it is optional text that may be a
/// literal, an expression or absent, and its doc says it names the content and the notice.
#[test]
fn slot_label_is_optional_text_that_may_be_bound() {
    let c = component("Slot").expect("Slot");
    let p = c.prop("label").expect("label");
    assert_eq!(p.ty, Type::Text);
    assert!(!p.required);
    assert_eq!(c.role, "group");
    assert!(
        p.doc.starts_with("Accessible name of the content"),
        "{}",
        p.doc
    );
    assert!(p.doc.contains("notice"), "{}", p.doc);
    for body in [
        r#"<Slot name="notes" label="Meeting notes" />"#,
        r#"<Slot name="notes" label={local.l} />"#,
        r#"<Slot name="notes" />"#,
    ] {
        assert!(diags(body).is_empty(), "{body}: {:?}", diags(body));
    }
}

/// Given wrong icon names, when the validator reports a literal one, then its hint is
/// `icon_hint`, the hint the renderer gives the same name from an expression.
#[test]
fn the_validator_and_the_renderer_share_the_icon_hint() {
    for bad in ["trash-2", "serch", "zzzzqqq"] {
        let d = diags(&format!("<Icon name=\"{bad}\" />"));
        assert_eq!(d.len(), 1, "{bad}: {d:?}");
        assert_eq!(d[0].0, "bad-value");
        assert_eq!(d[0].1.as_deref(), Some(icon_hint(bad).as_str()), "{bad}");
    }
    assert!(icon_hint("trash-2").contains("trash-can"));
    assert_eq!(icon_hint("zzzzqqq"), "see the icon list");
    assert!(suggest_icons("zzzzqqq").is_empty());
}
