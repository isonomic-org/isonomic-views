// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The core of the language at its edges: number literals, names, index access, equality,
//! arithmetic, incomplete input and the limits that keep every formula pure and total.

use std::collections::BTreeMap;

use views_expr::{ErrorKind, EvalError, Evaluator, Limits, Value, deps, evaluate, parse};

fn scope() -> BTreeMap<String, Value> {
    let mut m = BTreeMap::new();
    for (k, v) in [
        (
            "local",
            serde_json::json!({"n": 2, "rows": [10, 20, 30], "m": {"0": "zero"}}),
        ),
        ("shared", serde_json::json!({"seats": 3})),
        ("data", serde_json::json!({"items": [{"name": "a"}]})),
        ("request", serde_json::json!({"loading": true})),
        ("row", serde_json::json!({"id": 7})),
        ("i", serde_json::json!(4)),
        ("event", serde_json::json!({"value": "typed"})),
    ] {
        m.insert(k.to_string(), Value::from_json(&v));
    }
    m
}

fn run(src: &str) -> Result<Value, EvalError> {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    evaluate(&e, &scope(), Limits::default())
}

fn ev(src: &str) -> Value {
    run(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(src: &str) -> String {
    ev(src).to_text()
}

fn kind(src: &str) -> Option<ErrorKind> {
    run(src).err().map(|e| e.kind)
}

fn steps(src: &str, limits: Limits) -> (Result<Value, EvalError>, u64) {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let s = scope();
    let mut ev = Evaluator::new(&s, limits);
    let r = ev.eval(&e);
    (r, ev.steps())
}

#[test]
fn number_literals() {
    assert_eq!(ev("0"), Value::Num(0.0));
    assert_eq!(ev("007"), Value::Num(7.0));
    assert_eq!(ev("12.5"), Value::Num(12.5));
    assert_eq!(text("1234567.891"), "1234567.891");
    assert_eq!(text("0.1 + 0.2"), "0.3");
    assert_eq!(text("-3.25"), "-3.25");
    // The largest double is a literal; one digit more is refused, never read as infinity.
    let max = format!("{}", f64::MAX);
    assert_eq!(ev(&max), Value::Num(f64::MAX));
    let e = parse(&"9".repeat(400)).expect_err("too large");
    assert_eq!(e.message, "number too large");
    assert!(!e.incomplete);
    // No exponent and no leading point: `1e5` and `.5` are not numbers.
    assert!(parse("1e5").is_err());
    assert!(parse(".5").is_err());
    // A point needs a digit after it, so `1.` is incomplete and `1.x` reads a field.
    assert!(parse("1.").is_err_and(|e| e.incomplete));
    assert_eq!(ev("1.x"), Value::Null);
}

#[test]
fn every_kind_of_name_resolves() {
    assert_eq!(ev("local.n"), Value::Num(2.0));
    assert_eq!(ev("shared.seats"), Value::Num(3.0));
    assert_eq!(text("data.items[0].name"), "a");
    assert_eq!(ev("request.loading"), Value::Bool(true));
    assert_eq!(ev("row.id + i"), Value::Num(11.0));
    assert_eq!(text("event.value"), "typed");
    assert_eq!(text("map([1, 2], (v, k) => v * 10 + k)"), "10, 21");
    // A missing field is missing data; a name no scope has is a fault of the formula.
    assert_eq!(ev("local.nothing.here"), Value::Null);
    assert_eq!(kind("nobody.here"), Some(ErrorKind::Name));
}

#[test]
fn a_lambda_parameter_hides_a_scope_name() {
    assert_eq!(text("map([1, 2], local => local + 1)"), "2, 3");
    assert_eq!(text("map([5], i => i)"), "5");
    // Outside the lambda the scope name is back.
    assert_eq!(text("map([5], i => i) + [i]"), "5, 4");
    // And a lambda parameter is no state the formula depends on.
    let e = parse("map(local.rows, local => local + shared.seats)").expect("parses");
    let d = deps(&e);
    assert!(d.iter().any(|p| p == "local.rows"), "{d:?}");
    assert!(d.iter().any(|p| p == "shared.seats"), "{d:?}");
}

#[test]
fn index_access() {
    assert_eq!(ev("local.rows[0]"), Value::Num(10.0));
    assert_eq!(ev("local.rows[2]"), Value::Num(30.0));
    assert_eq!(ev("local.rows[3]"), Value::Null);
    assert_eq!(ev("local.rows[-1]"), Value::Null);
    assert_eq!(ev("local.rows[0.5]"), Value::Null);
    assert_eq!(ev("local.rows[pow(10, 400)]"), Value::Null);
    assert_eq!(ev("local.rows[null]"), Value::Null);
    assert_eq!(ev("local.rows[1 + 1]"), Value::Num(30.0));
    assert_eq!(text("local.m['0']"), "zero");
    assert_eq!(ev("local.m[0]"), Value::Null);
    assert_eq!(ev("local['n']"), Value::Num(2.0));
    assert_eq!(ev("'abc'[0]"), Value::Null);
    assert_eq!(ev("null[0]"), Value::Null);
    assert_eq!(ev("local.rows['x']"), Value::Null);
}

#[test]
fn a_text_index_on_a_list_reads_where_the_path_writes() {
    // `set` and `bind` take the static path of the formula; reading must reach the same item.
    for src in ["local.rows['1']", "local.rows[1]"] {
        let e = parse(src).expect("parses");
        assert_eq!(
            e.as_path(),
            Some(vec!["local".into(), "rows".into(), "1".into()])
        );
        assert_eq!(ev(src), Value::Num(20.0), "{src}");
        let path = e.as_path().unwrap_or_default();
        assert_eq!(scope()["local"].at_path(&path[1..]), ev(src), "{src}");
    }
}

#[test]
fn equality_is_strict_and_by_content() {
    for (src, want) in [
        ("1 == 1", true),
        ("1 == '1'", false),
        ("null == false", false),
        ("0 == false", false),
        ("null == null", true),
        ("[] == []", true),
        ("{} == {}", true),
        ("[1, [2, 3]] == [1, [2, 3]]", true),
        ("[1, 2] == [2, 1]", false),
        ("{a: 1, b: 2} == {b: 2, a: 1}", true),
        ("{a: 1} == {a: 1, b: null}", false),
        ("pow(10, 400) == pow(10, 400)", true),
        ("pow(10, 400) * 0 == pow(10, 400) * 0", false),
        ("[pow(10, 400) * 0] == [pow(10, 400) * 0]", false),
        ("date(2026, 1, 1) == date('2026-01-01')", true),
        ("'é' == 'é'", true),
        ("1 != '1'", true),
        ("[1] != [1]", false),
    ] {
        assert_eq!(ev(src), Value::Bool(want), "{src}");
    }
}

#[test]
fn comparing_large_values_costs_a_step_per_item() {
    let limits = Limits::default();
    let (small, s) = steps("range(10) == range(10)", limits);
    assert_eq!(small, Ok(Value::Bool(true)));
    let (_, s2) = steps("range(20) == range(20)", limits);
    assert!(s2 >= s + 10, "{s} {s2}");
    // Equal values that each nearly fill the step budget cannot be compared for free.
    let tight = Limits {
        max_steps: 2_500,
        ..limits
    };
    let (r, _) = steps("range(1000) == range(1000)", tight);
    assert_eq!(r.map_err(|e| e.kind), Err(ErrorKind::Steps));
    // A difference in length is found at once.
    let (r, _) = steps("range(1000) == range(999)", tight);
    assert_eq!(r, Ok(Value::Bool(false)));
}

#[test]
fn arithmetic() {
    for (src, want) in [
        ("1 + 2 * 3", 7.0),
        ("(1 + 2) * 3", 9.0),
        ("10 - 4 - 3", 3.0),
        ("12 / 4 / 3", 1.0),
        ("7 % 3", 1.0),
        ("-7 % 3", -1.0),
        ("7.5 % 2", 1.5),
        ("--2", 2.0),
        ("1 - -1", 2.0),
        ("2 * -3", -6.0),
    ] {
        assert_eq!(ev(src), Value::Num(want), "{src}");
    }
    assert_eq!(text("'a' + 1"), "a1");
    assert_eq!(text("1 + 'a'"), "1a");
    assert_eq!(text("[1] + [2]"), "1, 2");
    assert_eq!(ev("null + 1"), Value::Null);
    assert_eq!(ev("1 * null"), Value::Null);
    assert_eq!(kind("1 / 0"), Some(ErrorKind::Math));
    assert_eq!(kind("0 / 0"), Some(ErrorKind::Math));
    assert_eq!(kind("5 % 0"), Some(ErrorKind::Math));
    assert_eq!(text("pow(10, 400) - 1"), "∞");
    assert_eq!(text("-pow(10, 400) * 2"), "-∞");
    assert!(
        ev("pow(10, 400) - pow(10, 400)")
            .as_num()
            .is_some_and(f64::is_nan)
    );
    assert_eq!(kind("true + 1"), Some(ErrorKind::Type));
    assert_eq!(kind("{} * 2"), Some(ErrorKind::Type));
    assert_eq!(ev("date(2026, 1, 1) + pow(10, 400)"), Value::Null);
    assert_eq!(ev("date(2026, 1, 1) - 9000000000000000000"), Value::Null);
    assert_eq!(ev("date(2026, 3, 1) - date(2026, 2, 1)"), Value::Num(28.0));
}

#[test]
fn input_that_ended_early_is_incomplete() {
    for src in [
        "",
        "a +",
        "a.",
        "f(",
        "f(1,",
        "[1, 2",
        "{a: 1",
        "{a:",
        "'abc",
        "(1 + 2",
        "a ?",
        "a ? b :",
        "!",
        "a =",
        "a &",
        "a |",
        "a ==",
        "a !",
        "map(xs, (v, i)",
        "map(xs, (v, i",
        "map(xs, (",
        "map(xs, () =>",
        "map(xs, v =>",
    ] {
        let e = parse(src).expect_err(src);
        assert!(e.incomplete, "{src:?}: {e}");
    }
}

#[test]
fn every_prefix_of_a_valid_formula_is_incomplete_or_valid() {
    for src in [
        "a == b && c != d || !e",
        "map(xs, (v, i) => v + i)",
        "sortBy(local.rows, r => -r, true)",
        "{a: [1, 2.5], 'b': f(x)} ?? null",
        "c ? 'yes' : \"no\"",
    ] {
        for end in 0..src.len() {
            let cut = &src[..end];
            if let Err(e) = parse(cut) {
                assert!(e.incomplete, "{cut:?}: {e}");
            }
        }
    }
}

#[test]
fn a_finished_formula_with_a_fault_is_not_incomplete() {
    for src in [
        "a b",
        "1 2",
        "a = b",
        "a & b",
        "(a, b) + 1",
        "f(1))",
        "#",
        "a ]",
    ] {
        let e = parse(src).expect_err(src);
        assert!(!e.incomplete, "{src:?}: {e}");
    }
    // `(a)` is a value in brackets, not the start of a lambda.
    assert_eq!(ev("(local.n)"), Value::Num(2.0));
}

#[test]
fn every_formula_is_pure_and_bounded() {
    // The same formula on the same scope gives the same value every time.
    let src = "map(range(50), i => text(i * 3) + local.rows[i % 3])";
    let first = ev(src);
    for _ in 0..5 {
        assert_eq!(ev(src), first);
    }
    // No function changes the scope it reads.
    let before = scope();
    let _ = ev("merge(local, {n: 99})");
    assert_eq!(scope(), before);
    assert_eq!(ev("local.n"), Value::Num(2.0));
    // Work that does not end in time is a step error, never a hang.
    let (r, n) = steps(
        "map(range(1000), i => sum(map(range(1000), j => i * j)))",
        Limits::default(),
    );
    assert_eq!(r.map_err(|e| e.kind), Err(ErrorKind::Steps));
    assert!(n <= Limits::default().max_steps + 1_000, "{n}");
    // Huge counts and deep nesting are errors or null, never a panic or an overflow.
    assert_eq!(ev("addMonths(date(2026, 1, 1), pow(10, 400))"), Value::Null);
    assert_eq!(ev("addDays(date(2026, 1, 1), -pow(10, 400))"), Value::Null);
    assert!(parse(&format!("{}1", "1 + ".repeat(5_000))).is_err());
    assert!(parse(&format!("{}1{}", "(".repeat(500), ")".repeat(500))).is_err());
    // There is no clock without `$clock`: time is an input, not a side channel.
    assert_eq!(ev("today()"), Value::Null);
    assert_eq!(ev("now()"), Value::Null);
}
