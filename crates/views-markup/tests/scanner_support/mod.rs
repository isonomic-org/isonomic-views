// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks every scanned tree must pass, and generated input to run them on.

use views_markup::{Document, Node, Span};

pub fn span_ok(src: &str, s: Span, what: &str) {
    assert!(
        s.start <= s.end && s.end <= src.len(),
        "{what}: {s:?} outside {src:?}"
    );
    assert!(
        src.is_char_boundary(s.start) && src.is_char_boundary(s.end),
        "{what}: {s:?} splits a character in {src:?}"
    );
}

/// What every tree must satisfy: spans inside the source on character boundaries, naming
/// their text, nested and in order; only the last node may be growing text.
fn check_nodes(src: &str, d: &Document, nodes: &[Node], within: Span, last_path: bool) {
    let mut at = within.start;
    for (k, n) in nodes.iter().enumerate() {
        let s = n.span();
        span_ok(src, s, "node");
        assert!(
            s.start >= at && s.end <= within.end,
            "{s:?} out of order or outside {within:?} in {src:?}"
        );
        at = s.end;
        let last = last_path && k + 1 == nodes.len();
        match n {
            Node::Element(e) => {
                span_ok(src, e.name_span, "name");
                assert_eq!(&src[e.name_span.start..e.name_span.end], e.tag, "{src:?}");
                assert_eq!(e.name_span.start, s.start + 1, "{src:?}");
                for a in &e.attrs {
                    span_ok(src, a.span, "attribute");
                    assert!(a.span.start >= e.name_span.end);
                    assert!(
                        src[a.span.start..a.span.end].starts_with(&a.name),
                        "{src:?}"
                    );
                }
                if !e.closed {
                    assert!(
                        d.diagnostics
                            .iter()
                            .any(|x| x.code == "unclosed-tag" && x.span == e.name_span),
                        "open <{}> has no unclosed-tag diagnostic in {src:?}",
                        e.tag
                    );
                }
                check_nodes(src, d, &e.children, s, last);
            }
            Node::Text(t) => {
                assert!(s.start < s.end, "empty text node in {src:?}");
                assert!(t.complete || last, "growing text before the end in {src:?}");
                if !t.complete {
                    assert_eq!(s.end, d.consumed, "{src:?}");
                }
            }
            Node::Expr(x) => {
                // A comment right after the expression joins its span.
                let own = format!("{{{}}}", x.src);
                let text = &src[s.start..s.end];
                assert!(text.starts_with(&own), "{src:?}");
                assert!(only_comments(&text[own.len()..]), "{src:?}");
            }
            _ => unreachable!(),
        }
    }
}

/// Whether `s` is nothing but whole comments, back to back.
fn only_comments(mut s: &str) -> bool {
    // As the scanner reads it, `<!-->` is a whole comment.
    while s.starts_with("<!--") {
        let Some(e) = s.find("-->") else {
            return false;
        };
        s = &s[e + 3..];
    }
    s.is_empty()
}

pub fn check_document(src: &str, d: &Document) {
    assert!(
        d.consumed <= src.len() && src.is_char_boundary(d.consumed),
        "{src:?}"
    );
    for x in &d.diagnostics {
        span_ok(src, x.span, x.code);
    }
    // A cut tag may span past `consumed`.
    check_nodes(src, d, &d.nodes, Span::new(0, src.len()), true);
}

const ATOMS: &[&str] = &[
    "<",
    ">",
    "/",
    "/>",
    "View",
    "Text",
    "Code",
    "Markdown",
    " ",
    "\n",
    "=",
    "\"",
    "'",
    "{",
    "}",
    "(",
    "]",
    "a",
    "<!--",
    "-->",
    "-",
    "!",
    "&amp;",
    "&lt",
    "x={1}",
    "</",
    "</Code>",
    "<Code>",
    "é",
    "\u{1F600}",
    "\u{a0}",
    "\\",
    "日本",
];

pub fn generated(count: usize, seed: u64) -> Vec<String> {
    let mut seed = seed;
    (0..count)
        .map(|_| {
            let mut s = String::new();
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let n = (seed % 24) as usize;
            for k in 0..n {
                let r = seed.rotate_left(k as u32 * 7) ^ (k as u64).wrapping_mul(0x9e37_79b9);
                s.push_str(ATOMS[(r % ATOMS.len() as u64) as usize]);
            }
            s
        })
        .collect()
}
