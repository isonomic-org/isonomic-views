// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Edge cases: no-break spaces, the nesting limit for self-closing tags, expressions closed
//! by the wrong bracket and the span of an opening tag cut by the end of the input.

use views_markup::{Document, Element, MAX_DEPTH, Node, Stream, parse};

fn root(d: &Document) -> &Element {
    match &d.nodes[0] {
        Node::Element(e) => e,
        n => panic!("not an element: {n:?}"),
    }
}

fn texts(e: &Element) -> Vec<&str> {
    e.children
        .iter()
        .filter_map(|c| match c {
            Node::Text(t) => Some(t.text.as_str()),
            _ => None,
        })
        .collect()
}

/// Every prefix parses, and a stream fed byte by byte shows the same tree.
fn every_prefix(src: &str) {
    let mut s = Stream::new();
    for end in (1..=src.len()).filter(|&i| src.is_char_boundary(i)) {
        s.advance(&src[..end]);
        assert_eq!(s.document(), parse(&src[..end]), "at byte {end} of {src}");
    }
}

#[test]
fn a_no_break_space_is_kept_and_not_collapsed() {
    let cases = [
        ("<Text>10&nbsp;km</Text>", vec!["10\u{a0}km"]),
        ("<Text>{a}&nbsp;{b}</Text>", vec!["\u{a0}"]),
        (
            "<Text>a&nbsp;&nbsp;&nbsp;b</Text>",
            vec!["a\u{a0}\u{a0}\u{a0}b"],
        ),
        ("<Text>a &nbsp; b</Text>", vec!["a \u{a0} b"]),
        ("<Text>10\u{a0}km</Text>", vec!["10\u{a0}km"]),
        ("<Text>{a}\u{a0}{b}</Text>", vec!["\u{a0}"]),
        // Ordinary whitespace still collapses.
        ("<Text>a \n\t b</Text>", vec!["a b"]),
    ];
    for (src, want) in cases {
        let d = parse(src);
        assert_eq!(texts(root(&d)), want, "{src}");
        every_prefix(src);
    }
}

/// Depth of the first-child chain from the root, and the number of `too-deep` diagnostics.
fn depth_and_too_deep(tail: &str) -> (usize, usize) {
    let src = "<Col>".repeat(MAX_DEPTH) + tail;
    let d = parse(&src);
    let mut e = root(&d);
    let mut depth = 1;
    while let Some(Node::Element(c)) = e.children.first() {
        e = c;
        depth += 1;
    }
    (
        depth,
        d.diagnostics
            .iter()
            .filter(|x| x.code == "too-deep")
            .count(),
    )
}

#[test]
fn a_self_closing_tag_past_the_limit_is_ignored_with_a_diagnostic() {
    assert_eq!(depth_and_too_deep("<Badge></Badge>"), (MAX_DEPTH, 1));
    assert_eq!(depth_and_too_deep("<Badge/>"), (MAX_DEPTH, 1));
    // While the tag is written and once it is complete, it stays ignored and reported.
    assert_eq!(depth_and_too_deep("<Badge "), (MAX_DEPTH, 1));
    assert_eq!(depth_and_too_deep("<Badge /"), (MAX_DEPTH, 1));
}

#[test]
fn a_self_closing_tag_inside_an_ignored_one_gets_a_diagnostic() {
    assert_eq!(
        depth_and_too_deep("<Row><Badge></Badge></Row>"),
        (MAX_DEPTH, 2)
    );
    assert_eq!(depth_and_too_deep("<Row><Badge/></Row>"), (MAX_DEPTH, 2));
}

#[test]
fn a_self_closing_tag_within_the_limit_is_built() {
    let d = parse(&("<Col>".repeat(MAX_DEPTH - 1) + "<Badge/>"));
    assert!(d.diagnostics.iter().all(|x| x.code != "too-deep"));
    let mut e = root(&d);
    let mut depth = 1;
    while let Some(Node::Element(c)) = e.children.first() {
        e = c;
        depth += 1;
    }
    assert_eq!((depth, e.tag.as_str()), (MAX_DEPTH, "Badge"));
}

#[test]
fn a_wrongly_closed_expression_does_not_hide_the_rest() {
    for (src, bad) in [
        ("<View><Text>{a)}</Text><Text>shown</Text></View>", "{a)}"),
        ("<View><Text>{a) }</Text><Text>shown</Text></View>", "{a) }"),
        (
            "<View><Text>{f(a]}</Text><Text>shown</Text></View>",
            "{f(a]}",
        ),
        (
            "<View><Text>{max(a, b]}</Text><Text>shown</Text></View>",
            "{max(a, b]}",
        ),
        ("<View><Text>{a]</Text><Text>shown</Text></View>", "{a]"),
    ] {
        let d = parse(src);
        let wrong: Vec<_> = d
            .diagnostics
            .iter()
            .filter(|x| x.code == "wrong-bracket")
            .collect();
        assert_eq!(wrong.len(), 1, "{src}: {:?}", d.diagnostics);
        assert_eq!(&src[wrong[0].span.start..wrong[0].span.end], bad, "{src}");
        assert!(
            d.diagnostics.iter().all(|x| x.code != "unclosed-tag"),
            "{src}: {:?}",
            d.diagnostics
        );
        assert_eq!(d.consumed, src.len(), "{src}");
        let v = root(&d);
        assert_eq!(v.children.len(), 2, "{src}: {:?}", v.children);
        let Node::Element(second) = &v.children[1] else {
            panic!("{src}: {:?}", v.children)
        };
        assert_eq!(texts(second), ["shown"], "{src}");
        let Node::Element(first) = &v.children[0] else {
            panic!("{src}: {:?}", v.children)
        };
        assert!(first.children.is_empty(), "{src}: {:?}", first.children);
        every_prefix(src);
    }
}

#[test]
fn a_wrongly_closed_attribute_expression_does_not_hide_the_rest() {
    let src = "<View><Text value={a)}>x</Text><Text>shown</Text></View>";
    let d = parse(src);
    let codes: Vec<&str> = d.diagnostics.iter().map(|x| x.code).collect();
    assert_eq!(codes, ["wrong-bracket"]);
    assert_eq!(d.consumed, src.len());
    let v = root(&d);
    assert!(v.closed);
    let Node::Element(first) = &v.children[0] else {
        panic!("{:?}", v.children)
    };
    assert!(first.attr("value").is_none());
    assert_eq!(texts(first), ["x"]);
    assert_eq!(v.children.len(), 2, "{:?}", v.children);
    every_prefix(src);
}

#[test]
fn a_bracket_after_a_wrong_one_that_cannot_close_it_stays() {
    // The `}` closing the `[` is wrong; the `]` after it is ordinary text.
    let d = parse("<Text>{[a}]}</Text>");
    let wrong: Vec<_> = d
        .diagnostics
        .iter()
        .filter(|x| x.code == "wrong-bracket")
        .collect();
    assert_eq!(wrong.len(), 1, "{:?}", d.diagnostics);
    assert_eq!(wrong[0].span, views_markup::Span::new(6, 10));
    assert_eq!(texts(root(&d)), ["]}"]);
    every_prefix("<Text>{[a}]}</Text>");
}

#[test]
fn brackets_in_the_right_order_still_close_an_expression() {
    let src = "<Text>{f(a[0], {b: 1})}</Text>";
    let d = parse(src);
    assert!(d.diagnostics.is_empty(), "{:?}", d.diagnostics);
    let t = root(&d);
    assert!(matches!(&t.children[0], Node::Expr(x) if x.src == "f(a[0], {b: 1})"));
}

#[test]
fn a_cut_opening_tag_spans_what_was_read() {
    let src = "<View><Badge tone=\"info\" pill";
    let d = parse(src);
    let v = root(&d);
    let Node::Element(b) = &v.children[0] else {
        panic!("{:?}", v.children)
    };
    assert!(
        b.span.start <= b.name_span.start && b.name_span.end <= b.span.end,
        "{:?} {:?}",
        b.span,
        b.name_span
    );
    assert_eq!(b.span.end, b.attrs[0].span.end);
    assert!(v.span.end >= b.span.end, "{:?} {:?}", v.span, b.span);
    // The cut element agrees with the tree.
    let mut s = Stream::new();
    s.advance(src);
    let views_markup::Cut::Element(c) = s.cut() else {
        panic!("no cut element")
    };
    assert_eq!(c.span, b.span);
    assert_eq!(d.consumed, 6);
}

#[test]
fn every_prefix_of_a_tag_with_attributes_contains_what_was_read() {
    let src = "<View gap=\"2\"><Badge tone=\"info\" pill value={x}/></View>";
    for end in 1..=src.len() {
        let d = parse(&src[..end]);
        let Some(Node::Element(v)) = d.nodes.first() else {
            continue;
        };
        for c in &v.children {
            let Node::Element(b) = c else { continue };
            assert!(b.name_span.end <= b.span.end, "at {end}: {b:?}");
            for a in &b.attrs {
                assert!(a.span.end <= b.span.end, "at {end}: {b:?}");
            }
            assert!(b.span.end <= v.span.end, "at {end}: {v:?}");
        }
        for a in &v.attrs {
            assert!(a.span.end <= v.span.end, "at {end}: {v:?}");
        }
    }
    every_prefix(src);
}

#[test]
fn a_tag_with_many_attributes_keeps_the_last_of_each_name() {
    let n = 20_000;
    let mut src = String::from("<A");
    for i in 0..n {
        src.push_str(&format!(" a{i}=\"1\" a{}=\"2\"", i / 2));
    }
    src.push_str("/>");
    let d = parse(&src);
    let a = root(&d);
    // Names a0 .. a{n-1}; each a{k} with k < n/2 is read again later and ends up last read.
    assert_eq!(a.attrs.len(), n);
    let dups = d
        .diagnostics
        .iter()
        .filter(|x| x.code == "duplicate-attribute")
        .count();
    assert_eq!(dups, n);
}
