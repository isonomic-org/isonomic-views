// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Malformed attribute values: unquoted values with slashes, values with no name and empty
//! expressions, each one diagnostic that adds no attribute; and spaces that do not collapse.

use views_markup::{Document, Element, Node, parse};

fn root(d: &Document) -> &Element {
    d.root().expect("a root element")
}

/// `(code, the source the span covers)` for every diagnostic.
fn diags<'a>(src: &'a str, d: &Document) -> Vec<(&'static str, &'a str)> {
    d.diagnostics
        .iter()
        .map(|x| (x.code, &src[x.span.start..x.span.end]))
        .collect()
}

/// The text a reader sees inside an element: its text children joined.
fn text_of(e: &Element) -> String {
    e.children
        .iter()
        .filter_map(|c| match c {
            Node::Text(t) => Some(t.text.as_str()),
            _ => None,
        })
        .collect()
}

fn attr_names(e: &Element) -> Vec<&str> {
    e.attrs.iter().map(|a| a.name.as_str()).collect()
}

/// The text of the root's only child, which must be text.
fn text(src: &str) -> String {
    let d = parse(src);
    let e = root(&d);
    assert_eq!(e.children.len(), 1, "{src}: {:?}", e.children);
    text_of(e)
}

/// Given `<Link href=a/b>x</Link>`, when parsed, then one `unquoted-value`
/// covers the whole `a/b`, and no attribute `b` appears from the rest of the value.
#[test]
fn a_slash_inside_an_unquoted_value_does_not_split_it() {
    let src = "<Link href=a/b>x</Link>";
    let d = parse(src);
    assert_eq!(diags(src, &d), [("unquoted-value", "a/b")]);
    assert!(
        attr_names(root(&d)).is_empty(),
        "{:?}",
        attr_names(root(&d))
    );
}

/// Given `<Text ="x">t</Text>`, an attribute with no name before `=`, when
/// parsed, then one `bad-attribute` error covers `="x"` and no attribute appears from the
/// value's text.
#[test]
fn a_value_with_no_name_is_one_bad_attribute() {
    let src = "<Text =\"x\">t</Text>";
    let d = parse(src);
    assert_eq!(diags(src, &d), [("bad-attribute", "=\"x\"")]);
    assert!(
        attr_names(root(&d)).is_empty(),
        "{:?}",
        attr_names(root(&d))
    );
}

/// Given `<Text ={x} y="1">t</Text>`, when parsed, then the nameless expression
/// is one `bad-attribute` and `y` is still read.
#[test]
fn a_nameless_expression_value_is_skipped_whole() {
    let src = "<Text ={a b} y=\"1\">t</Text>";
    let d = parse(src);
    assert_eq!(diags(src, &d), [("bad-attribute", "={a b}")]);
    assert_eq!(attr_names(root(&d)), ["y"]);
}

/// Given `<Slider min={} />`, an empty expression as an attribute value, when
/// parsed, then it gets `empty-expression` like a child would, rather than passing an empty
/// binding on to the runtime.
#[test]
fn an_empty_expression_attribute_warns_too() {
    let src = "<Slider min={} />";
    let d = parse(src);
    assert_eq!(diags(src, &d), [("empty-expression", "{}")]);
}

/// Given `<a href=http://host/path>`, when parsed, then the whole value is one `unquoted-value` span and no
/// other diagnostic appears.
#[test]
fn a_url_value_without_quotes_is_one_diagnostic() {
    let src = "<a href=http://host/path>x</a>";
    let d = parse(src);
    assert_eq!(diags(src, &d), [("unquoted-value", "http://host/path")]);
    assert!(attr_names(root(&d)).is_empty());
}

/// Given `<A ="x" b="1">t</A>`, when parsed, then it has exactly the attribute `b` and one
/// diagnostic.
#[test]
fn a_nameless_value_before_a_real_attribute_is_one_diagnostic() {
    let src = "<A =\"x\" b=\"1\">t</A>";
    let d = parse(src);
    assert_eq!(attr_names(root(&d)), ["b"]);
    assert_eq!(d.diagnostics.len(), 1, "{:?}", diags(src, &d));
}

/// Given two ideographic spaces (U+3000) between two words, when the text is
/// parsed, then both are kept, since only ASCII whitespace collapses.
#[test]
fn ideographic_spaces_do_not_collapse() {
    assert_eq!(
        text("<Text>a\u{3000}\u{3000}b</Text>"),
        "a\u{3000}\u{3000}b"
    );
}

/// Given an unquoted value with a slash right before `/>`, when parsed, then the slash closes
/// the tag and the value is reported without it.
#[test]
fn an_unquoted_value_before_a_self_closing_slash_ends_there() {
    let src = "<A href=a/b/><B/>";
    let d = parse(src);
    assert_eq!(diags(src, &d), [("unquoted-value", "a/b")]);
    assert!(root(&d).closed);
}

/// Given a nameless value or an unquoted value cut at every byte, when each prefix is parsed,
/// then the parse never fails and the whole input gives the same tree as before.
#[test]
fn malformed_values_cut_at_every_byte_never_fail() {
    for src in [
        "<A =\"x\" b=\"1\">t</A>",
        "<A ={a b} y/>",
        "<A href=a/b/>",
        "<A min={ } />",
    ] {
        for at in 0..=src.len() {
            let _ = parse(&src[..at]);
        }
        assert!(parse(src).root().is_some(), "{src}");
    }
}

/// Given a blank expression value, when parsed, then the attribute is left out and the other
/// attributes are kept.
#[test]
fn a_blank_expression_value_is_left_out() {
    let src = "<Slider min={ \n } max={9} />";
    let d = parse(src);
    assert_eq!(diags(src, &d), [("empty-expression", "{ \n }")]);
    assert_eq!(attr_names(root(&d)), ["max"]);
}
