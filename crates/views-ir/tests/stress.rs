// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stress tests for the node map: large sources, deep nesting, hostile input and long
//! streaming sessions. Times are generous bounds that only catch blow-ups (quadratic work,
//! runaway recursion), not small slowdowns.

use std::time::{Duration, Instant};

use views_ir::{Artifact, Doc, Edit, Limits};

fn lim() -> Limits {
    Limits::default()
}

fn big_list(rows: usize) -> String {
    let mut s = String::from("<View version=\"0.1\">\n<Col class=\"gap-2\">\n");
    for i in 0..rows {
        s.push_str(&format!(
            "  <Row key=\"r{i}\"><Text>Row {i}</Text><Badge tone=\"info\">{{{i} * 2}}</Badge></Row>\n"
        ));
    }
    s.push_str("</Col>\n</View>\n");
    s
}

fn timed<T>(what: &str, max: Duration, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let out = f();
    let took = t.elapsed();
    eprintln!("{what}: {took:?}");
    assert!(took < max, "{what} took {took:?}, more than {max:?}");
    out
}

#[test]
fn a_source_at_the_size_limit_parses_quickly() {
    let mut src = big_list(5_000);
    src.truncate(lim().max_source);
    let doc = timed("parse 256 KB", Duration::from_secs(5), || {
        Doc::parse(&src, &lim())
    });
    assert!(doc.len() <= lim().max_nodes);
    assert!(
        doc.diagnostics
            .iter()
            .any(|d| d.code.contains("limit") || d.code.contains("too"))
    );
}

#[test]
fn streaming_a_large_view_in_small_chunks_stays_linear() {
    let src = big_list(300);
    let mut a = Artifact::create("", lim());
    timed(
        "stream 300 rows by 7 bytes",
        Duration::from_secs(20),
        || {
            let mut i = 0;
            while i < src.len() {
                let mut j = (i + 7).min(src.len());
                while !src.is_char_boundary(j) {
                    j += 1;
                }
                a.append(&src[i..j]);
                i = j;
            }
        },
    );
    let full = Doc::parse(&src, &lim());
    assert_eq!(a.doc().len(), full.len());
    eprintln!("full reparses: {}", a.full_reparses());
}

#[test]
fn deep_nesting_far_past_the_depth_limit_does_not_overflow() {
    for depth in [100usize, 5_000, 50_000] {
        let mut s = String::from("<View version=\"0.1\">");
        for _ in 0..depth {
            s.push_str("<Col>");
        }
        s.push_str("<Text>deep</Text>");
        let doc = Doc::parse(&s, &lim());
        for id in doc.preorder() {
            assert!(doc.depth(id) <= lim().max_depth + 2);
        }
        let mut a = Artifact::create("", lim());
        a.append(&s);
        a.append("</Col>");
    }
}

#[test]
fn deep_expressions_inside_attributes_do_not_overflow() {
    for n in [100usize, 10_000, 100_000] {
        let open = "(".repeat(n);
        let close = ")".repeat(n);
        let s = format!(
            "<View version=\"0.1\"><Text>{{{open}1{close}}}</Text><Button onClick={{{open}</Button></View>"
        );
        let _ = Doc::parse(&s, &lim());
        let braces = "{".repeat(n);
        let s = format!("<View version=\"0.1\"><Text a={braces}>x</Text></View>");
        let _ = Doc::parse(&s, &lim());
    }
}

#[test]
fn hostile_bytes_never_panic() {
    let pieces = [
        "<",
        ">",
        "/",
        "</",
        "/>",
        "{",
        "}",
        "\"",
        "'",
        "=",
        "<!--",
        "-->",
        "<View",
        "<Text",
        "</View>",
        "</Text>",
        " a",
        "={",
        "}}",
        "\\",
        "\u{0}",
        "é",
        "日本",
        "🙂",
        "\r\n",
        "\t",
        "<![CDATA[",
        "&amp;",
        "&#x1F600;",
        "&",
        "<Col key=",
        "<For each={",
        "{{",
        "`",
        "${",
    ];
    let mut x: u64 = 0x9e3779b97f4a7c15;
    for _ in 0..400 {
        let mut s = String::new();
        let n = (x % 120) as usize;
        for _ in 0..n {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            s.push_str(pieces[(x % pieces.len() as u64) as usize]);
        }
        let mut a = Artifact::create("", lim());
        let mut i = 0;
        for (k, _) in s.char_indices().skip(1).step_by(3) {
            a.append(&s[i..k]);
            i = k;
        }
        a.append(&s[i..]);
        let full = Doc::parse(&s, &lim());
        assert_eq!(a.doc().len(), full.len(), "stream vs parse for {s:?}");
        let _ = a.apply_edits(&[Edit::new("<", "</")]);
        let _ = Doc::from_json(&a.doc().to_json());
    }
}

#[test]
fn many_long_text_nodes_are_capped() {
    let long = "x".repeat(lim().max_text * 3);
    let s =
        format!("<View version=\"0.1\"><Text>{long}</Text><Text title=\"{long}\">a</Text></View>");
    let doc = Doc::parse(&s, &lim());
    for id in doc.preorder() {
        let n = doc.node(id).unwrap();
        assert!(
            n.text.len() <= lim().max_text,
            "text {} bytes",
            n.text.len()
        );
        for (k, v) in &n.props {
            assert!(v.len() <= lim().max_text, "prop {k} {} bytes", v.len());
        }
    }
}

#[test]
fn a_long_editing_session_keeps_ids_bounded() {
    let mut a = Artifact::create(&big_list(20), lim());
    timed("2000 edits", Duration::from_secs(30), || {
        for i in 0..2_000 {
            let r = if i % 20 == 3 { 4 } else { i % 20 };
            let edits = [Edit::new(
                format!("<Text>Row {r}</Text>"),
                format!("<Text>Row {r}</Text>"),
            )];
            a.apply_edits(&edits).unwrap();
            let (f, t) = if i % 2 == 0 {
                ("Row 3<", "Row 3!<")
            } else {
                ("Row 3!<", "Row 3<")
            };
            a.apply_edits(&[Edit::new(f, t)]).unwrap();
        }
    });
    eprintln!("next id after session: {}", a.doc().next_id);
    assert!(
        a.doc().next_id < 10_000,
        "ids grow without bound: {}",
        a.doc().next_id
    );
}

#[test]
#[ignore = "overlapping matches are not counted: https://github.com/isonomic-org/isonomic-views/issues/61"]
fn a_find_that_overlaps_itself_is_ambiguous() {
    // "aa" occurs twice in "aaa" (at 0 and at 1); the contract says a find must occur once.
    let mut a = Artifact::create("<View version=\"0.1\"><Text>aaa</Text></View>", lim());
    let r = a.apply_edits(&[Edit::new("aa", "b")]);
    assert!(
        r.is_err(),
        "an overlapping find was applied: {}",
        a.source()
    );
}
