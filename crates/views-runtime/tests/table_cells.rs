// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a table's cells hold and show, which rows a filter keeps, and the totals of a column:
//! rows that are not records, missing and nested keys, mixed types, NaN and empty columns.

use views_runtime::{Total, Value, cell, cell_text, filter_text, keeps};

fn rec(pairs: &[(&str, Value)]) -> Value {
    Value::Map(std::sync::Arc::new(
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect(),
    ))
}

#[test]
fn a_dotted_key_follows_the_path_and_an_exact_field_wins() {
    let row = rec(&[
        ("customer", rec(&[("name", Value::str("Ada"))])),
        ("a.b", Value::Num(1.0)),
        ("a", rec(&[("b", Value::Num(2.0))])),
        (
            "items",
            Value::list(vec![rec(&[("sku", Value::str("x1"))])]),
        ),
    ]);
    assert_eq!(cell(&row, "customer.name"), Value::str("Ada"));
    assert_eq!(
        cell(&row, "a.b"),
        Value::Num(1.0),
        "the field named a.b wins"
    );
    assert_eq!(cell(&row, "items.0.sku"), Value::str("x1"));
    assert_eq!(cell(&row, "customer.age"), Value::Null);
    assert_eq!(cell(&row, "customer.name.first"), Value::Null);
}

#[test]
fn rows_that_are_not_records_and_missing_keys_are_missing() {
    for row in [
        Value::Num(5.0),
        Value::str("x"),
        Value::Null,
        Value::list(vec![]),
    ] {
        assert_eq!(cell(&row, "a"), Value::Null, "{row:?}");
        assert_eq!(cell_text(&cell(&row, "a"), "number"), "\u{2014}");
        assert_eq!(cell_text(&cell(&row, "a"), ""), "");
    }
    assert_eq!(cell(&rec(&[("b", Value::Num(1.0))]), "a"), Value::Null);
}

#[test]
fn a_number_format_writes_numbers_and_leaves_the_rest() {
    let shown: Vec<String> = [
        Value::Num(1234.0),
        Value::str("12"),
        Value::Bool(true),
        Value::Null,
        Value::Num(f64::NAN),
    ]
    .iter()
    .map(|v| cell_text(v, "number"))
    .collect();
    assert_eq!(
        shown,
        ["1,234", "12", "true", "\u{2014}", "\u{2014}"],
        "a missing number is a dash"
    );
}

#[test]
fn a_filter_ignores_case_and_outer_spaces() {
    assert_eq!(filter_text("  Ap "), Some("ap".into()));
    assert_eq!(filter_text("   "), None);
    assert_eq!(filter_text(""), None);
    let q = filter_text(" APPLE pie").expect("text");
    assert!(keeps(&["x", "Apple Pie"], &q));
    assert!(!keeps(&["apple", "pie"], &q), "the whole text in one cell");
    // Shown text, so a formatted number matches as it is drawn.
    let q = filter_text("1,099").expect("text");
    assert!(keeps(&[cell_text(&Value::Num(1099.0), "number")], &q));
    assert!(!keeps::<&str>(&[], &q));
}

#[test]
fn totals_take_numbers_only() {
    let cells = [
        Value::Num(2.0),
        Value::str("7"),
        Value::Null,
        Value::Num(4.0),
        Value::Bool(true),
        Value::Num(f64::NAN),
        Value::str(" "),
    ];
    assert_eq!(Total::Sum.of(&cells), Some(6.0));
    assert_eq!(Total::Avg.of(&cells), Some(3.0));
    assert_eq!(Total::Min.of(&cells), Some(2.0));
    assert_eq!(Total::Max.of(&cells), Some(4.0));
    // Count counts cells with a value: 2, "7", 4, true and NaN.
    assert_eq!(Total::Count.of(&cells), Some(5.0));
    assert_eq!(Total::Sum.text(&cells, "currency"), "$6.00");
    assert_eq!(
        Total::Count.text(&cells, "currency"),
        "5",
        "a count is a plain number"
    );
}

#[test]
fn a_column_without_numbers_has_an_empty_total() {
    let none = [Value::str("a"), Value::Null, Value::Num(f64::NAN)];
    for t in [Total::Sum, Total::Avg, Total::Min, Total::Max] {
        assert_eq!(t.of(&none), None, "{t:?}");
        assert_eq!(t.of(&[]), None, "{t:?}");
        assert_eq!(t.text(&none, "number"), "");
    }
    assert_eq!(Total::Count.text(&[], ""), "0");
    let cancel = [Value::Num(f64::INFINITY), Value::Num(f64::NEG_INFINITY)];
    assert_eq!(Total::Sum.of(&cancel), None, "no NaN total");
    assert_eq!(Total::Max.of(&cancel), Some(f64::INFINITY));
}

#[test]
fn total_words_parse() {
    for (w, t) in [
        ("sum", Total::Sum),
        ("avg", Total::Avg),
        ("min", Total::Min),
        (" max ", Total::Max),
        ("count", Total::Count),
    ] {
        assert_eq!(Total::parse(w), Some(t));
    }
    assert_eq!(Total::parse("mean"), None);
    assert_eq!(Total::parse(""), None);
}

#[test]
fn a_dotted_key_sorts_by_the_nested_field() {
    use views_runtime::{Sort, order};
    let rows: Vec<Value> = [3.0, 1.0, 2.0]
        .iter()
        .map(|n| rec(&[("c", rec(&[("n", Value::Num(*n))]))]))
        .chain([Value::Num(9.0)])
        .collect();
    let by = Sort::parse("c.n").expect("sort");
    // The row that is not a record has no value, so it comes last.
    assert_eq!(order(&rows, Some(&by)), vec![1, 2, 0, 3]);
}

#[test]
fn a_total_is_formatted_once_from_the_raw_numbers() {
    let cells = [Value::Num(0.333), Value::Num(0.333), Value::Num(0.333)];
    assert_eq!(cell_text(&cells[0], "number"), "0.33");
    assert_eq!(Total::Sum.text(&cells, "number"), "1.00", "not 0.99");
}
