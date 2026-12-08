// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A wrong argument count is an error whatever the values are, and a total of nothing is
//! plain zero.

use views_expr::{Empty, Limits, Value, evaluate, parse};

fn ev(src: &str) -> Result<Value, String> {
    evaluate(&parse(src).unwrap(), &Empty, Limits::default()).map_err(|e| e.to_string())
}

#[test]
fn too_many_arguments_is_an_error_whatever_the_first_one_is() {
    for src in [
        "abs(null, 1, 2)",
        "upper(null, 1)",
        "first(null, 2, 3)",
        "keys(null, 1)",
        "year(null, 1)",
        "slice(null)",
        "date(2026, 1)",
        "date(null, 1)",
        "today(1)",
    ] {
        let err = ev(src).expect_err(src);
        assert!(err.contains("takes"), "{src}: {err}");
    }
}

#[test]
fn date_names_the_counts_it_takes() {
    assert_eq!(
        ev("date(2026, 1)").unwrap_err(),
        "date() takes 1 or 3 arguments, got 2"
    );
}

#[test]
fn a_right_count_with_missing_data_is_still_null() {
    for src in [
        "abs(null)",
        "upper(null)",
        "keys(null)",
        "date(null)",
        "slice(null, 1)",
    ] {
        assert_eq!(ev(src), Ok(Value::Null), "{src}");
    }
    assert!(ev("date(2026, 1, 2)").is_ok());
    assert!(ev("coalesce(null, null, null, 1)").is_ok());
}

#[test]
fn the_sum_of_nothing_is_plain_zero() {
    assert_eq!(ev("sum([])").unwrap().to_json().to_string(), "0.0");
    for src in [
        "sum([])",
        "sum([], x => x)",
        "sum(null)",
        "sum(null, x => x)",
    ] {
        assert_eq!(
            ev(&format!("text({{total: {src}}})")),
            ev("text({total: 0})"),
            "{src}"
        );
    }
    assert_eq!(ev("sum([1, -1])"), ev("0"));
    assert_eq!(ev("sum([2, 3])"), ev("5"));
}
