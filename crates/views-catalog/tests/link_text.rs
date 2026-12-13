// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A link whose text names one place and whose target is another is a warning.

use views_catalog::check;
use views_ir::Severity;

fn found(link: &str) -> Vec<(String, Severity)> {
    check(&format!(
        r#"<View version="0.1"><Text>See {link}.</Text></View>"#
    ))
    .diagnostics
    .into_iter()
    .map(|d| (d.code, d.severity))
    .collect()
}

#[test]
fn a_link_whose_text_names_another_place_is_flagged() {
    for link in [
        r#"<Link to="https://elsewhere.test/login">docs.example.test</Link>"#,
        r#"<Link to="https://elsewhere.test">https://docs.example.test/a</Link>"#,
        r#"<Link to="doc:terms">www.example.test</Link>"#,
        r#"<Link to="https://example.test.elsewhere.test">example.test</Link>"#,
    ] {
        assert_eq!(
            found(link),
            [("bad-value".to_string(), Severity::Warning)],
            "{link}"
        );
    }
}

#[test]
fn plain_words_or_the_same_site_are_left_alone() {
    for link in [
        r#"<Link to="https://elsewhere.test">the terms</Link>"#,
        r#"<Link to="https://docs.example.test/a/b">docs.example.test</Link>"#,
        r#"<Link to="https://www.example.test">Example.test</Link>"#,
        r#"<Link to="doc:terms">Terms, version 1.2</Link>"#,
        r#"<Link to="doc:terms"><Strong>Terms</Strong> of use</Link>"#,
    ] {
        assert_eq!(found(link), [], "{link}");
    }
}
