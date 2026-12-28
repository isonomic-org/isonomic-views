// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules a `Form` checks on a `MonthPicker` and on a `DatePicker` with `time`, and how
//! the limits of a `TimePicker` are read: on either clock, and skipped when they are no time.

use std::rc::Rc;

use views_expr::parse_date;
use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, FixtureHost, Frame, MemoryStore, Problem, Runtime, Value, moment_of, month_name,
    month_of, parse_time, year_month,
};

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    let doc = rt.doc();
    doc.preorder()
        .into_iter()
        .filter(|id| doc.nodes[id].tag == tag)
        .nth(nth)
        .expect("node")
}

fn put(rt: &Runtime, field: &str, v: Value) {
    rt.set(&["local".into(), field.into()], v).expect("set");
}

fn problem(rt: &Runtime, tag: &str, nth: usize) -> Option<Problem> {
    rt.field_problem(node(rt, tag, nth), &Frame::root())
}

fn day(s: &str) -> i64 {
    parse_date(s).expect("date")
}

#[test]
fn a_month_is_text_or_the_month_of_a_day() {
    let march = 2027 * 12 + 2;
    assert_eq!(month_of(&Value::str("2027-03")), Some(march));
    assert_eq!(month_of(&Value::str(" 2027-03 ")), Some(march));
    assert_eq!(month_of(&Value::str("2027-03-31")), Some(march));
    assert_eq!(month_of(&Value::str("2027-03-14T09:30")), Some(march));
    assert_eq!(month_of(&Value::Date(day("2027-03-01"))), Some(march));
    assert_eq!(month_of(&Value::str("0001-01")), Some(12));
    assert_eq!(month_of(&Value::str("9999-12")), Some(9999 * 12 + 11));
    for none in [
        "2027-3",
        "2027-00",
        "2027-13",
        "27-03",
        "0000-01",
        "10000-01",
        "2027",
        "2027-",
        "March",
        "2027-03-",
        "2027-02-30",
        "+027-03",
        "٢٠٢٧-٠٣",
        "",
    ] {
        assert_eq!(month_of(&Value::str(none)), None, "{none:?}");
    }
    for none in [Value::Null, Value::Num(202_703.0), Value::Bool(true)] {
        assert_eq!(month_of(&none), None, "{none:?}");
    }
    // A day outside the years a date is written with is in no month.
    assert_eq!(month_of(&Value::Date(i64::MAX)), None);
    assert_eq!(month_of(&Value::Date(i64::MIN)), None);
    assert_eq!(year_month(march), (2027, 3));
    assert_eq!(year_month(12), (1, 1));
    assert_eq!(year_month(9999 * 12 + 11), (9999, 12));
    assert_eq!(month_name(march), "March 2027");
    assert_eq!(month_name(2026 * 12 + 11), "December 2026");
    let in_ = |tag: &str| views_runtime::month_name_in(march, &views_expr::Locale::of(tag));
    assert_eq!(in_("en"), "March 2027");
    assert_eq!(in_("de"), "März 2027");
    assert_eq!(in_("ru"), "март 2027 г.");
    assert_eq!(in_("ja"), "2027年3月");
    assert_eq!(in_("es"), "marzo de 2027");
}

#[test]
fn a_moment_is_a_day_with_or_without_a_time() {
    let d = day("2027-03-14");
    assert_eq!(
        moment_of(&Value::str("2027-03-14T09:30")),
        Some((d, Some(570)))
    );
    assert_eq!(
        moment_of(&Value::str("2027-03-14 23:59:59")),
        Some((d, Some(1439)))
    );
    assert_eq!(moment_of(&Value::str("2027-03-14")), Some((d, None)));
    assert_eq!(moment_of(&Value::Date(d)), Some((d, None)));
    // A time that is no time of day, or a day that is none, leaves nothing.
    assert_eq!(moment_of(&Value::str("2027-03-14T25:00")), None);
    assert_eq!(moment_of(&Value::str("2027-03-14 09:60")), None);
    assert_eq!(moment_of(&Value::str("2027-03-14T")), None);
    assert_eq!(moment_of(&Value::str(" 2027-03-14 ")), Some((d, None)));
    assert_eq!(moment_of(&Value::str("2027-02-30T09:30")), None);
    assert_eq!(moment_of(&Value::str("09:30")), None);
    assert_eq!(moment_of(&Value::Null), None);
    assert_eq!(moment_of(&Value::Date(i64::MAX)), None);
}

const MONTHS: &str = r#"<View local={{ a: null, b: "2026-01", c: "2027-09", d: "2027-03", lo: "2026-03" }}>
<Form>
  <MonthPicker bind={local.a} required />
  <MonthPicker bind={local.b} min={local.lo} />
  <MonthPicker bind={local.c} max="2027-06-30" />
  <MonthPicker bind={local.d} min="spring" max={7} />
  <MonthPicker bind={local.d} min="2027-03" max="2027-03" />
</Form></View>"#;

#[test]
fn a_month_must_be_given_and_lie_between_min_and_max() {
    let rt = rt(MONTHS);
    let month = |rt: &Runtime, nth| problem(rt, "MonthPicker", nth);
    assert_eq!(month(&rt, 0), Some(Problem::Required));
    for none in [Value::str(""), Value::str("2027-13"), Value::Num(3.0)] {
        put(&rt, "a", none);
        assert_eq!(month(&rt, 0), Some(Problem::Required));
    }
    put(&rt, "a", Value::str("2027-01"));
    assert_eq!(month(&rt, 0), None);

    assert_eq!(month(&rt, 1), Some(Problem::Before("March 2026".into())));
    assert_eq!(
        month(&rt, 1).map(|p| p.text()).as_deref(),
        Some("Pick March 2026 or later.")
    );
    put(&rt, "b", Value::str("2026-03"));
    assert_eq!(month(&rt, 1), None);
    // The limit follows state, and a date stands for the month it lies in.
    put(&rt, "lo", Value::Date(day("2026-04-30")));
    assert_eq!(month(&rt, 1), Some(Problem::Before("April 2026".into())));
    put(&rt, "b", Value::Date(day("2026-04-01")));
    assert_eq!(month(&rt, 1), None);
    // An optional month that holds none breaks no rule.
    put(&rt, "b", Value::Null);
    assert_eq!(month(&rt, 1), None);

    assert_eq!(month(&rt, 2), Some(Problem::After("June 2027".into())));
    assert_eq!(
        month(&rt, 2).map(|p| p.text()).as_deref(),
        Some("Pick June 2027 or earlier.")
    );
    put(&rt, "c", Value::str("2027-06"));
    assert_eq!(month(&rt, 2), None);

    // Limits that are no month are no limits; one month can be both limits.
    assert_eq!(month(&rt, 3), None);
    assert_eq!(month(&rt, 4), None);
    put(&rt, "d", Value::str("2027-04"));
    assert_eq!(month(&rt, 4), Some(Problem::After("March 2027".into())));
    put(&rt, "d", Value::str("2027-02"));
    assert_eq!(month(&rt, 4), Some(Problem::Before("March 2027".into())));
}

const TIMED: &str = r#"<View local={{ a: null, b: "2027-03-14T08:59", c: "2027-03-20T00:00", d: "2027-03-14T09:00", e: "2027-03-14" }}>
<Form>
  <DatePicker time bind={local.a} required />
  <DatePicker time bind={local.b} min="2027-03-14T09:00" />
  <DatePicker time bind={local.c} max="2027-03-19" />
  <DatePicker time bind={local.d} min="2027-03-14" max="2027-03-14T09:00" />
  <DatePicker bind={local.e} min="2027-03-14T18:00" max="2027-03-14T06:00" />
</Form></View>"#;

#[test]
fn a_day_with_a_time_is_checked_to_the_minute() {
    let rt = rt(TIMED);
    let at = |rt: &Runtime, nth| problem(rt, "DatePicker", nth);
    assert_eq!(at(&rt, 0), Some(Problem::Required));
    put(&rt, "a", Value::str("09:30"));
    assert_eq!(at(&rt, 0), Some(Problem::Required));
    // A time that is no time of day leaves the field empty, not a whole day.
    put(&rt, "a", Value::str("2027-03-14T25:00"));
    assert_eq!(at(&rt, 0), Some(Problem::Required));
    put(&rt, "a", Value::str("2027-03-14T09:30"));
    assert_eq!(at(&rt, 0), None);

    assert_eq!(at(&rt, 1), Some(Problem::Before("2027-03-14 09:00".into())));
    assert_eq!(
        at(&rt, 1).map(|p| p.text()).as_deref(),
        Some("Pick 2027-03-14 09:00 or later.")
    );
    put(&rt, "b", Value::str("2027-03-14T09:00"));
    assert_eq!(at(&rt, 1), None);
    put(&rt, "b", Value::str("2027-03-13T23:59"));
    assert_eq!(at(&rt, 1), Some(Problem::Before("2027-03-14 09:00".into())));
    // Not required, so a broken time breaks no rule; it is not read as the day before min.
    put(&rt, "b", Value::str("2027-03-13T24:00"));
    assert_eq!(at(&rt, 1), None);
    // A space may stand for the `T`, in the value and in a limit alike.
    put(&rt, "b", Value::str("2027-03-14 08:59"));
    assert_eq!(at(&rt, 1), Some(Problem::Before("2027-03-14 09:00".into())));
    put(&rt, "b", Value::str("2027-03-14 09:00:30"));
    assert_eq!(at(&rt, 1), None);
    put(&rt, "b", Value::str("2027-03-14 9am"));
    assert_eq!(at(&rt, 1), None, "no time of day, so not before min");

    // A latest day without a time takes the whole of that day.
    assert_eq!(at(&rt, 2), Some(Problem::After("2027-03-19".into())));
    put(&rt, "c", Value::str("2027-03-19T23:59"));
    assert_eq!(at(&rt, 2), None);
    put(&rt, "c", Value::str("2027-03-20 00:00"));
    assert_eq!(at(&rt, 2), Some(Problem::After("2027-03-19".into())));
    put(&rt, "c", Value::str("2027-03-19T23:59"));

    // An earliest day without a time starts at midnight.
    assert_eq!(at(&rt, 3), None);
    put(&rt, "d", Value::str("2027-03-14T00:00"));
    assert_eq!(at(&rt, 3), None);
    put(&rt, "d", Value::str("2027-03-14T09:01"));
    assert_eq!(at(&rt, 3), Some(Problem::After("2027-03-14 09:00".into())));
    put(&rt, "d", Value::str("2027-03-13T23:59"));
    assert_eq!(at(&rt, 3), Some(Problem::Before("2027-03-14".into())));

    // A day without a time is checked by days: the times of its limits do not count.
    assert_eq!(at(&rt, 4), None);
    put(&rt, "e", Value::str("2027-03-15"));
    assert_eq!(at(&rt, 4), Some(Problem::After("2027-03-14".into())));
    put(&rt, "e", Value::Date(day("2027-03-13")));
    assert_eq!(at(&rt, 4), Some(Problem::Before("2027-03-14".into())));
}

const TIMES: &str = r#"<View local={{ a: "08:00", b: "18:00", c: "12:00", d: "00:30", lim: "9 o'clock" }}>
<Form>
  <TimePicker bind={local.a} min="9am" />
  <TimePicker bind={local.b} max="5:30 PM" />
  <TimePicker bind={local.c} min="9 o'clock" max="soon" />
  <TimePicker bind={local.d} min="12am" max="12:45 am" />
  <TimePicker bind={local.c} min={local.lim} max={17} />
</Form></View>"#;

#[test]
fn the_limits_of_a_time_are_read_on_either_clock() {
    let rt = rt(TIMES);
    let time = |rt: &Runtime, nth| problem(rt, "TimePicker", nth);
    assert_eq!(time(&rt, 0), Some(Problem::Before("09:00".into())));
    put(&rt, "a", Value::str("09:00"));
    assert_eq!(time(&rt, 0), None);
    assert_eq!(time(&rt, 1), Some(Problem::After("17:30".into())));
    assert_eq!(
        time(&rt, 1).map(|p| p.text()).as_deref(),
        Some("Pick 17:30 or earlier.")
    );
    put(&rt, "b", Value::str("17:30"));
    assert_eq!(time(&rt, 1), None);
    // Midnight and the quarter after it, written with AM.
    assert_eq!(time(&rt, 3), None);
    put(&rt, "d", Value::str("00:46"));
    assert_eq!(time(&rt, 3), Some(Problem::After("00:45".into())));
}

#[test]
fn a_limit_that_is_no_time_is_no_limit() {
    let rt = rt(TIMES);
    let time = |rt: &Runtime, nth| problem(rt, "TimePicker", nth);
    for at in ["00:00", "12:00", "23:59"] {
        put(&rt, "c", Value::str(at));
        assert_eq!(time(&rt, 2), None, "{at}");
        assert_eq!(time(&rt, 4), None, "{at}");
    }
    // Once the limit in state reads as a time it holds.
    put(&rt, "lim", Value::str("1pm"));
    put(&rt, "c", Value::str("12:59"));
    assert_eq!(time(&rt, 4), Some(Problem::Before("13:00".into())));
}

#[test]
fn a_stored_time_is_on_the_24_hour_clock_only() {
    assert_eq!(parse_time("09:30"), Some(570));
    assert_eq!(parse_time(" 9:30 "), Some(570));
    assert_eq!(parse_time("17:05:59"), Some(1025));
    for none in ["9am", "9:30 PM", "12 am", "0930", "24:00", "9", ""] {
        assert_eq!(parse_time(none), None, "{none:?}");
    }
}

#[test]
fn today_is_the_readers_day_and_nothing_without_a_clock() {
    let src = r#"<View><Text>{today()}</Text></View>"#;
    assert_eq!(rt(src).today(), None);
    // 2026-11-14 23:30 UTC, read one hour east of it.
    let host = Rc::new(FixtureHost::default().with_time(1_794_699_000.0, 60));
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    );
    assert_eq!(rt.today(), None, "no frame has asked for the time yet");
    let _ = rt.tick();
    assert_eq!(rt.today(), Some(day("2026-11-15")));
}
