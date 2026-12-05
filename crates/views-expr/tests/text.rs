// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `title` and `match`.

use std::collections::BTreeMap;

use views_expr::{ErrorKind, Limits, Value, evaluate, parse};

fn run(src: &str) -> Result<Value, views_expr::EvalError> {
    let scope: BTreeMap<String, Value> = BTreeMap::new();
    evaluate(&parse(src).expect("parses"), &scope, Limits::default())
}

fn ev(src: &str) -> Value {
    run(src).unwrap_or_else(|e| panic!("{src}: {}", e.message))
}

/// `match(text, pattern)` written with the pattern as a Rust string, so no escaping is
/// doubled by hand.
fn found(text: &str, pattern: &str) -> Option<String> {
    let quote = |s: &str| format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"));
    let src = format!("match({}, {})", quote(text), quote(pattern));
    match ev(&src) {
        Value::Null => None,
        v => Some(v.to_text()),
    }
}

fn kind(src: &str) -> ErrorKind {
    run(src).expect_err(src).kind
}

#[test]
fn title_capitalises_each_word() {
    assert_eq!(ev("title('ADA lovelace')"), Value::str("Ada Lovelace"));
    assert_eq!(ev("title('  two  spaces ')"), Value::str("  Two  Spaces "));
    assert_eq!(ev("title(\"o'neil-smith\")"), Value::str("O'neil-Smith"));
    assert_eq!(ev("title('élan vital 2nd')"), Value::str("Élan Vital 2nd"));
    assert_eq!(ev("title('')"), Value::str(""));
    assert_eq!(ev("title(42)"), Value::str("42"));
    assert_eq!(ev("title(null)"), Value::Null);
    assert_eq!(kind("title()"), ErrorKind::Function);
    assert_eq!(kind("title('a', 'b')"), ErrorKind::Function);
}

#[test]
fn match_finds_the_leftmost_part() {
    assert_eq!(found("Order 42, line 7", r"\d+").as_deref(), Some("42"));
    assert_eq!(found("no digits", r"\d"), None);
    assert_eq!(found("abc", "").as_deref(), Some(""));
    assert_eq!(
        found("ada@example.org", r"@[\w.]+$").as_deref(),
        Some("@example.org")
    );
    assert_eq!(found("x-1234-y", "^x").as_deref(), Some("x"));
    assert_eq!(found("x-1234-y", "^1"), None);
    assert_eq!(found("cat dog", "dog|cat").as_deref(), Some("cat"));
    assert_eq!(found("aaa", "a+?").as_deref(), Some("a"));
    assert_eq!(found("aaa", "a*").as_deref(), Some("aaa"));
    assert_eq!(found("<b><i>", "<.*?>").as_deref(), Some("<b>"));
    assert_eq!(found("<b><i>", "<.*>").as_deref(), Some("<b><i>"));
    assert_eq!(
        found("2026-12-04", r"\d{4}-\d{2}").as_deref(),
        Some("2026-12")
    );
    assert_eq!(found("ab12", "[^a-z]{1,}").as_deref(), Some("12"));
    assert_eq!(found("a1b22c333", r"\d{2,3}").as_deref(), Some("22"));
    assert_eq!(found("price: $5", r"\$\d").as_deref(), Some("$5"));
    assert_eq!(found("a{b", "a{b").as_deref(), Some("a{b"));
    assert_eq!(found("a]b-", "[]-]").as_deref(), Some("]"));
    assert_eq!(found("tab\there", r"\s").as_deref(), Some("\t"));
    assert_eq!(found("café au lait", "é.").as_deref(), Some("é "));
    assert_eq!(found("abab", "(ab)+$").as_deref(), Some("abab"));
    assert_eq!(found("ac", "a(b|)c").as_deref(), Some("ac"));
    assert_eq!(found("aaa", "(a*)*b"), None);
    assert_eq!(ev("match(null, 'a')"), Value::Null);
    assert_eq!(ev("match('A1', '\\\\d') == '1'"), Value::Bool(true));
}

#[test]
fn bad_patterns_are_errors_not_panics() {
    for p in [
        "(",
        ")",
        "[a",
        "a**",
        "*a",
        "+",
        "?",
        r"\",
        "[z-a]",
        "a{3,1}",
        "a{101}",
        "a{99999999999999}",
        "^*",
        "(a{100}){100}",
    ] {
        let src = format!("match('abc', '{}')", p.replace('\\', "\\\\"));
        assert_eq!(kind(&src), ErrorKind::Function, "{p}");
    }
    let long = "a".repeat(257);
    assert_eq!(kind(&format!("match('a', '{long}')")), ErrorKind::Function);
}

#[test]
fn match_is_bounded_by_the_step_budget() {
    // A pattern that backtracking engines take exponential time on runs in linear time here.
    let src = format!("match('{}', '(a|aa)*(a|aa)*b')", "a".repeat(40));
    assert_eq!(ev(&src), Value::Null);
    // A long text against a wide pattern runs out of steps instead of running on.
    let src = format!("match(repeat('a', 60000), '{}b')", "a?".repeat(100));
    assert_eq!(kind(&src), ErrorKind::Steps);
}
