// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The scanner on split, broken and hostile input, and against serde_json on whole input.

use super::*;

fn scan(pieces: &[&str]) -> Vec<(Slot, String, bool)> {
    let mut s = Scanner::default();
    let mut got: Vec<(Slot, String, bool)> = Vec::new();
    for p in pieces {
        s.feed(p, &mut |e| match e {
            Event::Char(slot, c) => match got.iter_mut().find(|g| g.0 == slot) {
                Some(g) => g.1.push(c),
                None => got.push((slot, c.to_string(), false)),
            },
            Event::End(slot) => match got.iter_mut().find(|g| g.0 == slot) {
                Some(g) => g.2 = true,
                None => got.push((slot, String::new(), true)),
            },
        });
    }
    got
}

#[test]
fn any_split_gives_the_same_strings() {
    let input =
        r#"{"title": "A \"q\" \u00e9", "x": {"source": "no"}, "source": "<V>\n\ud83d\ude00</V>"}"#;
    let whole = scan(&[input]);
    assert_eq!(
        whole,
        [
            (Slot::Title, "A \"q\" é".to_string(), true),
            (Slot::Source, "<V>\n😀</V>".to_string(), true),
        ]
    );
    let chars: Vec<String> = input.chars().map(String::from).collect();
    let refs: Vec<&str> = chars.iter().map(String::as_str).collect();
    assert_eq!(scan(&refs), whole);
}

#[test]
fn edits_are_read_by_index() {
    let input =
        r#"{"id":"view_1","edits":[{"find":"a","replace":"b"},{"replace":"d","find":"c"}]}"#;
    assert_eq!(
        scan(&[input]),
        [
            (Slot::Id, "view_1".into(), true),
            (Slot::Find(0), "a".into(), true),
            (Slot::Replace(0), "b".into(), true),
            (Slot::Replace(1), "d".into(), true),
            (Slot::Find(1), "c".into(), true),
        ]
    );
}

#[test]
fn broken_input_never_fails() {
    for junk in [
        "",
        "]]]}}}",
        "\"source\": \"x\"",
        r#"{"source": "\u12"#,
        r#"{"source": "\ud800 lone"}"#,
        r#"{"source" "x" "y"}"#,
    ] {
        let _ = scan(&[junk]);
    }
    assert_eq!(
        scan(&[r#"{"source": "\ud800 x"}"#]),
        [(Slot::Source, "\u{FFFD} x".into(), true)]
    );
}

#[test]
fn deep_nesting_and_long_keys_keep_memory_bounded() {
    let mut s = Scanner::default();
    let mb = 1 << 20;
    for piece in ["[", "{\"a\":", "{\"a\":["] {
        let mut s = Scanner::default();
        s.feed(&piece.repeat(mb / piece.len()), &mut |_| {});
        assert!(s.stack.len() <= MAX_DEPTH && !s.closed);
        s.feed(&"]}".repeat(mb), &mut |_| {});
    }
    s.feed("{\"", &mut |_| {});
    s.feed(&"k".repeat(mb), &mut |_| {});
    s.feed(&"é😀".repeat(mb / 8), &mut |_| {});
    assert!(s.key.len() <= MAX_KEY);
    // The long key matches nothing, and the scanner reads on.
    let mut got = Vec::new();
    s.feed(
        r#"": "x", "source": "ok", "edits": [1,1,1,1,1,1,1,1,1,1]}"#,
        &mut |e| got.push(e),
    );
    assert_eq!(got.last(), Some(&Event::End(Slot::Source)));
    assert!(s.closed());
}

#[test]
fn slots_deep_inside_count_by_depth_not_by_frames() {
    // Nesting past the kept frames, then back out to the edits.
    let deep = format!("{}{}", "[".repeat(40), "]".repeat(40));
    let input = format!(
        r#"{{"x": {deep}, "edits": [{deep}, {{"y": {deep}, "find": "f", "replace": "r"}}], "source": "s"}}"#
    );
    assert_eq!(
        scan(&[&input]),
        [
            (Slot::Find(1), "f".into(), true),
            (Slot::Replace(1), "r".into(), true),
            (Slot::Source, "s".into(), true),
        ]
    );
    let inside = format!(r#"{{"x": {}{{"source": "no"}}"#, "[".repeat(20));
    assert_eq!(scan(&[&inside]), []);
}

#[test]
fn a_stray_closer_before_the_object_is_skipped() {
    assert_eq!(
        scan(&["]} ", r#"{"source": "a"}"#]),
        [(Slot::Source, "a".into(), true)]
    );
}

#[test]
fn surrogates_in_any_order_never_fail() {
    for input in [
        r#"{"source": "\udc00\ud800"}"#,
        r#"{"source": "\ud800\ud800\ude00"}"#,
        r#"{"source": "\ude00"}"#,
        r#"{"source": "\ud800\u0041"}"#,
        "{\"source\": \"\u{1}\t\u{1f}\"}",
    ] {
        let whole = scan(&[input]);
        for (cut, _) in input.char_indices() {
            assert_eq!(
                scan(&[&input[..cut], &input[cut..]]),
                whole,
                "{input} at {cut}"
            );
        }
    }
    assert_eq!(
        scan(&[r#"{"source": "\udc00\ud800\ude00\ud800"}"#])[0].1,
        "\u{FFFD}\u{10200}\u{FFFD}"
    );
}

/// A seeded generator, so the tests stay hermetic and repeatable.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
}

const CHARS: &[char] = &[
    'a',
    'Z',
    ' ',
    '<',
    '>',
    '"',
    '\\',
    '/',
    '\n',
    '\t',
    '\u{0}',
    '\u{1f}',
    'é',
    '✓',
    '\u{7f}',
    '\u{2028}',
    '😀',
    '\u{10FFFF}',
    '\u{FFFD}',
    '{',
    '}',
    '[',
    ']',
    ',',
    ':',
];
const KEYS: &[&str] = &[
    "title", "source", "id", "edits", "find", "replace", "x", "sourcé", "a\"b", "edits ",
];

/// A string written as JSON with escapes picked at random, as different writers do.
fn write_str(r: &mut Rng, s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        let mut units = [0u16; 2];
        match (c, r.below(3)) {
            ('"' | '\\', _) => out.extend(['\\', c]),
            ('\n', 1) => out.push_str("\\n"),
            ('/', 1) => out.push_str("\\/"),
            (c, 0) | (c @ '\u{0}'..='\u{1f}', _) => {
                for u in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{u:04x}"));
                }
            }
            (c, _) => out.push(c),
        }
    }
    out.push('"');
}

fn random_str(r: &mut Rng) -> String {
    (0..r.below(12)).map(|_| *r.pick(CHARS)).collect()
}

/// A random JSON value, written with random spacing.
fn write_value(r: &mut Rng, depth: usize, out: &mut String) {
    let space = |r: &mut Rng, out: &mut String| out.push_str(r.pick(&["", " ", "\n  "]));
    match if depth > 12 { r.below(3) } else { r.below(6) } {
        0 => {
            let s = random_str(r);
            write_str(r, &s, out);
        }
        1 => out.push_str(r.pick(&["0", "-1.5e3", "true", "null", "123456789012345678901"])),
        2 => write_str(r, "", out),
        3 => {
            out.push('[');
            for i in 0..r.below(4) {
                if i > 0 {
                    out.push(',');
                }
                space(r, out);
                write_value(r, depth + 1, out);
            }
            out.push(']');
        }
        _ => write_object(r, depth + 1, out),
    }
}

fn write_object(r: &mut Rng, depth: usize, out: &mut String) {
    let mut keys: Vec<&str> = (0..r.below(8)).map(|_| *r.pick(KEYS)).collect();
    keys.sort_unstable();
    keys.dedup();
    out.push('{');
    for (i, k) in keys.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_str(r, k, out);
        out.push_str(r.pick(&[":", " : "]));
        if *k == "edits" && depth <= 1 {
            out.push('[');
            for j in 0..r.below(4) {
                if j > 0 {
                    out.push(',');
                }
                write_object(r, depth + 2, out);
            }
            out.push(']');
        } else if *k != "edits" && *k != "x" && r.below(3) > 0 {
            let s = random_str(r);
            write_str(r, &s, out);
        } else {
            write_value(r, depth, out);
        }
    }
    out.push('}');
}

/// The slot strings serde_json reads from the whole input, in the order they end.
fn expected(v: &serde_json::Value) -> Vec<(Slot, String, bool)> {
    let mut want = Vec::new();
    let Some(top) = v.as_object() else {
        return want;
    };
    let mut push = |slot, v: &serde_json::Value| {
        if let Some(s) = v.as_str() {
            want.push((slot, s.to_string(), true));
        }
    };
    for (k, v) in top {
        match k.as_str() {
            "title" => push(Slot::Title, v),
            "source" => push(Slot::Source, v),
            "id" => push(Slot::Id, v),
            "edits" => {
                for (i, e) in v.as_array().into_iter().flatten().enumerate() {
                    for (k, v) in e.as_object().into_iter().flatten() {
                        match k.as_str() {
                            "find" => push(Slot::Find(i), v),
                            "replace" => push(Slot::Replace(i), v),
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }
    want
}

fn sorted(mut v: Vec<(Slot, String, bool)>) -> Vec<(Slot, String, bool)> {
    v.sort_by_key(|(s, ..)| format!("{s:?}"));
    v
}

#[test]
fn the_scanner_reads_what_serde_json_reads_at_every_cut() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut slots, mut edits) = (0, 0);
    for n in 0..600 {
        let mut text = String::new();
        write_object(&mut r, 0, &mut text);
        let whole: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| {
            panic!("generated input {n} is not JSON ({e}): {text}");
        });
        let want = sorted(expected(&whole));
        slots += want.len();
        edits += want
            .iter()
            .filter(|w| matches!(w.0, Slot::Replace(_)))
            .count();
        assert_eq!(sorted(scan(&[&text])), want, "{text}");
        let cuts: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
        let every = cuts.len() < 300;
        for (k, &cut) in cuts.iter().enumerate() {
            if !every && k % 17 != 0 {
                continue;
            }
            let mut pieces = vec![&text[..cut]];
            let rest = &text[cut..];
            let mid = cuts[r.below(cuts.len())].saturating_sub(cut);
            if mid > 0 && rest.is_char_boundary(mid) {
                pieces.extend([&rest[..mid], &rest[mid..]]);
            } else {
                pieces.push(rest);
            }
            assert_eq!(sorted(scan(&pieces)), want, "{text} cut at {cut}");
            // Every prefix reads a prefix of each string.
            for (slot, got, _) in scan(&[&text[..cut]]) {
                let full = want.iter().find(|w| w.0 == slot).unwrap();
                assert!(full.1.starts_with(&got), "{text} cut at {cut}");
            }
        }
    }
    assert!(
        slots > 400 && edits > 20,
        "the inputs reach the slots ({slots}, {edits})"
    );
}

#[test]
fn random_fragments_never_fail() {
    let mut r = Rng(7);
    let bits = [
        "{", "}", "[", "]", ",", ":", "\"", "\\", "\\u", "d83d", "\\udc00", "source", "edits",
        "find", "é", "😀", " ", "\n", "0", "x",
    ];
    for _ in 0..2000 {
        let mut s = Scanner::default();
        for _ in 0..r.below(60) {
            s.feed(r.pick(&bits), &mut |_| {});
        }
        assert!(s.stack.len() <= MAX_DEPTH && s.key.len() <= MAX_KEY);
    }
}
