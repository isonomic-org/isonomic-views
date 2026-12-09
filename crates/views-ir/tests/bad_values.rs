// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What malformed attribute values leave in the node map: no props, only diagnostics.

use views_ir::{Doc, Kind, Limits, Node};

fn map(src: &str) -> Doc {
    Doc::parse(src, &Limits::default())
}

/// The first element node with this tag.
fn find<'a>(d: &'a Doc, tag: &str) -> &'a Node {
    d.nodes
        .values()
        .find(|n| n.kind == Kind::Element && n.tag == tag)
        .unwrap_or_else(|| panic!("no {tag}"))
}

fn codes(d: &Doc) -> Vec<&str> {
    d.diagnostics.iter().map(|x| x.code.as_str()).collect()
}

/// Given `<View><Image src=https://x.test/a.png /></View>` built as a map, when
/// the `Image` node is read, then it has no props at all and the map has exactly one error,
/// `unquoted-value`.
#[test]
fn an_unquoted_url_adds_no_props_to_the_map() {
    let d = map("<View><Image src=https://x.test/a.png /></View>");
    let img = find(&d, "Image");
    assert!(img.props.is_empty(), "{:?}", img.props);
    assert_eq!(codes(&d), ["unquoted-value"]);
}

/// Given `<View><Text ="disabled">t</Text></View>` built as a map, when the
/// `Text` node is read, then it has no prop at all.
#[test]
fn a_nameless_value_adds_no_prop_to_the_map() {
    let d = map("<View><Text =\"disabled\">t</Text></View>");
    let t = find(&d, "Text");
    assert!(t.props.is_empty(), "{:?}", t.props);
}

/// Given `<View><Button onClick={}>Go</Button></View>` built as a map, when the
/// `Button` node is read, then it has no `onClick` binding and the map has one
/// `empty-expression` warning.
#[test]
fn an_empty_event_binding_never_reaches_the_map() {
    let d = map("<View><Button onClick={}>Go</Button></View>");
    let b = find(&d, "Button");
    assert_eq!(b.binding("onClick"), None);
    assert_eq!(codes(&d), ["empty-expression"]);
}
