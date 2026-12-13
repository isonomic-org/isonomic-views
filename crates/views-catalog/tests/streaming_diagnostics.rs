// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A catalog diagnostic on a node still streaming waits until the node is complete, so a
//! half-written attribute, text or child does not flash an error.

use views_catalog::{check, validate, validate_artifact, validate_complete};
use views_ir::Edit;
use views_ir::{Artifact, Diagnostic, Doc, Limits, Span};

fn corpus() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus");
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("corpus directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "view"))
        .map(|p| {
            (
                p.file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                std::fs::read_to_string(&p).unwrap_or_default(),
            )
        })
        .collect();
    out.sort();
    out
}

/// Codes the parser and the limits report on a prefix; everything else is the catalog's.
fn from_parser(d: &Diagnostic) -> bool {
    d.code.starts_with("unclosed") || d.code.starts_with("limit-") || d.code == "empty"
}

fn catalog_codes(src: &str) -> Vec<String> {
    validate(&Doc::parse(src, &Limits::default()))
        .into_iter()
        .filter(|d| !from_parser(d))
        .map(|d| d.code)
        .collect()
}

fn shape(d: &[Diagnostic]) -> Vec<(String, String, Option<Span>)> {
    d.iter()
        .map(|d| (d.code.clone(), d.message.clone(), d.span))
        .collect()
}

/// An Image whose opening tag is still arriving has no `missing-prop` for `alt` yet; once the
/// tag is complete without alt, it has.
#[test]
fn a_prop_is_not_missing_while_the_tag_is_still_written() {
    let early = catalog_codes(r#"<View version="0.1"><Image asset="cover" "#);
    assert!(early.is_empty(), "reported while streaming: {early:?}");
    let tag_done = catalog_codes(r#"<View version="0.1"><Image asset="cover" />"#);
    assert_eq!(tag_done, ["missing-prop"]);
}

/// While the root's opening tag is still arriving, `missing-version` is not reported.
#[test]
fn the_version_is_not_missing_while_the_root_tag_is_written() {
    for partial in [
        "<View",
        "<View v",
        r#"<View version=""#,
        r#"<View version="0."#,
    ] {
        let got = catalog_codes(partial);
        assert!(got.is_empty(), "{partial:?}: {got:?}");
    }
}

/// A half-written prop value, text and expression wait; a sibling that is complete is
/// reported at once.
#[test]
fn a_complete_sibling_is_reported_while_the_next_one_streams() {
    let src = r#"<View version="0.1"><Col><Txt>a</Txt><Badge tone="dan"#;
    let doc = Doc::parse(src, &Limits::default());
    let got: Vec<String> = validate(&doc)
        .into_iter()
        .filter(|d| !from_parser(d))
        .map(|d| d.code)
        .collect();
    assert_eq!(got, ["unknown-component"]);
    for partial in [
        r#"<View version="0.1"><Col><Text>{nosuch(1) + "#,
        r#"<View version="0.1"><Col><Text>{local."#,
        r#"<View version="0.1"><Col>loose text"#,
        r#"<View version="0.1"><Col><Button onClick={set(data.n, "#,
    ] {
        let got = catalog_codes(partial);
        assert!(got.is_empty(), "{partial:?}: {got:?}");
    }
}

/// When the stream ends with elements still open, `validate_complete` and `check` report what
/// `validate` held back.
#[test]
fn a_finished_source_reports_what_waited() {
    let src = r#"<View><Col><Txt>a</Txt>loose"#;
    let doc = Doc::parse(src, &Limits::default());
    let codes = |d: Vec<Diagnostic>| -> Vec<String> {
        d.into_iter()
            .filter(|d| !from_parser(d))
            .map(|d| d.code)
            .collect()
    };
    assert_eq!(codes(validate(&doc)), ["unknown-component"]);
    assert_eq!(
        codes(validate_complete(&doc)),
        ["missing-version", "unknown-component", "bare-text"]
    );
    assert_eq!(
        shape(&check(src).diagnostics),
        shape(&validate_complete(&doc))
    );
}

/// No prefix of a corpus view (each valid when complete) raises a catalog diagnostic: anything
/// the validator said mid-stream about a view that ends clean would be a false alarm. Every
/// prefix of every view is streamed in through the artifact.
#[test]
fn no_prefix_of_a_valid_view_raises_a_catalog_diagnostic() {
    let mut first: std::collections::BTreeMap<String, String> = Default::default();
    let mut count = 0usize;
    for (name, src) in corpus() {
        let mut a = Artifact::create("", Limits::default());
        for (i, c) in src.char_indices() {
            a.append(&src[i..i + c.len_utf8()]);
            for d in validate(a.doc()).into_iter().filter(|d| !from_parser(d)) {
                count += 1;
                first
                    .entry(d.code.clone())
                    .or_insert_with(|| format!("{name}@{}: {}", a.source().len(), d.message));
            }
        }
    }
    assert!(
        count == 0,
        "{count} false alarms; first of each code: {first:#?}"
    );
}

/// A source with mistakes streamed in chunks of seven bytes validates alike through the
/// artifact and through a fresh parse of each prefix, and the last equals the complete check.
#[test]
fn streamed_and_parsed_prefixes_validate_alike() {
    let src = r#"<View version="0.1" local={{ n: 0 }}><Txt>a</Txt><Button varient="x" onClick={set(data.n, 1)}>Go</Button><Card>loose</Card></View>"#;
    let mut a = Artifact::create("", Limits::default());
    for chunk in src.as_bytes().chunks(7) {
        a.append(std::str::from_utf8(chunk).expect("ascii"));
        let fresh = Doc::parse(a.source(), &Limits::default());
        assert_eq!(
            shape(&validate(a.doc())),
            shape(&validate(&fresh)),
            "at {}",
            a.source().len()
        );
    }
    assert_eq!(shape(&validate(a.doc())), shape(&check(src).diagnostics));
}

/// An element its ancestor's closing tag closed is not complete, but the source has moved
/// past it: its mistakes are reported, by `validate` as by `check`.
#[test]
fn an_element_closed_by_its_ancestor_is_reported() {
    for src in [
        r#"<View version="0.1"><Col><Frob>x</Col></View>"#,
        r#"<View version="0.1"><Col><Frob>x</Col>"#,
        r#"<View version="0.1"><Col><Badge tone="loud"></Col><Text>a</Text>"#,
    ] {
        let doc = Doc::parse(src, &Limits::default());
        let streamed: Vec<String> = validate(&doc)
            .into_iter()
            .filter(|d| !from_parser(d))
            .map(|d| d.code)
            .collect();
        assert_eq!(streamed.len(), 1, "{src}: {streamed:?}");
        assert!(
            ["unknown-component", "bad-value"].contains(&streamed[0].as_str()),
            "{src}: {streamed:?}"
        );
        assert!(!check(src).ok, "{src}");
    }
}

/// The root's diagnostics wait while the end of the source is inside the root, and are given
/// once the source is finished.
#[test]
fn the_root_waits_while_it_is_open() {
    let src = r#"<View><Col><Text>a</Text></Col>"#;
    let doc = Doc::parse(src, &Limits::default());
    assert!(validate(&doc).iter().all(from_parser));
    assert!(
        validate_complete(&doc)
            .iter()
            .any(|d| d.code == "missing-version")
    );
    assert!(
        check(src)
            .diagnostics
            .iter()
            .any(|d| d.code == "missing-version")
    );
}

/// An artifact holds back only while it streams: a source given whole, replaced or edited is
/// finished.
#[test]
fn an_artifact_holds_back_only_while_it_streams() {
    let src = r#"<View><Col><Text>a</Text></Col>"#;
    let has_version = |a: &Artifact| {
        validate_artifact(a)
            .iter()
            .any(|d| d.code == "missing-version")
    };
    let mut a = Artifact::create(src, Limits::default());
    assert!(!a.is_streaming());
    assert!(has_version(&a), "a source given whole is finished");
    a.append("<Text>b</Text>");
    assert!(a.is_streaming());
    assert!(!has_version(&a), "the root is still arriving");
    a.apply_edits(&[Edit::new("<Text>b</Text>", "<Text>c</Text>")])
        .unwrap();
    assert!(!a.is_streaming());
    assert!(has_version(&a), "an edited source is finished");
    a.append(" ");
    a.replace_source(src.to_string());
    assert!(!a.is_streaming());
    assert!(has_version(&a), "a replaced source is finished");
    let mut s = Artifact::create("", Limits::default());
    for c in src.chars() {
        s.append(&c.to_string());
    }
    assert!(!has_version(&s));
    assert_eq!(shape(&validate_artifact(&s)), shape(&validate(s.doc())));
    s.finish();
    assert!(has_version(&s), "a finished stream is whole");
}
