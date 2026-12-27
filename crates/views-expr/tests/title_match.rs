// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `title` and `match`: the word rule title-casing follows, and the pattern language `match`
//! reads in one pass over the text, whatever the pattern.

use views_expr::{ErrorKind, Evaluator, Limits, Value, eval_str, evaluate, parse};

fn at(src: &str) -> Result<Value, String> {
    eval_str(src, &views_expr::Empty, Limits::default())
}

fn ev(src: &str) -> Value {
    at(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// `match(text, pattern)` with both given as plain text, escaped for the formula.
fn m(text: &str, pattern: &str) -> Result<bool, String> {
    let lit = |s: &str| format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"));
    at(&format!("match({}, {})", lit(text), lit(pattern))).map(|v| v == Value::Bool(true))
}

#[test]
fn title_raises_the_first_letter_of_each_word_and_lowers_the_rest() {
    assert_eq!(ev(r#"title("ada LOVELACE")"#), Value::str("Ada Lovelace"));
    assert_eq!(ev(r#"title("o'neil-smith")"#), Value::str("O'neil-Smith"));
    assert_eq!(
        ev(r#"title("  two   spaces ")"#),
        Value::str("  Two   Spaces ")
    );
    assert_eq!(ev(r#"title("élan ÉCOLE")"#), Value::str("Élan École"));
    assert_eq!(ev(r#"title("")"#), Value::str(""));
    assert_eq!(ev("title(42)"), Value::str("42"));
    // Null in, null out, as for upper and lower.
    assert_eq!(ev("title(null)"), ev("upper(null)"));
}

#[test]
fn title_keeps_combining_marks_and_emoji_with_their_word() {
    // e + combining acute, then a word after an emoji with a skin tone.
    assert_eq!(
        ev("title(\"e\u{301}cole \u{1F44D}\u{1F3FD}ok\")"),
        Value::str("E\u{301}cole \u{1F44D}\u{1F3FD}Ok")
    );
    assert_eq!(ev(r#"title("straße")"#), Value::str("Straße"));
}

#[test]
fn match_finds_a_pattern_anywhere_unless_tied_to_an_edge() {
    assert_eq!(m("order 1042", r"\d+"), Ok(true));
    assert_eq!(m("order", r"\d"), Ok(false));
    assert_eq!(m("AB-12", r"^[A-Z][A-Z]-\d+$"), Ok(true));
    assert_eq!(m("xAB-12", r"^[A-Z][A-Z]-\d+$"), Ok(false));
    assert_eq!(m("AB-12x", r"^[A-Z][A-Z]-\d+$"), Ok(false));
    assert_eq!(m("colour", "colou?r"), Ok(true));
    assert_eq!(m("color", "colou?r"), Ok(true));
    assert_eq!(m("a,b", "[^,]+,[^,]+"), Ok(true));
    assert_eq!(m("price $5", r"\$\d"), Ok(true));
    assert_eq!(m("end$", r"d\$$"), Ok(true));
    assert_eq!(m("a b", r"a\sb"), Ok(true));
    assert_eq!(m("snake_case9", r"^\w+$"), Ok(true));
    assert_eq!(m("", "a*"), Ok(true));
    assert_eq!(m("", "^$"), Ok(true));
    assert_eq!(m("x", "^$"), Ok(false));
    assert_eq!(m("é", "^.$"), Ok(true));
}

#[test]
fn an_empty_pattern_matches_any_text() {
    assert_eq!(m("anything", ""), Ok(true));
    assert_eq!(m("", ""), Ok(true));
}

#[test]
fn match_refuses_what_is_outside_the_pattern_language() {
    for bad in [
        "(ab)+", "a|b", "a{2}", "*a", "a**", "[a-", "[z-a]", "a\\", "a^b",
    ] {
        let e = parse(&format!("match('x', '{}')", bad.replace('\\', "\\\\"))).unwrap();
        let err = evaluate(&e, &views_expr::Empty, Limits::default()).unwrap_err();
        assert_eq!(err.kind, ErrorKind::Function, "{bad}");
        assert!(err.to_string().contains("match:"), "{bad}: {err}");
    }
    let long = "a".repeat(201);
    assert!(m("a", &long).is_err());
}

#[test]
fn a_pattern_that_would_blow_up_a_backtracking_reader_runs_in_one_pass() {
    // (a*)*b-like: many optional pieces against a long text with no b.
    let text = "a".repeat(5_000);
    let pattern = format!("{}b", "a*".repeat(60));
    let src = format!("match('{text}', '{pattern}')");
    let e = parse(&src).unwrap();
    let mut ev = Evaluator::new(&views_expr::Empty, Limits::default());
    assert_eq!(ev.eval(&e).unwrap(), Value::Bool(false));
    // One pass: about the text times the pattern, counted in the step budget.
    assert!(ev.steps() < 20_000, "{}", ev.steps());
}

#[test]
fn match_on_a_text_past_the_step_budget_stops_with_a_steps_error() {
    let mut limits = Limits::default();
    limits.max_steps = 100;
    let src = format!("match('{}', 'a*b')", "a".repeat(20_000));
    let e = parse(&src).unwrap();
    let err = evaluate(&e, &views_expr::Empty, limits).unwrap_err();
    assert_eq!(err.kind, ErrorKind::Steps);
}
