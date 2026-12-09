// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every diagnostic has one shape and a well-formed span: at the end of a partial stream,
//! inside multi-byte text, past the source limit, and after an edit removed its node.

use std::rc::Rc;

use views_catalog::{check, validate};
use views_ir::{Artifact, Diagnostic, Doc, Edit, Limits, Severity, position};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime};

/// One view that trips the parser, the validator and the expression checks at once.
const BROKEN: &str = r#"<View version="0.1">
  <Col>
    <Slider maxx={1000} min=1 />
    <Frobnicate />
    <Text>{nosuch(1)} é {local.</Text>
    <Button onClick={explode()}>Go</Button>
    <Image src="https://example.invalid/x.png" />
  </Col>
"#;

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

/// A corpus view with mistakes in multi-byte text: unknown tags around text with accents,
/// emoji and CJK, bad classes, no version, and CR LF line ends.
fn broken(src: &str) -> String {
    src.replacen(r#" version="0.1""#, "", 1)
        .replace("<Text>", "<Txt>é😀中 ")
        .replace("</Text>", " 文😀</Txt>")
        .replace("class=\"", "class=\"p-[1px] ")
        .replace('\n', "\r\n")
}

/// The span is ordered, inside `src` and on character boundaries; only `limit-source` may
/// run past the kept source, to the end of the stream. The node, if any, is in the map, and
/// the span's position does not panic.
fn well_formed(src: &str, doc: &Doc, d: &Diagnostic, at: &str) {
    if let Some(s) = d.span {
        assert!(s.start <= s.end, "{at}: {d:?}");
        assert!(
            s.start <= src.len() && src.is_char_boundary(s.start),
            "{at}: {d:?}"
        );
        if d.code == "limit-source" {
            assert_eq!(s.start, src.len(), "{at}: {d:?}");
        } else {
            assert!(
                s.end <= src.len() && src.is_char_boundary(s.end),
                "{at}: {d:?}"
            );
        }
        let lines = src.split('\n').count();
        assert!(position(src, s.start).line <= lines, "{at}: {d:?}");
    }
    if let Some(id) = d.node {
        assert!(
            doc.nodes.contains_key(&id),
            "{at}: {d:?} names a node not in the map"
        );
    }
}

fn evaluated(doc: &Doc) -> Runtime {
    let rt = Runtime::new(
        doc.clone(),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    );
    for id in doc.preorder() {
        for prop in doc.nodes[&id]
            .bindings
            .keys()
            .filter(|p| !p.starts_with("on"))
        {
            rt.eval(id, prop, &Frame::root());
        }
    }
    rt
}

#[test]
fn spans_are_well_formed_on_every_streamed_prefix_of_the_corpus() {
    let mut checked = 0usize;
    for (name, view) in corpus() {
        for src in [view.clone(), broken(&view)] {
            let mut a = Artifact::create("", Limits::default());
            let (mut at, mut size) = (0, 1);
            while at < src.len() {
                let mut end = (at + size).min(src.len());
                while !src.is_char_boundary(end) {
                    end += 1;
                }
                a.append(&src[at..end]);
                at = end;
                size = size % 7 + 1;
                let here = format!("{name}@{at}");
                for d in validate(a.doc()) {
                    well_formed(a.source(), a.doc(), &d, &here);
                    checked += 1;
                }
            }
            for d in evaluated(a.doc()).diagnostics() {
                well_formed(a.source(), a.doc(), &d, &name);
            }
        }
    }
    assert!(checked > 10_000, "{checked}");
}

#[test]
fn spans_are_well_formed_in_multi_byte_text() {
    let src = "<View version=\"0.1\">\r\n<Text>é😀</Text>\r\n<Frobnicate />\r\n<Text>中文 {nosuch(1)}</Text>\r\n</View>";
    let r = check(src);
    let doc = Doc::parse(src, &Limits::default());
    for d in &r.diagnostics {
        well_formed(src, &doc, d, "multi-byte");
    }
    let d = r
        .diagnostics
        .iter()
        .find(|d| d.code == "unknown-component")
        .unwrap();
    let p = d.position(src).unwrap();
    assert_eq!((p.line, p.column), (3, 1));
    let d = r
        .diagnostics
        .iter()
        .find(|d| d.code == "unknown-function")
        .unwrap();
    assert_eq!(d.position(src).unwrap().line, 4);
}

#[test]
fn a_stream_cut_at_the_source_limit_ends_its_span_at_the_stream_end() {
    let limits = Limits {
        max_source: 64,
        ..Limits::default()
    };
    let src = format!(
        "<View version=\"0.1\"><Txt>{}</Txt></View>",
        "é😀".repeat(40)
    );
    let mut a = Artifact::create("", limits);
    for (i, c) in src.char_indices() {
        a.append(&src[i..i + c.len_utf8()]);
        for d in validate(a.doc()) {
            well_formed(a.source(), a.doc(), &d, &format!("cut@{i}"));
        }
    }
    let d = a
        .doc()
        .diagnostics
        .iter()
        .find(|d| d.code == "limit-source")
        .expect("cut");
    assert_eq!(d.span.unwrap().end, src.len());
}

#[test]
fn diagnostics_of_a_removed_node_are_dropped() {
    let src = r#"<View version="0.1"><Col><Text>{1 + {a: 1}}</Text><Txt>é</Txt><Text>ok</Text></Col></View>"#;
    let mut a = Artifact::create(src, Limits::default());
    let mut rt = evaluated(a.doc());
    assert!(!rt.diagnostics().is_empty());
    assert!(
        validate(a.doc())
            .iter()
            .any(|d| d.code == "unknown-component")
    );
    a.apply_edits(&[
        Edit::new("<Text>{1 + {a: 1}}</Text>", ""),
        Edit::new("<Txt>é</Txt>", ""),
    ])
    .unwrap();
    rt.set_doc(a.doc().clone());
    let mut all = validate(a.doc());
    all.extend(rt.diagnostics());
    for d in &all {
        well_formed(a.source(), a.doc(), d, "after the edit");
    }
    assert!(all.is_empty(), "{all:?}");
}

#[test]
fn every_diagnostic_has_the_one_shape() {
    let r = check(BROKEN);
    assert!(r.diagnostics.len() >= 5, "{:?}", r.diagnostics);
    for d in &r.diagnostics {
        assert!(matches!(d.severity, Severity::Error | Severity::Warning));
        assert!(!d.message.is_empty(), "{d:?}");
        assert!(d.span.is_some(), "{d:?}");
        let json = serde_json::to_value(d).unwrap();
        assert_eq!(json.get("node").is_some(), d.node.is_some());
        assert_eq!(json.get("hint").is_some(), d.hint.is_some());
        let back: Diagnostic = serde_json::from_value(json).unwrap();
        assert_eq!(&back, d);
    }
}

#[test]
fn ok_is_exactly_no_error_on_cuts_of_the_corpus() {
    for (_, src) in corpus() {
        for k in 1..8 {
            let mut cut = src.len() * k / 8;
            while !src.is_char_boundary(cut) {
                cut -= 1;
            }
            let r = check(&src[..cut]);
            assert_eq!(
                r.ok,
                !r.diagnostics.iter().any(|d| d.severity == Severity::Error)
            );
            let json = serde_json::to_value(&r).unwrap();
            let mut keys: Vec<&str> = json
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            keys.sort();
            assert_eq!(keys, ["catalog", "diagnostics", "ok"]);
        }
    }
}

#[test]
fn a_runtime_diagnostic_has_the_same_shape() {
    let src = r#"<View version="0.1"><Text>{1 + {a: 1}}</Text></View>"#;
    let doc = Doc::parse(src, &Limits::default());
    let d = evaluated(&doc).diagnostics();
    assert!(!d.is_empty(), "nothing failed");
    for x in &d {
        let node = x.node.expect("node");
        assert_eq!(x.span, Some(doc.nodes[&node].span));
        assert_eq!(x.code, "expr-eval");
        assert_eq!(x.severity, Severity::Error);
    }
}
