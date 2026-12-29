// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A value through a named format matches the view's own formatting functions; a stat's
//! value and change; progress values at their edges.

use views_expr::Value;
use views_runtime::{
    FORMATS, Trend, format_or_text, format_value, progress_text, progress_value, ring_value,
    series_color, stat_delta, stat_delta_in, stat_text, stat_text_in,
};

#[test]
fn formats_match_the_formatting_functions() {
    let v = Value::Num(18300.0);
    assert_eq!(
        format_value(&v, "currency").unwrap(),
        views_expr::currency(18300.0, "USD", None)
    );
    assert_eq!(
        format_value(&v, "compact").unwrap(),
        views_expr::compact(18300.0)
    );
    assert_eq!(
        format_value(&v, "number").unwrap(),
        views_expr::grouped(18300.0, 0)
    );
    assert_eq!(format_value(&v, "number").unwrap(), "18,300");
    assert!(format_value(&v, "money").is_err());
    assert_eq!(FORMATS.len(), 5);
}

#[test]
fn number_and_percent_show_the_decimals_a_value_has() {
    let n = |x: f64| format_value(&Value::Num(x), "number").unwrap();
    assert_eq!(
        (n(2.5), n(0.25), n(1.0 / 3.0), n(-1200.0)),
        ("2.5".into(), "0.25".into(), "0.33".into(), "-1,200".into())
    );
    let p = |x: f64| format_value(&Value::Num(x), "percent").unwrap();
    assert_eq!(
        (p(0.25), p(0.125), p(1.0)),
        ("25%".into(), "12.5%".into(), "100%".into())
    );
}

#[test]
fn dates_read_days_months_and_stamps() {
    let d = |v: Value| format_value(&v, "date").unwrap();
    assert_eq!(d(Value::str("2026-03-04")), "Mar 4");
    assert_eq!(d(Value::str("2026-03-04T10:30")), "Mar 4");
    assert_eq!(d(Value::str("2026-03")), "Mar 2026");
    assert_eq!(d(Value::str("Jan")), "Jan");
}

#[test]
fn what_a_format_cannot_read_is_shown_as_text() {
    assert_eq!(format_value(&Value::str("Jan"), "currency").unwrap(), "Jan");
    assert_eq!(format_value(&Value::Null, "number").unwrap(), "");
    assert_eq!(
        format_value(&Value::Num(f64::NAN), "compact").unwrap(),
        Value::Num(f64::NAN).to_text()
    );
    assert_eq!(format_or_text(&Value::Num(3.0), Some("money")), "3");
    assert_eq!(format_or_text(&Value::Num(3.0), None), "3");
    assert_eq!(format_value(&Value::str(" 4 "), "number").unwrap(), "4");
}

#[test]
fn a_null_stat_is_a_dash() {
    assert_eq!(stat_text(&Value::Null), "\u{2013}");
    assert_eq!(stat_text(&Value::str("  ")), "\u{2013}");
    assert_eq!(stat_text(&Value::Num(0.0)), "0");
    assert_eq!(stat_text(&Value::str("$4")), "$4");
    assert_eq!(stat_text(&Value::Num(1234.5)), "1,234.5");
    let de = views_expr::Locale::of("de-DE");
    assert_eq!(stat_text_in(&Value::Num(1234.5), &de), "1.234,5");
    assert_eq!(stat_text_in(&Value::Null, &de), "\u{2013}");
}

#[test]
fn a_delta_follows_the_readers_locale() {
    let de = views_expr::Locale::of("de-DE");
    let d = stat_delta_in(&Value::Num(1234.5), Some("currency"), None, &de).unwrap();
    assert_eq!(d.text, "+1.234,50\u{a0}$");
    let d = stat_delta_in(&Value::Num(-1234.0), None, None, &de).unwrap();
    assert_eq!((d.text.as_str(), d.trend), ("-1.234", Trend::Down));
    let sv = views_expr::Locale::of("sv");
    let d = stat_delta_in(&Value::Num(-0.25), Some("percent"), None, &sv).unwrap();
    assert_eq!(d.trend, Trend::Down);
    assert_eq!(
        stat_delta(&Value::Num(1234.0), None, None).unwrap().text,
        "+1,234"
    );
}

#[test]
fn a_numeric_delta_picks_arrow_and_tone() {
    let d = stat_delta(&Value::Num(-0.03), Some("percent"), None).unwrap();
    assert_eq!(
        (d.text.as_str(), d.trend, d.tone.as_deref()),
        ("-3%", Trend::Down, Some("danger"))
    );
    let d = stat_delta(&Value::Num(4.0), None, None).unwrap();
    assert_eq!(
        (d.text.as_str(), d.trend, d.tone.as_deref()),
        ("+4", Trend::Up, Some("success"))
    );
    let d = stat_delta(&Value::Num(4.0), None, Some("info")).unwrap();
    assert_eq!(d.tone.as_deref(), Some("info"));
    let d = stat_delta(&Value::Num(0.0), Some("currency"), None).unwrap();
    assert_eq!(
        (d.text.as_str(), d.trend, d.tone),
        ("$0.00", Trend::Flat, None)
    );
    assert_eq!(stat_delta(&Value::Num(f64::NAN), None, None), None);
    assert_eq!(stat_delta(&Value::Null, None, None), None);
}

#[test]
fn a_text_delta_reads_its_sign() {
    let d = stat_delta(&Value::str("-4%"), None, None).unwrap();
    assert_eq!((d.trend, d.tone.as_deref()), (Trend::Down, Some("danger")));
    let d = stat_delta(&Value::str("\u{2212}4%"), None, None).unwrap();
    assert_eq!(d.trend, Trend::Down);
    let d = stat_delta(&Value::str("+4%"), Some("percent"), None).unwrap();
    assert_eq!(
        (d.text.as_str(), d.trend, d.tone.as_deref()),
        ("+4%", Trend::Up, Some("success"))
    );
    let d = stat_delta(&Value::str("Since May"), None, None).unwrap();
    assert_eq!((d.trend, d.tone.as_deref()), (Trend::Flat, Some("success")));
    assert_eq!(stat_delta(&Value::str(" "), None, None), None);
}

#[test]
fn progress_values_at_their_edges() {
    let got: Vec<Option<f64>> = [
        Value::Null,
        Value::Num(f64::NAN),
        Value::Num(-5.0),
        Value::Num(150.0),
        Value::str("40"),
        Value::str("lots"),
        Value::Num(f64::INFINITY),
    ]
    .iter()
    .map(progress_value)
    .collect();
    assert_eq!(
        got,
        [
            None,
            None,
            Some(0.0),
            Some(100.0),
            Some(40.0),
            None,
            Some(100.0)
        ]
    );
}

#[test]
fn ring_values_are_clamped_and_null_is_empty() {
    let got: Vec<f64> = [
        Value::Null,
        Value::Num(0.0),
        Value::Num(40.0),
        Value::Num(250.0),
    ]
    .iter()
    .map(ring_value)
    .collect();
    assert_eq!(got, [0.0, 0.0, 40.0, 100.0]);
}

#[test]
fn progress_text_is_a_percent_or_a_dash() {
    assert_eq!(progress_text(Some(42.4)), "42%");
    assert_eq!(progress_text(Some(0.0)), "0%");
    assert_eq!(progress_text(None), "\u{2013}");
    assert_eq!(progress_text(Some(f64::NAN)), "\u{2013}");
}

#[test]
fn a_series_color_comes_from_the_series_then_the_list_then_color() {
    assert_eq!(
        series_color(Some("red"), Some("blue"), Some("green"), false),
        Some("red")
    );
    // With one series, a listed color wins over `color`.
    assert_eq!(
        series_color(None, Some("blue"), Some("green"), false),
        Some("blue")
    );
    assert_eq!(
        series_color(None, None, Some("green"), false),
        Some("green")
    );
    // With several, `color` is not used: each takes the next series color.
    assert_eq!(series_color(None, None, Some("green"), true), None);
    assert_eq!(series_color(None, Some("blue"), None, true), Some("blue"));
}
