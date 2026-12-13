// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fixes on diagnostics: a span of the source and its replacement, offered only where the
//! repair is certain, and usable as a find-and-replace edit.

use views_catalog::{check, validate_artifact};
use views_ir::{Artifact, Diagnostic, Limits, apply_fixes};

fn fixes(src: &str) -> Vec<(String, String)> {
    (check(src).diagnostics.iter())
        .flat_map(|d| d.fixes.iter())
        .map(|f| (src[f.span.start..f.span.end].to_string(), f.replace.clone()))
        .collect()
}

fn all_fixed(src: &str) -> String {
    let all: Vec<_> = (check(src).diagnostics.into_iter())
        .flat_map(|d: Diagnostic| d.fixes)
        .collect();
    apply_fixes(src, &all)
}

#[test]
fn a_misspelt_prop_carries_its_fix() {
    let src = r#"<View version="0.1"><Button varient="primary">Go</Button></View>"#;
    assert_eq!(fixes(src), vec![("varient".into(), "variant".into())]);
    let r = check(src);
    let j = serde_json::to_value(&r.diagnostics[0]).unwrap_or_default();
    assert_eq!(j["fixes"][0]["replace"], "variant");
    assert_eq!(j["fixes"][0]["span"]["start"], 28);
}

#[test]
fn a_misspelt_tag_is_renamed_at_both_ends() {
    let src = r#"<View version="0.1"><Txt>Hi</Txt><Badg tone="info" /></View>"#;
    assert_eq!(
        fixes(src),
        vec![
            ("Txt".into(), "Text".into()),
            ("Txt".into(), "Text".into()),
            ("Badg".into(), "Badge".into()),
        ]
    );
}

#[test]
fn applying_every_fix_gives_a_clean_view() {
    let src = r#"<View version="0.1" local={{ a: [1] }}><Txt>Hi</Txt><Button varient="primary" icon="serch">Go</Button><Badge tone="dangr">x</Badge><Text>{lenth(local.a)}</Text><Button onClick={notfy("x")}>Tell</Button><Row>loose words</Row></View>"#;
    let n = check(src)
        .diagnostics
        .iter()
        .filter(|d| !d.fixes.is_empty())
        .count();
    assert_eq!(n, 7, "{:?}", check(src).diagnostics);
    let out = all_fixed(src);
    assert!(
        check(&out).diagnostics.is_empty(),
        "{out}: {:?}",
        check(&out).diagnostics
    );
    assert!(out.contains("<Text>loose words</Text>"), "{out}");
}

#[test]
fn a_fix_is_a_valid_edit() {
    let src = r#"<View version="0.1"><Badge tone="dangr">x</Badge><Badge tone="info">dangr</Badge></View>"#;
    let r = check(src);
    let fix = (r.diagnostics.iter())
        .find_map(|d| d.fixes.first())
        .cloned();
    let edit = fix.and_then(|f| f.as_edit(src));
    let Some(edit) = edit else {
        panic!("no edit from {:?}", r.diagnostics);
    };
    assert_eq!(src.matches(edit.find.as_str()).count(), 1, "{}", edit.find);
    let mut a = Artifact::create(src, Limits::default());
    assert!(a.apply_edits(&[edit]).is_ok());
    assert!(check(a.source()).diagnostics.is_empty(), "{}", a.source());
}

#[test]
fn nothing_is_offered_where_the_repair_is_not_certain() {
    // No near name, a required prop with no known value, and a prop written twice.
    for src in [
        r#"<View version="0.1"><Zzzzqq /></View>"#,
        r#"<View version="0.1"><Tab /></View>"#,
        r#"<View version="0.1"><Button varient="a" varient="b">x</Button></View>"#,
        r#"<View version="0.1"><Badge tone="purple-ish">x</Badge></View>"#,
    ] {
        assert!(fixes(src).is_empty(), "{src}: {:?}", fixes(src));
    }
}

#[test]
fn fixes_of_one_report_never_overlap() {
    let src = r#"<View version="0.1"><Txt>Hi <Strng>there</Strng></Txt><Colum><Buton varient="ghost">x</Buton></Colum></View>"#;
    let mut spans: Vec<_> = (check(src).diagnostics.iter())
        .flat_map(|d| d.fixes.iter().map(|f| (f.span.start, f.span.end)))
        .collect();
    spans.sort();
    assert!(spans.len() >= 6, "{spans:?}");
    assert!(spans.windows(2).all(|w| w[0].1 <= w[1].0), "{spans:?}");
}

#[test]
fn a_streamed_artifact_gives_fixes_too() {
    let mut a = Artifact::create("", Limits::default());
    a.append(r#"<View version="0.1"><Button varient="primary">Go</Button>"#);
    a.append("</View>");
    let d = validate_artifact(&a);
    assert!(d.iter().any(|d| !d.fixes.is_empty()), "{d:?}");
}

#[test]
fn a_fix_outside_the_source_gives_no_edit() {
    let f = views_ir::Fix::new(views_ir::Span { start: 4, end: 99 }, "x");
    assert!(f.as_edit("short").is_none());
    assert_eq!(apply_fixes("short", &[f]), "short");
}
