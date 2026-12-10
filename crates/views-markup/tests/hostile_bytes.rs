// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The depth limit, hostile bytes (a byte-order mark, CR LF, NUL, characters cut by a chunk,
//! a quarter megabyte of `<`) and line ends across the whole corpus.

use views_markup::{AttrValue, Document, MAX_DEPTH, Node, Stream, line_col, parse};

fn el(n: &Node) -> &views_markup::Element {
    match n {
        Node::Element(e) => e,
        other => panic!("expected an element, got {other:?}"),
    }
}

/// Depth of the deepest element in the tree, counting top-level elements as 1.
fn tree_depth(nodes: &[Node]) -> usize {
    let mut best = 0;
    let mut stack: Vec<(&Node, usize)> = nodes.iter().map(|n| (n, 1)).collect();
    while let Some((n, d)) = stack.pop() {
        if let Node::Element(e) = n {
            best = best.max(d);
            stack.extend(e.children.iter().map(|c| (c, d + 1)));
        }
    }
    best
}

fn count(d: &Document, code: &str) -> usize {
    d.diagnostics.iter().filter(|x| x.code == code).count()
}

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
                        // An expression reads CR as whitespace, so its CR is left out here.
                        AttrValue::Expr(s) => format!("{{{}}}", s.replace('\r', "")),
                        AttrValue::Flag => "true".into(),
                        _ => unreachable!("an attribute form this test does not know"),
                    };
                    out.push_str(&format!(" {}={v}", a.name));
                }
                out.push_str(&format!(" closed={}>\n", e.closed));
                stack.extend(e.children.iter().rev().map(|c| (c, depth + 1)));
            }
            Node::Text(t) => out.push_str(&format!("text {:?}\n", t.text)),
            Node::Expr(x) => out.push_str(&format!("expr {:?}\n", x.src.replace('\r', ""))),
            _ => unreachable!("a node kind this test does not know"),
        }
    }
    for x in &d.diagnostics {
        out.push_str(&format!("! {}\n", x.code));
    }
    out
}

/// Given exactly 128 nested `<Col>` tags, when parsed, then the tree is 128 deep
/// and there is no `too-deep` diagnostic; given 129, then the 129th is dropped with exactly
/// one `too-deep` whose span is the 129th tag name.
#[test]
fn nesting_of_exactly_128_is_kept_and_the_129th_is_reported_once() {
    let src = "<Col>".repeat(MAX_DEPTH) + "x" + &"</Col>".repeat(MAX_DEPTH);
    let d = parse(&src);
    assert_eq!(tree_depth(&d.nodes), MAX_DEPTH);
    assert_eq!(count(&d, "too-deep"), 0);
    let src = "<Col>".repeat(MAX_DEPTH + 1) + "x" + &"</Col>".repeat(MAX_DEPTH + 1);
    let d = parse(&src);
    assert_eq!(tree_depth(&d.nodes), MAX_DEPTH);
    let deep: Vec<_> = d
        .diagnostics
        .iter()
        .filter(|x| x.code == "too-deep")
        .collect();
    assert_eq!(deep.len(), 1, "{:?}", d.diagnostics);
    let at = 5 * MAX_DEPTH + 1;
    assert_eq!((deep[0].span.start, deep[0].span.end), (at, at + 3));
    assert!(d.diagnostics.iter().all(|x| x.code != "unclosed-tag"));
}

/// Given text inside tags nested past the limit, when parsed, then the tags are
/// dropped but their text is kept, in order, as children of the deepest element that was
/// built, and the closing tags of the dropped elements close nothing that was built.
#[test]
fn content_of_a_dropped_tag_moves_up_to_the_deepest_kept_element() {
    let src = "<Col>".repeat(MAX_DEPTH)
        + "<Deep>inner</Deep><Text>after</Text>"
        + &"</Col>".repeat(MAX_DEPTH);
    let d = parse(&src);
    let mut e = el(&d.nodes[0]);
    for _ in 1..MAX_DEPTH {
        e = el(&e.children[0]);
    }
    assert_eq!(e.children.len(), 2, "{:?}", e.children);
    assert!(matches!(&e.children[0], Node::Text(t) if t.text == "inner"));
    assert!(matches!(&e.children[1], Node::Text(t) if t.text == "after"));
    assert!(
        e.closed,
        "the deepest kept Col is still closed by its own tag"
    );
}

/// Given 128 open elements and a self-closing `<Leaf/>`, when parsed, then the
/// leaf is past the limit too and is dropped with `too-deep`, as an open tag there would be.
#[test]
fn a_self_closing_tag_past_the_limit_is_dropped_too() {
    let src = "<Col>".repeat(MAX_DEPTH) + "<Leaf/>";
    let d = parse(&src);
    assert_eq!(tree_depth(&d.nodes), MAX_DEPTH, "a 129th level was built");
    assert_eq!(count(&d, "too-deep"), 1, "{:?}", d.diagnostics);
}

/// Given every prefix of 140 nested tags with text, when parsed, then the depth
/// never exceeds 128 and the count of `too-deep` equals the number of opened tags past 128.
#[test]
fn every_prefix_of_deep_nesting_stays_within_the_bound() {
    let src = "<Col>".repeat(140) + "deep" + &"</Col>".repeat(140);
    for end in 0..=src.len() {
        let d = parse(&src[..end]);
        assert!(tree_depth(&d.nodes) <= MAX_DEPTH, "prefix {end}");
        let opened = src[..end].matches("<Col>").count();
        let expected = opened.saturating_sub(MAX_DEPTH);
        assert_eq!(count(&d, "too-deep"), expected, "prefix {end}");
    }
}

/// Given a source that starts with a byte-order mark, when parsed, then the mark
/// is not text: the only top-level node is the `View` element.
#[test]
fn a_leading_byte_order_mark_is_not_text() {
    let d = parse("\u{feff}<View><Text>a</Text></View>");
    assert_eq!(d.nodes.len(), 1, "{:?}", d.nodes);
    assert!(d.diagnostics.is_empty(), "{:?}", d.diagnostics);
}

/// Given a `Code` body written with CR LF line ends, when parsed, then the body
/// text has LF line ends only, as it would on a source written with LF.
#[test]
fn cr_lf_in_a_literal_body_reads_as_lf() {
    let crlf = parse("<View><Code>a\r\n  b\r\n</Code></View>");
    let lf = parse("<View><Code>a\n  b\n</Code></View>");
    let body = |d: &Document| match &el(&el(&d.nodes[0]).children[0]).children[0] {
        Node::Text(t) => t.text.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(body(&crlf), body(&lf));
}

/// Given CR LF line ends in ordinary text and between tags, when parsed, then the
/// text collapses exactly as with LF, and `line_col` counts the line after a CR LF as a new line
/// starting at column 1.
#[test]
fn cr_lf_in_ordinary_text_collapses_like_lf() {
    let crlf = parse("<View>\r\n  <Text>a\r\n  b</Text>\r\n</View>");
    let lf = parse("<View>\n  <Text>a\n  b</Text>\n</View>");
    let text = |d: &Document| el(&el(&d.nodes[0]).children[0]).children.clone();
    let (a, b) = (text(&crlf), text(&lf));
    assert!(
        matches!((&a[0], &b[0]), (Node::Text(x), Node::Text(y)) if x.text == y.text && x.text == "a b")
    );
    assert_eq!(line_col("a\r\nb", 3), (2, 1));
}

/// Given NUL bytes in text and inside a tag name, when parsed, then parsing goes
/// on past each NUL: the text keeps it, the tag after it is built, and the NUL in a tag name is
/// a `bad-attribute` one byte long.
#[test]
fn nul_bytes_do_not_end_parsing() {
    let d = parse("<View><Text>a\0b</Text><Te\0xt>c</Te><Text>d</Text></View>");
    let v = el(&d.nodes[0]);
    assert!(matches!(&el(&v.children[0]).children[0], Node::Text(t) if t.text == "a\0b"));
    assert_eq!(v.children.len(), 3, "{:?}", v.children);
    let bad: Vec<_> = d
        .diagnostics
        .iter()
        .filter(|x| x.code == "bad-attribute")
        .collect();
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0].span.end - bad[0].span.start, 1);
    assert!(v.closed);
}

/// Given a two-byte, a three-byte and a four-byte character where a tag name or
/// an attribute name is expected, when parsed, then each `bad-attribute` span covers the whole
/// character, never half of it.
#[test]
fn a_bad_character_in_a_tag_is_reported_whole() {
    let src = "<View \u{e9} \u{20ac} \u{1F600}></View>";
    let d = parse(src);
    let spans: Vec<_> = d
        .diagnostics
        .iter()
        .filter(|x| x.code == "bad-attribute")
        .map(|x| x.span.end - x.span.start)
        .collect();
    assert_eq!(spans, vec![2, 3, 4]);
    for x in &d.diagnostics {
        assert!(src.is_char_boundary(x.span.start) && src.is_char_boundary(x.span.end));
    }
}

/// Given a source with multi-byte characters cut at every byte and decoded lossily
/// (as a host that decodes each chunk on its own would), when parsed, then each gives a tree,
/// nothing panics, and every span lies on character boundaries inside the decoded text.
#[test]
fn every_lossy_cut_through_a_multi_byte_character_gives_a_tree() {
    let src = "<View><Text t=\"\u{e9}\u{20ac}\">\u{1F600} caf\u{e9} &amp; \u{4e2d}</Text><B\u{e9}/></View>";
    let bytes = src.as_bytes();
    for n in 0..=bytes.len() {
        let text = String::from_utf8_lossy(&bytes[..n]).into_owned();
        let d = parse(&text);
        assert!(d.consumed <= text.len());
        for x in &d.diagnostics {
            assert!(
                x.span.start <= x.span.end && x.span.end <= text.len(),
                "cut {n}"
            );
            assert!(text.is_char_boundary(x.span.start) && text.is_char_boundary(x.span.end));
        }
    }
}

/// Given 256 KB of `<`, when parsed and when streamed in 64-byte chunks, then both
/// return the same tree, every `<` but the last is a `stray-lt`, and the last is held back.
#[test]
fn a_quarter_megabyte_of_lt_signs_is_stray_text() {
    let src = "<".repeat(256 * 1024);
    let d = parse(&src);
    assert_eq!(count(&d, "stray-lt"), src.len() - 1);
    assert_eq!(d.consumed, src.len() - 1);
    let mut s = Stream::new();
    for end in (64..=src.len()).step_by(64) {
        s.advance(&src[..end]);
    }
    assert_eq!(s.document(), d);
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
/// parsed, then each reads with LF.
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
