// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every function that builds text keeps to the text limit, and date text is read strictly.

use views_expr::{Empty, ErrorKind, Limits, Value, evaluate, parse, parse_date};

fn ev(src: &str) -> Result<Value, views_expr::EvalError> {
    evaluate(&parse(src).unwrap(), &Empty, Limits::default())
}

#[test]
fn no_function_returns_text_longer_than_max_text() {
    for src in [
        "text(map(range(1000), i => repeat('a', 100)))",
        "upper([repeat('a', 40000), repeat('b', 40000)])",
        "lower([repeat('a', 40000), repeat('b', 40000)])",
        "trim([repeat('a', 40000), repeat('b', 40000)])",
        "text(map(range(20), i => [repeat('a', 30000), [repeat('b', 30000)]]))",
        "upper(repeat('ŉ', 32768))",
        "formatDate(date('2026-09-01'), repeat('MMMM', 16384))",
        "formatTime(0, repeat('HH', 40000))",
        "plural(2, 'a', repeat('a', 65536))",
        "plural(pow(10, 300), {other: repeat('#', 16384)})",
        "plural(1234567, {'=1234567': repeat('#', 16384), other: '#'})",
        "currency(1, repeat('a', 65536))",
        "text({a: repeat('a', 65536)})",
        "padStart(map(range(1000), i => repeat('a', 100)), 0)",
        "padEnd(map(range(1000), i => repeat('a', 100)), 1)",
        "first(split(map(range(1000), i => repeat('a', 100)), '|'))",
        "padStart({a: repeat('a', 65000), b: repeat('b', 5000)}, 0)",
        "repeat([repeat('a', 40000), repeat('b', 40000)], 1)",
        "indexOf({a: repeat('a', 40000), b: repeat('b', 40000)}, 'c')",
        "contains({a: repeat('a', 40000), b: repeat('b', 40000)}, 'c')",
        "replace([repeat('a', 40000), repeat('b', 40000)], 'zz', 'y')",
        "replace(repeat('a', 65536), 'a', repeat('b', 65536))",
        "join([[repeat('a', 40000)], [repeat('b', 40000)]])",
        "join([repeat('a', 40000), repeat('b', 40000)])",
        "[repeat('a', 40000), repeat('b', 40000)] + ''",
        "repeat('a', 40000) + repeat('b', 40000)",
    ] {
        match ev(src) {
            Ok(v) => panic!("{src}: {} bytes, no error", v.to_text().len()),
            Err(e) => assert_eq!(e.kind, ErrorKind::Size, "{src}: {e}"),
        }
    }
}

#[test]
fn text_within_the_limit_is_unchanged() {
    assert_eq!(
        ev("text([1, 'a', [true, null]])").unwrap(),
        Value::str("1, a, true, ")
    );
    assert_eq!(
        ev("text({a: 1, b: 'x'})").unwrap(),
        Value::str(r#"{"a":1.0,"b":"x"}"#)
    );
    assert_eq!(ev("upper(['a', 'b'])").unwrap(), Value::str("A, B"));
    assert_eq!(
        ev("len(text(repeat('a', 65536)))").unwrap(),
        Value::Num(65536.0)
    );
}

#[test]
fn malformed_date_text_is_not_a_date() {
    for s in [
        "2024-01-059",
        "2024-01-0512",
        "2024-+1-05",
        "+2024-01-05",
        "2024-01-+5",
        "24-01-05",
        "2024-1-05",
        "2024-01-5",
        "2024-01-",
        "2024",
        "２０２４-01-05",
    ] {
        assert_eq!(parse_date(s), None, "{s}");
        assert_eq!(ev(&format!("date('{s}')")).unwrap(), Value::Null, "{s}");
    }
    assert!(parse_date("2024-01-05").is_some());
    assert!(parse_date(" 2024-01-05 ").is_some());
    assert_eq!(parse_date("2024-01-05T10:00"), parse_date("2024-01-05"));
}

/// A scope with one long text in `note`, as a host may pass in.
struct Long(Value);

impl views_expr::Scope for Long {
    fn lookup(&self, name: &str) -> Option<Value> {
        (name == "note").then(|| self.0.clone())
    }
}

#[test]
fn long_text_passed_through_unchanged_is_not_refused() {
    let note = "n".repeat(100_000);
    let scope = Long(Value::str(&note));
    for src in [
        "note",
        "coalesce(note, '-')",
        "first([note])",
        "last([note, note])",
        "max(note, 'a')",
        "max([note])",
        "min(note, 'z')",
        "if(true, note, '')",
        "text(note)",
        "trim(note)",
        "lower(note)",
        "text([note])",
        "replace(note, 'zz', 'y')",
        "replace(note, 'n', 'b')",
        "join([note])",
        "note + ''",
        "repeat(note, 1)",
        "padStart(note, 5)",
        "padEnd(note, 5)",
    ] {
        let v = evaluate(&parse(src).unwrap(), &scope, Limits::default());
        assert_eq!(v.map(|v| v.to_text().len()).ok(), Some(note.len()), "{src}");
    }
    for src in [
        "plural(2, note, note)",
        "note + 'x'",
        "repeat(note, 2)",
        "join([note, note])",
        "padStart(note, 100001)",
        "replace(note, 'n', 'nn')",
    ] {
        let grown = evaluate(&parse(src).unwrap(), &scope, Limits::default());
        assert_eq!(grown.unwrap_err().kind, ErrorKind::Size, "{src}");
    }
}
