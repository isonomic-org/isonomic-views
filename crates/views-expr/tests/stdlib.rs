// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Standard functions at their edges: argument counts and types, missing input, list and text
//! bounds, and aggregates of nothing.

use std::collections::BTreeMap;

use views_expr::{Empty, ErrorKind, FUNCTIONS, Limits, Value, evaluate, parse};

fn scope() -> BTreeMap<String, Value> {
    let mut m = BTreeMap::new();
    m.insert(
        "a".to_string(),
        Value::from_json(&serde_json::json!({"x": 1, "y": 2})),
    );
    m.insert(
        "xs".to_string(),
        Value::from_json(&serde_json::json!([3, 1, 2])),
    );
    m
}

fn run(src: &str) -> Result<Value, ErrorKind> {
    let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    evaluate(&e, &scope(), Limits::default()).map_err(|e| e.kind)
}

fn ev(src: &str) -> Value {
    run(src).unwrap_or_else(|k| panic!("{src}: {k:?}"))
}

fn text(src: &str) -> String {
    ev(src).to_text()
}

fn kind(src: &str) -> ErrorKind {
    match run(src) {
        Err(k) => k,
        Ok(v) => panic!("{src}: expected an error, got {v:?}"),
    }
}

#[test]
fn the_table_and_the_calls_agree() {
    let argument_lists = [
        "",
        "1",
        "'a'",
        "[1]",
        "{a: 1}",
        "1, 2",
        "'a', 'b'",
        "[1], x => x",
        "[1], 0",
        "{a: 1}, {b: 2}",
        "'2026-01-01'",
        "'2026-01-01', 1",
        "1, 2, 3",
        "'a', 'b', 'c'",
        "'2026-01-01', '2026-01-02'",
    ];
    let mut names: Vec<&str> = Vec::new();
    for (name, signature, about) in FUNCTIONS {
        assert!(!names.contains(name), "{name} is listed twice");
        names.push(name);
        assert!(signature.starts_with(&format!("{name}(")), "{signature}");
        assert!(!about.is_empty(), "{name}");
        // Some argument list is accepted, and none is answered with "unknown function".
        let mut accepted = false;
        for args in argument_lists {
            let e = parse(&format!("{name}({args})")).unwrap();
            match evaluate(&e, &Empty, Limits::default()) {
                Ok(_) => accepted = true,
                Err(e) => assert!(!e.message.contains("unknown"), "{name}: {e}"),
            }
        }
        // `random` and `randomInt` draw from the scope, and this one gives nothing to draw.
        let draws = matches!(*name, "random" | "randomInt");
        assert!(accepted || draws, "{name} accepted no argument list");
    }
    // A name that differs only in case is not a function.
    assert_eq!(kind("Abs(1)"), ErrorKind::Function);
    assert_eq!(kind("sortby([1], x => x)"), ErrorKind::Function);
}

#[test]
fn wrong_argument_counts_are_function_errors() {
    for src in [
        "abs()",
        "abs(1, 2)",
        "round()",
        "round(1, 2, 3)",
        "pow(2)",
        "clamp(1, 2)",
        "clamp(1, 2, 3, 4)",
        "min()",
        "sum()",
        "len()",
        "len('a', 'b')",
        "upper('a', 1)",
        "contains('a')",
        "replace('a', 'b')",
        "split('a')",
        "split('a', 'b', 'c')",
        "join()",
        "join([1], ',', 3)",
        "plural(1)",
        "plural(1, 'a', 'b', 'c')",
        "slice([1])",
        "slice([1], 0, 1, 2)",
        "range()",
        "range(1, 2, 3)",
        "unique()",
        "unique([1], [2])",
        "merge({a: 1})",
        "merge({a: 1}, {b: 2}, {c: 3})",
        "keys()",
        "first()",
        "reverse([1], 2)",
        "date()",
        "date(2026, 1, 2, 3)",
        "addDays('2026-01-01')",
        "daysBetween('2026-01-01')",
        "if(true, 1)",
        "if(true, 1, 2, 3)",
        "today(1)",
        "now(1)",
        "num()",
        "repeat('a')",
        "indexOf('a')",
        "padEnd('a', 1, 'b', 'c')",
        "map([1])",
        "map([1], x => x, 1, 2)",
        "filter()",
    ] {
        assert_eq!(kind(src), ErrorKind::Function, "{src}");
    }
    // The widest call that min and max take, and one more.
    let wide = |n: usize| vec!["1"; n].join(", ");
    assert_eq!(text(&format!("max({})", wide(64))), "1");
    assert_eq!(kind(&format!("max({})", wide(65))), ErrorKind::Function);
    // A function is not a value, and a value is not a function.
    assert_eq!(kind("map([1], 5)"), ErrorKind::Function);
    assert_eq!(kind("len(x => x)"), ErrorKind::Function);
}

#[test]
fn wrong_argument_types_are_type_errors() {
    for src in [
        "abs('a')",
        "floor([1])",
        "sqrt(true)",
        "round('1.5')",
        "pow(2, 'a')",
        "pow(2, null)",
        "clamp(1, 'a', 3)",
        "len(5)",
        "len(true)",
        "sum(5)",
        "min('abc')",
        "min(1, 'a')",
        "max([1, 'a'])",
        "join('abc')",
        "join(5, ',')",
        "reverse('abc')",
        "first('abc')",
        "last(5)",
        "slice(5, 0)",
        "slice([1], 'a')",
        "slice([1], null)",
        "range('a')",
        "range(1, null)",
        "unique('abc')",
        "keys([1])",
        "values('a')",
        "merge({a: 1}, 5)",
        "merge({a: 1}, null)",
        "merge([1], [2])",
        "year(5)",
        "year('not a date')",
        "addDays(5, 1)",
        "addDays('2026-01-01', 'a')",
        "number('a')",
        "compact([1])",
        "duration('a')",
        "repeat('a', 'b')",
        "padStart('a', 'b')",
        "map(5, x => x)",
        "filter('abc', x => x)",
        "sortBy({a: 1}, x => x)",
    ] {
        assert_eq!(kind(src), ErrorKind::Type, "{src}");
    }
}

#[test]
fn missing_input_gives_a_missing_result() {
    for src in [
        "abs(null)",
        "round(null, 2)",
        "clamp(null, 0, 1)",
        "upper(null)",
        "trim(null)",
        "contains(null, 'a')",
        "replace(null, 'a', 'b')",
        "split(null, ',')",
        "reverse(null)",
        "first(null)",
        "slice(null, 0, 1)",
        "range(null)",
        "unique(null)",
        "keys(null)",
        "values(null)",
        "merge(null, {a: 1})",
        "year(null)",
        "addDays(null, 1)",
        "duration(null)",
        "num(null)",
        "date(null)",
        "repeat(null, 3)",
        "find(null, x => x)",
        "avg(null)",
        "min(null)",
        "max(null, x => x)",
    ] {
        assert_eq!(ev(src), Value::Null, "{src}");
    }
    // The ones that have an answer for nothing.
    assert_eq!(ev("len(null)"), Value::Num(0.0));
    assert_eq!(ev("count(null)"), Value::Num(0.0));
    assert_eq!(ev("count(null, x => x)"), Value::Num(0.0));
    assert_eq!(text("sum(null)"), "0");
    assert_eq!(ev("join(null)"), Value::str(""));
    assert_eq!(ev("text(null)"), Value::str(""));
    assert_eq!(ev("coalesce(null, null, 3, 4)"), Value::Num(3.0));
    assert_eq!(ev("coalesce(null)"), Value::Null);
    assert_eq!(ev("coalesce()"), Value::Null);
    // A missing count is a dash with the `other` form, as the number formats write it.
    assert_eq!(text("plural(null, 'seat', 'seats')"), "\u{2014} seats");
    assert_eq!(
        text("plural(null, {one: '# seat', other: '# seats', '=0': 'no seats'})"),
        "\u{2014} seats"
    );
    // A format shows a missing number as a dash.
    assert_eq!(text("currency(null)"), "\u{2014}");
    assert_eq!(text("compact(null)"), "\u{2014}");
    assert_eq!(text("formatDate(null)"), "\u{2014}");
    assert_eq!(text("formatTime(null)"), "\u{2014}");
    assert_eq!(text("formatDateTime(null)"), "\u{2014}");
    assert_eq!(ev("map(null, x => x)"), Value::list(vec![]));
    assert_eq!(ev("filter(null, x => x)"), Value::list(vec![]));
    assert_eq!(ev("sortBy(null, x => x)"), Value::list(vec![]));
    assert_eq!(ev("any(null, x => x)"), Value::Bool(false));
    assert_eq!(ev("all(null, x => x)"), Value::Bool(true));
}

#[test]
fn aggregates_of_nothing() {
    assert_eq!(ev("count([])"), Value::Num(0.0));
    assert_eq!(text("sum([])"), "0");
    assert_eq!(ev("sum([]) == 0"), Value::Bool(true));
    for src in [
        "avg([])",
        "min([])",
        "max([])",
        "avg([], x => x)",
        "min([], x => x)",
        "max([], x => x)",
        "find([], x => true)",
        "first([])",
        "last([])",
    ] {
        assert_eq!(ev(src), Value::Null, "{src}");
    }
    assert_eq!(ev("count([], x => true)"), Value::Num(0.0));
    assert_eq!(text("sum([], x => x)"), "0");
    assert_eq!(ev("any([], x => true)"), Value::Bool(false));
    assert_eq!(ev("all([], x => false)"), Value::Bool(true));
    for src in [
        "map([], x => x)",
        "filter([], x => true)",
        "sortBy([], x => x)",
        "reverse([])",
        "unique([])",
        "keys({})",
        "values({})",
        "range(0)",
        "slice([], 0, 5)",
        "split('', '')",
    ] {
        assert_eq!(ev(src), Value::list(vec![]), "{src}");
    }
    assert_eq!(ev("join([])"), Value::str(""));
    assert_eq!(ev("join([], '-')"), Value::str(""));
    // Missing and non-numeric items do not count towards a mean, a total or an extreme.
    assert_eq!(ev("avg([null])"), Value::Null);
    assert_eq!(ev("avg(['a'])"), Value::Null);
    assert_eq!(text("avg([2, null, 4])"), "3");
    assert_eq!(text("sum([1, null, 'a', 2])"), "3");
    assert_eq!(text("min([null, 7, 2, null])"), "2");
    assert_eq!(ev("max([null, null])"), Value::Null);
    assert_eq!(text("count([null, null])"), "2");
    assert_eq!(text("max(['b', 'a', 'c']) + min(['b', 'a', 'c'])"), "ca");
}

#[test]
fn slices_stay_inside_their_source() {
    assert_eq!(text("slice([1, 2, 3], 0)"), "1, 2, 3");
    assert_eq!(text("slice([1, 2, 3], -5)"), "1, 2, 3");
    assert_eq!(text("slice([1, 2, 3], 3)"), "");
    assert_eq!(text("slice([1, 2, 3], 99)"), "");
    assert_eq!(text("slice([1, 2, 3], 2, 1)"), "");
    assert_eq!(text("slice([1, 2, 3], 0, -1)"), "1, 2");
    assert_eq!(text("slice([1, 2, 3], 1, 99)"), "2, 3");
    assert_eq!(text("slice([1, 2, 3], 1, 2)"), "2");
    assert_eq!(text("slice([1, 2, 3], 1, 1)"), "");
    assert_eq!(text("slice('héllo wörld', 1, 3)"), "él");
    assert_eq!(text("slice('héllo', 4, 99)"), "o");
    assert_eq!(text("slice('héllo', 5)"), "");
    assert_eq!(text("slice('héllo', 99, 100)"), "");
    assert_eq!(text("slice('', 0, 1)"), "");
    // Positions past every integer, and positions that are not numbers at all.
    let huge = "100000000000000000000 * 100000000000000000000";
    assert_eq!(text(&format!("slice([1, 2, 3], 1, {huge})")), "2, 3");
    assert_eq!(text(&format!("slice([1, 2, 3], {huge})")), "");
    assert_eq!(text(&format!("slice('abc', {huge}, {huge})")), "");
    assert_eq!(text(&format!("slice('abc', 0 - {huge}, {huge})")), "abc");
    assert_eq!(text("slice([1, 2, 3], sqrt(-1), sqrt(-1))"), "");
    assert_eq!(text("slice('abc', pow(0, -1))"), "");
    // The source is left as it was.
    assert_eq!(text("join(slice(xs, 1), '') + join(xs, '')"), "12312");
}

#[test]
fn ranges_are_bounded() {
    assert_eq!(text("range(3)"), "0, 1, 2");
    assert_eq!(text("range(2, 5)"), "2, 3, 4");
    assert_eq!(text("range(-2, 1)"), "-2, -1, 0");
    for src in [
        "range(0)",
        "range(-5)",
        "range(5, 2)",
        "range(3, 3)",
        "range(sqrt(-1))",
        "range(1, sqrt(-1))",
        "range(pow(0, -1), pow(0, -1))",
    ] {
        assert_eq!(ev(src), Value::list(vec![]), "{src}");
    }
    assert_eq!(text("len(range(1000))"), "1000");
    assert_eq!(text("last(range(1000))"), "999");
    for src in [
        "range(1001)",
        "range(-1, 1000)",
        "range(pow(0, -1))",
        "range(0 - pow(0, -1), 0)",
        "range(0 - pow(10, 308), pow(10, 308))",
        "range(1000000000000000000000000)",
    ] {
        assert_eq!(kind(src), ErrorKind::Size, "{src}");
    }
    // The limit is the caller's, not a constant.
    let e = parse("range(4)").unwrap();
    let tight = Limits::default().with_max_list(3);
    assert_eq!(
        evaluate(&e, &Empty, tight).unwrap_err().kind,
        ErrorKind::Size
    );
    // A range is charged for its length.
    let few = Limits::default().with_max_steps(100);
    let e = parse("range(500)").unwrap();
    assert_eq!(
        evaluate(&e, &Empty, few).unwrap_err().kind,
        ErrorKind::Steps
    );
}

#[test]
fn split_and_join_round_trip_and_stop_at_the_limits() {
    for (s, sep) in [
        ("a,b,c", ","),
        ("a,b,", ","),
        (",", ","),
        ("", ","),
        ("a--b----c", "--"),
        ("héllo wörld", " "),
        ("no separator here", "|"),
        ("aaa", "a"),
    ] {
        let src = format!("join(split('{s}', '{sep}'), '{sep}')");
        assert_eq!(text(&src), s, "{src}");
    }
    assert_eq!(text("len(split('a,b,', ','))"), "3");
    assert_eq!(text("len(split('', ','))"), "1");
    assert_eq!(text("len(split('héllo', ''))"), "5");
    assert_eq!(text("join(split('héllo', ''), '')"), "héllo");
    assert_eq!(text("join(split(12345, 3), '+')"), "12+45");
    assert_eq!(text("join([1, 2, 3])"), "1, 2, 3");
    assert_eq!(text("join([1, 2, 3], '')"), "123");
    assert_eq!(text("join([1, null, 'a', true], '-')"), "1--a-true");
    assert_eq!(text("join(['only'], ', ')"), "only");
    // One part under the list limit, at it, and over it.
    assert_eq!(text("len(split(repeat('a,', 999), ','))"), "1000");
    assert_eq!(kind("split(repeat('a,', 1000), ',')"), ErrorKind::Size);
    assert_eq!(text("len(split(repeat('a', 1000), ''))"), "1000");
    assert_eq!(kind("split(repeat('a', 1001), '')"), ErrorKind::Size);
    // 1000 numbers of one to three digits are 2890 bytes; then a joined text at the text
    // limit, and one with separators that take it past the limit.
    assert_eq!(text("len(join(range(1000), ''))"), "2890");
    let limit = Limits::default().max_text;
    let fits = format!(
        "len(join(map(range(16), i => repeat('a', {})), ''))",
        limit / 16
    );
    assert_eq!(text(&fits), limit.to_string());
    let over = format!(
        "join(map(range(16), i => repeat('a', {})), 'b')",
        limit / 16
    );
    assert_eq!(kind(&over), ErrorKind::Size);
    assert_eq!(kind("join(range(1000), repeat('a', 100))"), ErrorKind::Size);
    // Replacing text is held to the same limit.
    assert_eq!(text("len(replace(repeat('a', 32768), 'a', 'bb'))"), "65536");
    assert_eq!(
        kind("replace(repeat('a', 32769), 'a', 'bb')"),
        ErrorKind::Size
    );
    assert_eq!(text("len(repeat('a', 65536))"), "65536");
    assert_eq!(kind("repeat('a', 65537)"), ErrorKind::Size);
    assert_eq!(kind("repeat('é', 32769)"), ErrorKind::Size);
    assert_eq!(text("replace('abc', '', 'x')"), "abc");
    assert_eq!(text("replace('aaa', 'a', 'aa')"), "aaaaaa");
    assert_eq!(text("replace('abc', 'b', null)"), "ac");
}

#[test]
fn unique_and_merge() {
    assert_eq!(text("unique([3, 1, 3, 2, 1])"), "3, 1, 2");
    assert_eq!(text("unique(['a', 'A', 'a'])"), "a, A");
    // A number and its text are different items; lists and records compare by content.
    assert_eq!(text("len(unique([1, '1', 1, '1']))"), "2");
    assert_eq!(
        text("len(unique([[1, 2], [1, 2], [2, 1], {a: 1}, {a: 1}, {a: 2}]))"),
        "4"
    );
    assert_eq!(text("len(unique([null, null, false, 0, '']))"), "4");
    assert_eq!(text("len(unique(map(range(300), i => i % 7)))"), "7");
    assert_eq!(text("join(unique(xs), '') + join(xs, '')"), "312312");
    // A long list costs steps by the comparisons it needs, so it ends in an error, not a stall.
    assert_eq!(kind("unique(range(1000))"), ErrorKind::Steps);

    assert_eq!(
        ev("merge({a: 1, b: 2}, {b: 3, c: 4}) == {a: 1, b: 3, c: 4}"),
        Value::Bool(true)
    );
    assert_eq!(text("merge({}, {})"), "{}");
    assert_eq!(ev("merge({a: 1}, {}) == {a: 1}"), Value::Bool(true));
    assert_eq!(text("merge({}, {a: null}).a ?? 'missing'"), "missing");
    assert_eq!(text("keys(merge({b: 1}, {a: 2}))"), "a, b");
    // Only the top level is merged, and neither source changes.
    assert_eq!(
        ev("merge({p: {x: 1, y: 2}}, {p: {x: 9}}) == {p: {x: 9}}"),
        Value::Bool(true)
    );
    assert_eq!(text("merge(a, {x: 9}).x + a.x + merge(a, {x: 9}).y"), "12");
    assert_eq!(text("merge(a, a) == a"), "true");
    assert_eq!(text("len(merge(a, {z: 0}))"), "3");
}
