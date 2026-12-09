// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Standard functions at their edges: null, NaN, infinity, wrong types and huge inputs for
//! round, floor, ceil, sqrt, clamp, startsWith, text, sortBy, reverse, merge and coalesce.

use std::collections::BTreeMap;

use views_expr::{ErrorKind, EvalError, Evaluator, Limits, Value, evaluate, parse};

fn scope() -> BTreeMap<String, Value> {
    let mut m = BTreeMap::new();
    m.insert(
        "shared".to_string(),
        Value::from_json(&serde_json::json!({"x": -4.5, "missing": null, "rec": {"a": 1}})),
    );
    m
}

fn run(src: &str) -> Result<Value, EvalError> {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    evaluate(&e, &scope(), Limits::default())
}

fn ev(src: &str) -> Value {
    run(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn num(src: &str) -> f64 {
    ev(src)
        .as_num()
        .unwrap_or_else(|| panic!("{src}: not a number"))
}

fn text(src: &str) -> String {
    ev(src).to_text()
}

fn kind(src: &str) -> Option<ErrorKind> {
    run(src).err().map(|e| e.kind)
}

fn steps(src: &str) -> (Result<Value, EvalError>, u64) {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let s = scope();
    let mut ev = Evaluator::new(&s, Limits::default());
    let r = ev.eval(&e);
    (r, ev.steps())
}

/// No zero with a sign reaches JSON.
fn unsigned_zero(src: &str) {
    let v = ev(src);
    assert_eq!(v, Value::Num(0.0), "{src}");
    assert!(v.as_num().is_some_and(|n| n.is_sign_positive()), "{src}");
    assert_eq!(v.to_json().to_string(), "0.0", "{src}");
}

const INF: &str = "pow(10, 400)";
const NAN: &str = "(pow(10, 400) * 0)";

#[test]
fn round() {
    assert_eq!(num("round(2.567, 2)"), 2.57);
    assert_eq!(num("round(2.5)"), 3.0);
    assert_eq!(num("round(-2.5)"), -3.0);
    assert_eq!(num("round(0.5)"), 1.0);
    assert_eq!(num("round(1.005, 2)"), 1.01);
    assert_eq!(num("round(7)"), 7.0);
    assert_eq!(num("round(2.4, 0.9)"), 2.0);
    assert_eq!(num("round(1.23456789, 99)"), 1.2345678900_f64);
    assert_eq!(num("round(1.5, -3)"), 2.0);
    assert_eq!(num("round(shared.x)"), -5.0);
    unsigned_zero("round(-0.4)");
    unsigned_zero("round(-0.001, 2)");
    assert_eq!(ev("round(null)"), Value::Null);
    assert_eq!(ev("round(shared.missing, 2)"), Value::Null);
    assert_eq!(num(&format!("round({INF})")), f64::INFINITY);
    assert!(num(&format!("round({NAN})")).is_nan());
    assert_eq!(num("round(pow(10, 300), 2)"), 1e300);
    assert_eq!(kind("round('2.5')"), Some(ErrorKind::Type));
    assert_eq!(kind("round([1])"), Some(ErrorKind::Type));
    assert_eq!(kind("round(1, 2, 3)"), Some(ErrorKind::Function));
    assert!(steps("round(1.23456789, 10)").1 <= 4);
}

#[test]
fn floor_and_ceil() {
    assert_eq!(num("floor(2.9)"), 2.0);
    assert_eq!(num("floor(-2.1)"), -3.0);
    assert_eq!(num("floor(4)"), 4.0);
    assert_eq!(num("ceil(2.1)"), 3.0);
    assert_eq!(num("ceil(-2.9)"), -2.0);
    assert_eq!(num("ceil(4)"), 4.0);
    unsigned_zero("ceil(-0.5)");
    unsigned_zero("floor(-0)");
    unsigned_zero("ceil(-0.0001)");
    for f in ["floor", "ceil"] {
        assert_eq!(ev(&format!("{f}(null)")), Value::Null, "{f}");
        assert_eq!(num(&format!("{f}({INF})")), f64::INFINITY, "{f}");
        assert_eq!(num(&format!("{f}(-{INF})")), f64::NEG_INFINITY, "{f}");
        assert!(num(&format!("{f}({NAN})")).is_nan(), "{f}");
        assert_eq!(num(&format!("{f}(pow(10, 300))")), 1e300, "{f}");
        assert_eq!(kind(&format!("{f}('2')")), Some(ErrorKind::Type), "{f}");
        assert_eq!(kind(&format!("{f}(true)")), Some(ErrorKind::Type), "{f}");
        assert_eq!(
            kind(&format!("{f}(1, 2)")),
            Some(ErrorKind::Function),
            "{f}"
        );
    }
    // floor(-x) is -ceil(x) across a spread of values.
    for i in -50..50 {
        let x = f64::from(i) * 0.37;
        assert_eq!(
            num(&format!("floor({x})")),
            -num(&format!("ceil({})", -x)),
            "{x}"
        );
    }
}

#[test]
fn sqrt() {
    assert_eq!(num("sqrt(16)"), 4.0);
    assert_eq!(num("sqrt(2)"), std::f64::consts::SQRT_2);
    assert_eq!(num("sqrt(985.25)"), 31.388692231439016);
    assert_eq!(num("sqrt(0)"), 0.0);
    assert_eq!(num(&format!("sqrt({INF})")), f64::INFINITY);
    assert_eq!(num("sqrt(pow(10, 300))"), 1e150);
    // A negative number has no root: NaN, which shows as `NaN` and is false as a condition.
    assert!(num("sqrt(-1)").is_nan());
    assert_eq!(text("sqrt(-1)"), "NaN");
    assert_eq!(ev("sqrt(-1) ? 1 : 2"), Value::Num(2.0));
    assert_eq!(ev("sqrt(null)"), Value::Null);
    assert_eq!(kind("sqrt('4')"), Some(ErrorKind::Type));
    assert!(steps("sqrt(2)").1 <= 4);
}

#[test]
fn clamp() {
    assert_eq!(num("clamp(15, 0, 10)"), 10.0);
    assert_eq!(num("clamp(-5, 0, 10)"), 0.0);
    assert_eq!(num("clamp(5, 0, 10)"), 5.0);
    assert_eq!(num("clamp(5, 5, 5)"), 5.0);
    // A reversed range: lo wins, whatever x is.
    assert_eq!(num("clamp(5, 10, 0)"), 10.0);
    assert_eq!(num("clamp(-5, 10, 0)"), 10.0);
    assert_eq!(num("clamp(50, 10, 0)"), 10.0);
    // NaN stays NaN; a NaN bound holds nothing; infinite bounds are bounds.
    assert!(num(&format!("clamp({NAN}, 0, 10)")).is_nan());
    assert_eq!(num(&format!("clamp(15, {NAN}, 10)")), 10.0);
    assert_eq!(num(&format!("clamp(-15, 0, {NAN})")), 0.0);
    assert_eq!(num(&format!("clamp({INF}, 0, 10)")), 10.0);
    assert_eq!(num(&format!("clamp(5, -{INF}, {INF})")), 5.0);
    assert_eq!(ev("clamp(null, 0, 10)"), Value::Null);
    assert_eq!(kind("clamp(5, null, 10)"), Some(ErrorKind::Type));
    assert_eq!(kind("clamp(5, 0, '10')"), Some(ErrorKind::Type));
    assert_eq!(kind("clamp(5, 0)"), Some(ErrorKind::Function));
    for i in -20..20 {
        let r = num(&format!("clamp({i}, -7, 9)"));
        assert!((-7.0..=9.0).contains(&r), "{i}");
        assert_eq!(num(&format!("clamp({r}, -7, 9)")), r, "{i}");
    }
}

#[test]
fn starts_with() {
    assert_eq!(ev("startsWith('hello', 'he')"), Value::Bool(true));
    assert_eq!(ev("startsWith('hello', 'He')"), Value::Bool(false));
    assert_eq!(ev("startsWith('hello', '')"), Value::Bool(true));
    assert_eq!(ev("startsWith('', '')"), Value::Bool(true));
    assert_eq!(ev("startsWith('he', 'hello')"), Value::Bool(false));
    assert_eq!(ev("startsWith('élan', 'é')"), Value::Bool(true));
    assert_eq!(ev("startsWith('😀x', '😀')"), Value::Bool(true));
    assert_eq!(ev("startsWith(12345, 12)"), Value::Bool(true));
    assert_eq!(ev("startsWith('abc', null)"), Value::Bool(true));
    assert_eq!(ev("startsWith(null, 'a')"), Value::Null);
    assert_eq!(kind("startsWith('a')"), Some(ErrorKind::Function));
    let long = "startsWith(repeat('a', 60000), repeat('a', 60000))";
    assert_eq!(ev(long), Value::Bool(true));
}

#[test]
fn text_of_any_value() {
    assert_eq!(text("text(null)"), "");
    assert_eq!(text("text(12.5)"), "12.5");
    assert_eq!(text("text(0.1 + 0.2)"), "0.3");
    assert_eq!(text("text(1234567.891)"), "1234567.891");
    assert_eq!(text("text(-0.5 * 0)"), "0");
    assert_eq!(
        text("text(1000000 * 1000000 * 1000000000)"),
        "1000000000000000000000"
    );
    assert_eq!(text(&format!("text({INF})")), "∞");
    assert_eq!(text(&format!("text({NAN})")), "NaN");
    assert_eq!(text("text(true)"), "true");
    assert_eq!(text("text([1, 2])"), "1, 2");
    assert_eq!(text("text([])"), "");
    assert_eq!(text("text(date(2026, 3, 1))"), "2026-03-01");
    assert_eq!(text("text({a: 1})"), "{\"a\":1.0}");
    assert_eq!(text("'n=' + text(null)"), "n=");
    assert_eq!(
        run("text(map(range(1000), i => repeat('x', 70)))").map_err(|e| e.kind),
        Err(ErrorKind::Size)
    );
    assert_eq!(kind("text(1, 2)"), Some(ErrorKind::Function));
}

#[test]
fn sort_by() {
    assert_eq!(text("sortBy([3, 1, 2], x => x)"), "1, 2, 3");
    assert_eq!(text("sortBy([3, 1, 2], x => x, true)"), "3, 2, 1");
    assert_eq!(text("sortBy(['b', 'a', 'B'], x => x)"), "B, a, b");
    assert_eq!(text("sortBy(null, x => x)"), "");
    assert_eq!(text("sortBy([], x => x)"), "");
    // Equal keys keep their order, also descending.
    let src =
        "map(sortBy([{k: 1, n: 'a'}, {k: 0, n: 'b'}, {k: 1, n: 'c'}], r => r.k, DESC), r => r.n)";
    assert_eq!(text(&src.replace("DESC", "false")), "b, a, c");
    assert_eq!(text(&src.replace("DESC", "true")), "a, c, b");
    // Null and NaN keys come last either way.
    let mixed = format!("sortBy([2, null, 1, {NAN}], x => x, DESC)");
    assert_eq!(text(&mixed.replace("DESC", "false")), "1, 2, , NaN");
    assert_eq!(text(&mixed.replace("DESC", "true")), "2, 1, , NaN");
    // Kinds sort numbers, then text, dates and booleans, and never fail.
    assert_eq!(
        text("sortBy([true, 'a', 2, date(2026, 1, 1)], x => x)"),
        "2, a, 2026-01-01, true"
    );
    let keys = [
        "1", "'a'", "null", NAN, "true", "x", "40 - x", "[x]", "{a: x}",
    ];
    for (n, a) in keys.iter().enumerate() {
        for b in keys {
            let src = format!("len(sortBy(range({}), x => x % 3 == 0 ? {a} : {b}))", n + 5);
            assert_eq!(ev(&src), Value::Num((n + 5) as f64), "{src}");
        }
    }
    assert_eq!(kind("sortBy('abc', x => x)"), Some(ErrorKind::Type));
    assert_eq!(
        run("sortBy(range(1000), x => sum(range(100)))").map_err(|e| e.kind),
        Err(ErrorKind::Steps)
    );
}

#[test]
fn reverse() {
    assert_eq!(text("reverse([1, 2, 3])"), "3, 2, 1");
    assert_eq!(text("reverse([])"), "");
    assert_eq!(ev("reverse(null)"), Value::Null);
    assert_eq!(
        ev("reverse(reverse(range(50))) == range(50)"),
        Value::Bool(true)
    );
    assert_eq!(kind("reverse('abc')"), Some(ErrorKind::Type));
    assert_eq!(kind("reverse({a: 1})"), Some(ErrorKind::Type));
    assert_eq!(kind("reverse(5)"), Some(ErrorKind::Type));
    assert_eq!(ev("len(reverse(range(1000)))"), Value::Num(1000.0));
}

#[test]
fn merge() {
    assert_eq!(text("keys(merge({a: 1}, {b: 2}))"), "a, b");
    assert_eq!(ev("merge({a: 1, b: 1}, {b: 2}).b"), Value::Num(2.0));
    // Shallow: a nested record in the second replaces the one in the first.
    assert_eq!(ev("merge({n: {x: 1, y: 2}}, {n: {x: 3}}).n.y"), Value::Null);
    assert_eq!(ev("merge({a: 1}, {a: null}).a"), Value::Null);
    assert_eq!(ev("len(merge({}, {}))"), Value::Num(0.0));
    assert_eq!(ev("merge(shared.rec, {b: 2}).a"), Value::Num(1.0));
    assert_eq!(ev("merge(null, {a: 1})"), Value::Null);
    assert_eq!(kind("merge({a: 1}, null)"), Some(ErrorKind::Type));
    let wrong = run("merge(5, {a: 1})").expect_err("first is wrong");
    assert!(wrong.message.contains("number"), "{}", wrong.message);
    let wrong = run("merge({a: 1}, 'x')").expect_err("second is wrong");
    assert!(wrong.message.contains("text"), "{}", wrong.message);
    assert_eq!(
        kind("merge({a: 1}, {b: 2}, {c: 3})"),
        Some(ErrorKind::Function)
    );
}

#[test]
fn coalesce() {
    assert_eq!(text("coalesce(null, 'b')"), "b");
    assert_eq!(ev("coalesce(0, 5)"), Value::Num(0.0));
    assert_eq!(ev("coalesce('', 'x')"), Value::str(""));
    assert_eq!(ev("coalesce(false, true)"), Value::Bool(false));
    assert_eq!(ev("coalesce(null, null)"), Value::Null);
    assert_eq!(ev("coalesce()"), Value::Null);
    assert_eq!(ev("coalesce(shared.missing, shared.x)"), Value::Num(-4.5));
    assert!(num(&format!("coalesce({NAN}, 1)")).is_nan());
    // Arguments after the first value are not evaluated: no error, no cost.
    assert_eq!(ev("coalesce(1, 1 / 0)"), Value::Num(1.0));
    let heavy = "sum(map(range(1000), i => i))";
    let (r, n) = steps(&format!("coalesce(1, {heavy})"));
    assert_eq!(r, Ok(Value::Num(1.0)));
    assert!(n < 10, "{n}");
    // An error before the first value still fails the call.
    assert_eq!(kind("coalesce(null, 1 / 0, 2)"), Some(ErrorKind::Math));
    let many = format!("coalesce({}7)", "null, ".repeat(60));
    assert_eq!(ev(&many), Value::Num(7.0));
}
