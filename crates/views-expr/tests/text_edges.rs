// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text functions count Unicode scalar values, edge inputs have one answer each, and the
//! address check follows the rule the spec writes down.

use std::panic;

use views_expr::{
    Empty, ErrorKind, Evaluator, FUNCTIONS, Limits, Value, eval_str, evaluate, is_email, parse,
};

fn at(src: &str) -> Result<Value, String> {
    eval_str(src, &Empty, Limits::default())
}

fn ev(src: &str) -> Value {
    at(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(src: &str) -> String {
    ev(src).to_text()
}

fn kind(src: &str) -> Option<ErrorKind> {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    evaluate(&e, &Empty, Limits::default())
        .err()
        .map(|e| e.kind)
}

fn steps(src: &str) -> (Result<Value, String>, u64) {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let mut ev = Evaluator::new(&Empty, Limits::default());
    let r = ev.eval(&e).map_err(|e| e.to_string());
    (r, ev.steps())
}

fn doc_of(name: &str) -> &'static str {
    FUNCTIONS
        .iter()
        .find(|(n, _, _)| *n == name)
        .map_or("", |r| r.2)
}

fn lit(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// Evaluate without letting a panic end the run: a panic is `None`.
fn no_panic(src: &str) -> Option<Result<Value, String>> {
    let src = src.to_string();
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let r = panic::catch_unwind(move || at(&src)).ok();
    panic::set_hook(hook);
    r
}

/// Texts mixing one-byte letters, accents (precomposed and combining), emoji and joiners.
fn mixed(n: usize) -> Vec<String> {
    let bits = [
        "a",
        "é",
        "e\u{301}",
        "😀",
        "👨\u{200d}👩\u{200d}👧",
        "ß",
        " ",
        "日",
        "🇫🇷",
    ];
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    (0..n)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (0..(seed % 9))
                .map(|i| bits[((seed >> (i * 4)) % bits.len() as u64) as usize])
                .collect()
        })
        .collect()
}

#[test]
fn text_functions_count_unicode_scalars_never_bytes() {
    assert_eq!(text("len('é')"), "1");
    assert_eq!(text("len('😀')"), "1");
    assert_eq!(text("len('𝄞a')"), "2");
    assert_eq!(text("slice('日本語', 1, 2)"), "本");
    assert_eq!(text("indexOf('日本語', '語')"), "2");
    assert_eq!(text("indexOf('😀a', 'a')"), "1");
    assert_eq!(text("padStart('日', 3, '·')"), "··日");
    assert_eq!(text("padEnd('é', 3, '😀')"), "é😀😀");
    assert_eq!(text("len(split('é😀', ''))"), "2");
}

#[test]
fn joined_emoji_and_combining_marks_count_as_their_scalars() {
    let family = "👨\u{200d}👩\u{200d}👧";
    // Three people and two joiners.
    assert_eq!(text(&format!("len({})", lit(family))), "5");
    assert_eq!(text(&format!("slice({}, 0, 1)", lit(family))), "👨");
    // A letter and its combining accent are two; the precomposed letter is one.
    assert_eq!(text("len('e\u{301}')"), "2");
    assert_eq!(text("slice('e\u{301}x', 1)"), "\u{301}x");
    assert_eq!(text("indexOf('e\u{301}x', 'x')"), "2");
    // A flag is two regional indicators.
    assert_eq!(text("len('🇫🇷')"), "2");
    assert_eq!(text("padStart('🇫🇷', 3)"), " 🇫🇷");
}

#[test]
fn case_follows_the_full_unicode_mapping() {
    // One character may become several, so `len` can change.
    assert_eq!(text("upper('ß')"), "SS");
    assert_eq!(text("len(upper('straße'))"), "7");
    assert_eq!(text("lower('İ')"), "i\u{307}");
    assert_eq!(text("upper('é')"), "É");
    assert_eq!(text("lower('ÉÀ')"), "éà");
    assert_eq!(text("upper('日😀')"), "日😀");
}

#[test]
fn slicing_mixed_text_loses_nothing() {
    for s in mixed(300) {
        let n = ev(&format!("len({})", lit(&s))).as_num().unwrap_or(0.0) as usize;
        assert_eq!(n, s.chars().count(), "{s:?}");
        assert_eq!(
            text(&format!("len(split({}, ''))", lit(&s))),
            n.to_string(),
            "{s:?}"
        );
        assert_eq!(
            text(&format!("join(split({}, ''), '')", lit(&s))),
            s,
            "{s:?}"
        );
        for i in 0..=n + 1 {
            let joined = text(&format!("slice({0}, 0, {i}) + slice({0}, {i})", lit(&s)));
            assert_eq!(joined, s, "{s:?} at {i}");
        }
    }
}

#[test]
fn padding_is_counted_and_charged_by_the_character() {
    let (r, n) = steps("len(padStart('a', 30000, 'é·'))");
    assert_eq!(r, Ok(Value::Num(30_000.0)));
    assert!(n < 1_000, "{n}");
    // The text limit is in bytes and is checked before the text is built.
    assert_eq!(kind("padStart('a', 20000, '😀😀')"), Some(ErrorKind::Size));
}

#[test]
fn empty_find_and_empty_separator() {
    assert_eq!(text("replace('abc', '', 'x')"), "abc");
    assert_eq!(text("replace('', '', 'x')"), "");
    assert_eq!(ev("split('abc', '')"), ev("['a', 'b', 'c']"));
    assert_eq!(ev("split('', '')"), ev("[]"));
    assert_eq!(ev("split('', ',')"), ev("['']"));
    assert_eq!(ev("split('a', 'a')"), ev("['', '']"));
    assert_eq!(text("len(split('a,b,,c', ','))"), "4");
    assert_eq!(ev("contains('abc', '')"), Value::Bool(true));
    assert_eq!(ev("startsWith('abc', '')"), Value::Bool(true));
    assert_eq!(text("indexOf('abc', '')"), "0");
    assert_eq!(text("padStart('ab', 5, '')"), "ab");
    assert_eq!(
        kind("split(repeat('ab', 30000), '')"),
        Some(ErrorKind::Size)
    );
    assert!(doc_of("split").contains("empty"), "{}", doc_of("split"));
    assert!(doc_of("replace").contains("empty"), "{}", doc_of("replace"));
}

#[test]
fn null_text_gives_null_and_a_null_text_after_it_is_empty() {
    for src in [
        "upper(null)",
        "lower(null)",
        "trim(null)",
        "contains(null, 'a')",
        "startsWith(null, 'a')",
        "endsWith(null, 'a')",
        "indexOf(null, 'a')",
        "split(null, ',')",
        "replace(null, 'a', 'b')",
        "padStart(null, 3)",
        "padEnd(null, 3)",
        "repeat(null, 3)",
        "slice(null, 1)",
        "isEmail(null)",
    ] {
        assert_eq!(ev(src), Value::Null, "{src}");
    }
    assert_eq!(text("text(null)"), "");
    assert_eq!(text("len(null)"), "0");
    assert_eq!(text("join(null)"), "");
    // A later text argument that is null stands for empty text.
    for (src, want) in [
        ("replace('abc', 'b', null)", "ac"),
        ("replace('abc', null, 'x')", "abc"),
        ("join(['a', 'b'], null)", "ab"),
        ("padStart('ab', 4, null)", "ab"),
        ("slice('abc', 1, null)", "bc"),
        ("split('ab', null)", "a, b"),
    ] {
        assert_eq!(text(src), want, "{src}");
    }
    for (src, want) in [
        ("contains('abc', null)", true),
        ("startsWith('abc', null)", true),
        ("endsWith('abc', null)", true),
    ] {
        assert_eq!(ev(src), Value::Bool(want), "{src}");
    }
    assert_eq!(text("indexOf('abc', null)"), "0");
    // A count or position that is null is a type error, as for every number argument.
    for src in [
        "padStart('ab', null)",
        "padEnd('ab', null, '-')",
        "repeat('ab', null)",
        "slice('abc', null)",
    ] {
        assert_eq!(kind(src), Some(ErrorKind::Type), "{src}");
    }
    // In a list, null is an item like any other.
    assert_eq!(ev("contains([1, null], null)"), Value::Bool(true));
    assert_eq!(text("indexOf([1, null], null)"), "1");
}

#[test]
fn text_functions_take_any_argument_without_panicking() {
    let calls = [
        ("upper", 1),
        ("lower", 1),
        ("trim", 1),
        ("len", 1),
        ("text", 1),
        ("isEmail", 1),
        ("contains", 2),
        ("startsWith", 2),
        ("endsWith", 2),
        ("split", 2),
        ("indexOf", 2),
        ("repeat", 2),
        ("join", 2),
        ("slice", 3),
        ("replace", 3),
        ("padStart", 3),
        ("padEnd", 3),
        ("plural", 3),
    ];
    let odd = [
        "null",
        "''",
        "[1, 'a']",
        "{a: 1}",
        "date(2026, 1, 1)",
        "sqrt(-1)",
        "pow(10, 400)",
        "pow(10, 300)",
        "-1",
        "'👨\u{200d}👩'",
    ];
    for (name, arity) in calls {
        for (pos, v) in (0..arity).flat_map(|p| odd.iter().map(move |v| (p, *v))) {
            let args: Vec<&str> = (0..arity)
                .map(|i| if i == pos { v } else { "'ab'" })
                .collect();
            let src = format!("{name}({})", args.join(", "));
            assert!(no_panic(&src).is_some(), "{src} panicked");
        }
    }
}

#[test]
fn email_rule_case_by_case() {
    for (s, ok) in [
        ("a@b.co", true),
        ("  a@b.co  ", true),
        ("first.last+tag@sub.example.org", true),
        ("a@b.12", true),
        ("é@b.co", true),
        ("a b@c.de", false),
        ("a@b.co\tx", false),
        ("a@@b.co", false),
        ("a@b@c.co", false),
        ("@b.co", false),
        ("a@", false),
        ("a@b", false),
        ("a@b..co", false),
        ("a@.co", false),
        ("a@b.co.", false),
        ("a@b.c", false),
        ("", false),
    ] {
        assert_eq!(
            ev(&format!("isEmail({})", lit(s))),
            Value::Bool(ok),
            "{s:?}"
        );
    }
    assert_eq!(ev("isEmail(5)"), Value::Bool(false));
    let doc = doc_of("isEmail");
    for word in ["trim", "one @", "two"] {
        assert!(doc.contains(word), "{word} missing from {doc}");
    }
}

#[test]
fn email_formula_and_form_rule_agree() {
    let bits = ["a", "@", ".", " ", "co", "é", "-", "\n"];
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..3_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let s: String = (0..(seed % 10))
            .map(|i| bits[((seed >> (i * 3)) % bits.len() as u64) as usize])
            .collect();
        let formula = ev(&format!("isEmail({})", lit(&s)));
        assert_eq!(formula, Value::Bool(is_email(s.trim())), "{s:?}");
    }
}

#[test]
fn email_check_of_a_long_text_is_cheap() {
    let (_, built) = steps("repeat('a.', 30000) + '@b.co'");
    let (r, n) = steps("isEmail(repeat('a.', 30000) + '@b.co')");
    assert!(matches!(r, Ok(Value::Bool(_))), "{r:?}");
    assert!(n - built < 5, "{n} {built}");
}
