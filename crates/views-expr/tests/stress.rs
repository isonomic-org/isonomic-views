// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stress tests for the formula language: hostile arguments, huge sizes and token soup must
//! give a value or an error, never a panic, and stay inside the step and size limits.

use std::collections::BTreeMap;

use views_expr::{Evaluator, Limits, Value, eval_str, parse, parse_seq};

fn scope() -> BTreeMap<String, Value> {
    let mut m = BTreeMap::new();
    let items: Vec<serde_json::Value> = (0..400)
        .map(|i| serde_json::json!({"n": i, "name": format!("item {i}"), "tags": ["a", "b"]}))
        .collect();
    m.insert(
        "shared".to_string(),
        Value::from_json(&serde_json::json!({ "items": items, "x": 3, "s": "héllo 🙂" })),
    );
    m
}

/// The result and the steps the evaluation used. Steps, not time, are what bound the work.
fn run(src: &str) -> (Result<Value, String>, u64) {
    let e = match parse(src) {
        Ok(e) => e,
        Err(e) => return (Err(e.to_string()), 0),
    };
    let scope = scope();
    let mut ev = Evaluator::new(&scope, Limits::default());
    let r = ev.eval(&e).map_err(|e| e.to_string());
    (r, ev.steps())
}

/// Most steps a single evaluation may report: the limit plus the last tick that crossed it.
fn step_ceiling() -> u64 {
    Limits::default().max_steps * 2
}

/// Every one of these evaluates to a value or an error within the step limit.
const HOSTILE: &[&str] = &[
    "range(1000000000)",
    "range(-5)",
    "range(1e308)",
    "range(0/0)",
    "repeat(\"x\", 1000000000)",
    "repeat(\"🙂\", 1e300)",
    "repeat(\"x\", -1)",
    "padStart(\"a\", 1000000000, \"b\")",
    "padEnd(\"a\", 1e18, \"\")",
    "padStart(\"a\", 5, \"\")",
    "pow(10, 400)",
    "pow(-8, 1/3)",
    "sqrt(-1)",
    "1/0",
    "0/0",
    "-0",
    "10 % 0",
    "round(1.5, 1000)",
    "round(1.5, -1000)",
    "round(1e308 * 10, 2)",
    "num(\"1e400\")",
    "num(\"NaN\")",
    "num(\"\")",
    "currency(1e308 * 10)",
    "currency(0/0)",
    "compact(1e300)",
    "compact(-1e-300)",
    "percent(1e308)",
    "number(1e21)",
    "text(0.1 + 0.2)",
    "slice(shared.items, -1000000, 1000000)",
    "slice(\"héllo\", 1, 2)",
    "slice(shared.s, -2)",
    "slice(shared.s, 7, 8)",
    "len(shared.s)",
    "upper(shared.s)",
    "split(shared.s, \"\")",
    "split(\"\", \"\")",
    "replace(shared.s, \"\", \"x\")",
    "indexOf(shared.s, \"🙂\")",
    "join(range(500), repeat(\"y\", 1000))",
    "sortBy(shared.items, (i) => -i.n)",
    "unique(map(shared.items, (i) => i.n % 7))",
    "map(shared.items, (i) => map(shared.items, (j) => i.n * j.n))",
    "filter(range(500), (i) => any(range(500), (j) => j == i))",
    "date(\"9999-12-31\")",
    "date(\"0000-01-01\")",
    "date(\"2026-02-30\")",
    "addDays(\"2026-01-01\", 1e12)",
    "addMonths(\"2026-01-31\", 1)",
    "addMonths(\"2026-01-31\", -1e15)",
    "daysBetween(\"0001-01-01\", \"9999-12-31\")",
    "formatDate(\"2026-03-04\", \"\")",
    "formatDate(\"2026-03-04\", repeat(\"YYYY\", 5000))",
    "duration(1e300)",
    "duration(-90)",
    "duration(0/0)",
    "formatTime(\"25:61\")",
    "weekday(\"x\")",
    "merge({a: 1}, 5)",
    "keys(5)",
    "values(\"abc\")",
    "first([])",
    "last(\"\")",
    "avg([])",
    "min([])",
    "max()",
    "clamp(5, 10, 1)",
    "plural(1e308, \"item\")",
    "if()",
    "coalesce()",
    "((x) => x(x))((x) => x(x))",
    "((f) => f(f))((f) => f(f))",
    "shared.items[1e300]",
    "shared.items[-1]",
    "shared.s[0]",
    "shared.missing.deeper.still",
];

#[test]
fn hostile_arguments_give_a_value_or_an_error_within_the_limits() {
    let mut report = Vec::new();
    for src in HOSTILE {
        let (r, steps) = run(src);
        report.push(format!(
            "{src:60} {steps:>8} {:?}",
            r.as_ref().map(|v| {
                let t = v.to_text();
                if t.len() > 40 {
                    format!("{}… ({} bytes)", &t[..t.floor_char_boundary(40)], t.len())
                } else {
                    t
                }
            })
        ));
        assert!(steps <= step_ceiling(), "{src} used {steps} steps");
        if let Ok(v) = &r {
            assert!(
                v.to_text().len() <= Limits::default().max_text * 4,
                "{src} built {} bytes",
                v.to_text().len()
            );
        }
    }
    eprintln!("{}", report.join("\n"));
}

/// Runs `f` on a thread with the stack the main thread of an app usually has (8 MB), so an
/// overflow shows as a failed join instead of depending on the test harness's stack.
fn on_main_sized_stack(f: impl FnOnce() + Send + 'static) -> bool {
    std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(f)
        .expect("thread")
        .join()
        .is_ok()
}

#[test]
fn deep_nesting_is_an_error_not_a_stack_overflow() {
    assert!(on_main_sized_stack(|| {
        for n in [64usize, 1_000, 100_000] {
            for (open, close) in [("(", ")"), ("[", "]"), ("-", ""), ("!", ""), ("{a: ", "}")] {
                let src = format!("{}1{}", open.repeat(n), close.repeat(n));
                assert!(parse(&src).is_err() || n <= 48, "{open} x{n} parsed");
                let _ = eval_str(&src, &scope(), Limits::default());
            }
            let calls = format!("{}1{}", "abs(".repeat(n), ")".repeat(n));
            let _ = eval_str(&calls, &scope(), Limits::default());
            let lambdas = format!("{}0", "(x) => ".repeat(n));
            let _ = eval_str(&lambdas, &scope(), Limits::default());
            let ternary = format!("{}0", "true ? 1 : ".repeat(n));
            let _ = eval_str(&ternary, &scope(), Limits::default());
        }
    }));
}

/// Long chains of a left-associative operator are not nesting to the parser, but evaluating
/// them recurses once per operator. 8,000 terms fit in the text limit (16 KB).
#[test]
#[ignore = "stack overflow: https://github.com/isonomic-org/isonomic-views/issues/123"]
fn long_operator_chains_do_not_overflow_the_stack() {
    let chains = [
        vec!["1"; 8_000].join("+"),
        vec!["1"; 8_000].join("-"),
        vec!["\"a\""; 4_000].join("+"),
        format!("shared{}", ".a".repeat(8_000)),
        format!("[1]{}", "[0]".repeat(5_000)),
    ];
    for src in chains {
        let head = src[..20].to_string();
        let ok = std::thread::Builder::new()
            .stack_size(2 << 20)
            .spawn(move || {
                let _ = eval_str(&src, &scope(), Limits::default());
            })
            .expect("thread")
            .join()
            .is_ok();
        assert!(ok, "{head}… overflowed");
    }
}

#[test]
fn token_soup_never_panics() {
    let pieces = [
        "(", ")", "[", "]", "{", "}", ",", ".", "?", ":", "=>", "+", "-", "*", "/", "%", "==",
        "!=", "<", ">=", "&&", "||", "!", "??", "\"", "'", "a", "x", "1", "1e999", "0.", ".5",
        "shared", "items", "map", "filter", "range", "true", "null", " ", "\\", "\"\\u{", "🙂",
        ";", "set", "=", "`",
    ];
    let mut x: u64 = 0x2545f4914f6cdd1d;
    for _ in 0..5_000 {
        let mut s = String::new();
        for _ in 0..(x % 30) {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            s.push_str(pieces[(x % pieces.len() as u64) as usize]);
        }
        let _ = parse(&s);
        let _ = parse_seq(&s);
        let _ = eval_str(&s, &scope(), Limits::default());
    }
}

#[test]
fn the_step_limit_bounds_the_work() {
    let src = "sum(map(range(500), (i) => sum(map(range(500), (j) => sum(range(500))))))";
    let (r, steps) = run(src);
    eprintln!("{steps} steps {r:?}");
    let err = r.expect_err("500^3 work should hit the step limit");
    assert!(err.contains("steps"), "{err}");
    assert!(steps <= step_ceiling(), "used {steps} steps");
}

fn text(src: &str) -> String {
    eval_str(src, &scope(), Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e}"))
        .to_text()
}

#[test]
#[ignore = "compact rounds up to the next unit's threshold without moving unit: https://github.com/isonomic-org/isonomic-views/issues/86"]
fn compact_moves_to_the_next_unit_when_rounding_reaches_it() {
    assert_eq!(text("compact(999999)"), "1M");
    assert_eq!(text("compact(999950)"), "1M");
    assert_eq!(text("compact(999999999)"), "1B");
}

#[test]
#[ignore = "negative positions in slice are ignored: https://github.com/isonomic-org/isonomic-views/issues/128"]
fn slice_counts_negative_positions_from_the_end() {
    assert_eq!(text("slice([1, 2, 3], -1)"), "3");
    assert_eq!(text("slice([1, 2, 3], 1, -1)"), "2");
    assert_eq!(text("slice(\"abc\", -2)"), "bc");
}
