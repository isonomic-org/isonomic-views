// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Hostile bytes: CR LF and lone CR line ends and a byte-order mark across the whole corpus,
//! NUL bytes, and a long run of `<`.

use views_markup::{AttrValue, Document, Node, parse};

fn corpus() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../corpus");
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("corpus directory")
        .filter_map(|e| {
            let p = e.ok()?.path();
            if p.extension()? != "view" {
                return None;
            }
            let name = p.file_name()?.to_string_lossy().into_owned();
            Some((name, std::fs::read_to_string(&p).ok()?))
        })
        .collect();
    out.sort();
    out
}

/// The tree without byte positions: tags, attributes, texts and the diagnostic codes, so two
/// sources that differ only in line ends and a leading mark can be compared.
fn shape(d: &Document) -> String {
    let mut out = String::new();
    let mut stack: Vec<(&Node, usize)> = d.nodes.iter().rev().map(|n| (n, 0)).collect();
    while let Some((n, depth)) = stack.pop() {
        out.push_str(&" ".repeat(depth));
        match n {
            Node::Element(e) => {
                out.push_str(&format!("<{}", e.tag));
                for a in &e.attrs {
                    let v = match &a.value {
                        AttrValue::Str(s) => format!("{s:?}"),
                        // An expression keeps its source as written; CR is whitespace to it.
                        AttrValue::Expr(s) => format!("{{{}}}", s.replace("\r\n", "\n")),
                        AttrValue::Flag => "true".into(),
                        _ => unreachable!("an attribute form this test does not know"),
                    };
                    out.push_str(&format!(" {}={v}", a.name));
                }
                out.push_str(&format!(" closed={}>\n", e.closed));
                stack.extend(e.children.iter().rev().map(|c| (c, depth + 1)));
            }
            Node::Text(t) => out.push_str(&format!("text {:?}\n", t.text)),
            Node::Expr(x) => out.push_str(&format!("expr {:?}\n", x.src.replace("\r\n", "\n"))),
            _ => unreachable!("a node kind this test does not know"),
        }
    }
    for x in &d.diagnostics {
        out.push_str(&format!("! {}\n", x.code));
    }
    out
}

/// Given every corpus view rewritten with CR LF line ends and a leading byte-order
/// mark, when parsed, then the tree (tags, attributes, texts, diagnostic codes) is the one of
/// the view as written, with LF and no mark.
#[test]
fn every_corpus_view_reads_the_same_with_cr_lf_and_a_byte_order_mark() {
    let mut differ = Vec::new();
    for (name, src) in corpus() {
        let lf = src.replace("\r\n", "\n");
        let windows = format!("\u{feff}{}", lf.replace('\n', "\r\n"));
        if shape(&parse(&windows)) != shape(&parse(&lf)) {
            differ.push(name);
        }
    }
    assert!(
        differ.is_empty(),
        "these views read differently: {differ:?}"
    );
}

/// Given a `Code` body and a `Markdown` body with a lone CR as line end, when
/// parsed, then each reads with LF, as the standard HTML input rule turns a lone CR into LF.
#[test]
fn a_lone_cr_in_a_preserved_body_reads_as_lf() {
    let d = parse("<View><Code>a\rb</Code><Markdown>c\rd</Markdown></View>");
    let Node::Element(v) = &d.nodes[0] else {
        panic!("{:?}", d.nodes)
    };
    let texts: Vec<String> = v
        .children
        .iter()
        .filter_map(|c| match c {
            Node::Element(e) => match e.children.first() {
                Some(Node::Text(t)) => Some(t.text.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec!["a\nb".to_string(), "c\nd".to_string()]);
}

/// Given a byte-order mark in the middle of a text, when parsed, then it is kept
/// as an ordinary character: only a mark at byte 0 is skipped.
#[test]
fn a_byte_order_mark_inside_text_is_kept() {
    let d = parse("<View><Text>a\u{feff}b</Text></View>");
    let Node::Element(v) = &d.nodes[0] else {
        panic!("{:?}", d.nodes)
    };
    let Node::Element(t) = &v.children[0] else {
        panic!("{:?}", v.children)
    };
    assert!(matches!(&t.children[0], Node::Text(x) if x.text == "a\u{feff}b"));
}

/// Given NUL bytes in a text, in an attribute value and inside a tag, when parsed, then the
/// parser does not fail: the text and the value keep the NUL as an ordinary character, and
/// the broken tag gets a diagnostic.
#[test]
fn nul_bytes_are_ordinary_characters() {
    let src = "<View version=\"0.1\"><Text title=\"a\0b\">x\0y</Text><Te\0xt/></View>";
    let d = parse(src);
    let Some(Node::Element(view)) = d.nodes.first() else {
        panic!("no root: {d:?}");
    };
    let Some(Node::Element(text)) = view.children.first() else {
        panic!("no text: {view:?}");
    };
    assert_eq!(text.attrs[0].value, AttrValue::Str("a\0b".into()));
    let Some(Node::Text(t)) = text.children.first() else {
        panic!("no text child: {text:?}");
    };
    assert_eq!(t.text, "x\0y");
    assert!(!d.diagnostics.is_empty());
    for cut in 0..=src.len() {
        let _ = parse(&src[..cut]);
    }
}

/// Given 256 KB of `<`, alone and inside a view, when parsed, then the parser returns a tree
/// without failing.
#[test]
fn a_long_run_of_open_angles_parses() {
    let run = "<".repeat(256 * 1024);
    let _ = parse(&run);
    let d = parse(&format!("<View version=\"0.1\">{run}</View>"));
    assert!(matches!(d.nodes.first(), Some(Node::Element(e)) if e.tag == "View"));
}

/// Given a view with a byte-order mark and CR LF line ends, when it streams in a few bytes at a
/// time, then every step reads as a parse of the text so far, and the end as the whole.
#[test]
fn a_streamed_view_with_a_mark_and_cr_lf_reads_as_a_parse() {
    let (_, src) = corpus().into_iter().next().expect("a corpus view");
    let windows = format!("\u{feff}{}", src.replace('\n', "\r\n"));
    let mut s = views_markup::Stream::new();
    let mut end = 0;
    while end < windows.len() {
        end = (end + 5).min(windows.len());
        while !windows.is_char_boundary(end) {
            end += 1;
        }
        s.advance(&windows[..end]);
        assert_eq!(
            shape(&s.document()),
            shape(&parse(&windows[..end])),
            "at {end}"
        );
    }
    assert_eq!(shape(&s.document()), shape(&parse(&src)));
}
