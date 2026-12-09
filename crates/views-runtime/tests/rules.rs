// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules a `Form` checks for the author: lengths, ranges, addresses, earliest and latest
//! times and days, and `required` on every kind of field.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Frame, MemoryStore, Problem, REQUIRED_TEXT, Runtime, Value, day_of, format_time,
    parse_time, span_of,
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

fn problem(rt: &Runtime, tag: &str) -> Option<Problem> {
    rt.field_problem(node(rt, tag, 0), &Frame::root())
}

const SRC: &str = r#"<View local={{ name: "", mail: "", bio: "", seats: 3, sent: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)}>
  <TextField bind={local.name} required minLength={2} maxLength={5} />
  <TextField bind={local.mail} type="email" />
  <TextArea bind={local.bio} maxLength={1} />
  <NumberInput bind={local.seats} min={1} max={10} />
</Form></View>"#;

#[test]
fn text_must_fit_its_lengths_counted_in_characters() {
    let rt = rt(SRC);
    assert_eq!(problem(&rt, "TextField"), Some(Problem::Required));
    put(&rt, "name", Value::str("é"));
    assert_eq!(problem(&rt, "TextField"), Some(Problem::TooShort(2)));
    put(&rt, "name", Value::str("éàü"));
    assert_eq!(problem(&rt, "TextField"), None);
    put(&rt, "name", Value::str("éàüöñç"));
    assert_eq!(problem(&rt, "TextField"), Some(Problem::TooLong(5)));

    // An empty field that is not required breaks no rule.
    assert_eq!(problem(&rt, "TextArea"), None);
    put(&rt, "bio", Value::str("ab"));
    assert_eq!(problem(&rt, "TextArea"), Some(Problem::TooLong(1)));
}

#[test]
fn a_text_area_takes_its_fewest_characters_with_line_breaks_counted() {
    let src = r#"<View local={{ bio: "", note: "" }}>
<Form>
  <TextArea bind={local.bio} minLength={3} />
  <TextArea bind={local.note} minLength={2} required />
</Form></View>"#;
    let rt = rt(src);
    let (bio, note, f) = (
        node(&rt, "TextArea", 0),
        node(&rt, "TextArea", 1),
        Frame::root(),
    );
    // Empty and not required: no rule is broken.
    assert_eq!(rt.field_problem(bio, &f), None);
    put(&rt, "bio", Value::str("ab"));
    assert_eq!(rt.field_problem(bio, &f), Some(Problem::TooShort(3)));
    assert_eq!(Problem::TooShort(3).text(), "Use at least 3 characters.");
    // A line break is a character; characters are counted, not bytes.
    put(&rt, "bio", Value::str("é\nü"));
    assert_eq!(rt.field_problem(bio, &f), None);
    // Only line breaks is blank, so a required area says it is required.
    put(&rt, "note", Value::str("\n\n"));
    assert_eq!(rt.field_problem(note, &f), Some(Problem::Required));
    put(&rt, "note", Value::str("a"));
    assert_eq!(rt.field_problem(note, &f), Some(Problem::TooShort(2)));
}

#[test]
fn an_email_field_wants_an_address_and_a_number_its_range() {
    let rt = rt(SRC);
    let mail = node(&rt, "TextField", 1);
    let f = Frame::root();
    assert_eq!(rt.field_problem(mail, &f), None);
    put(&rt, "mail", Value::str("ada"));
    assert_eq!(rt.field_problem(mail, &f), Some(Problem::NotEmail));
    put(&rt, "mail", Value::str(" ada@example.com "));
    assert_eq!(rt.field_problem(mail, &f), None);

    assert_eq!(problem(&rt, "NumberInput"), None);
    put(&rt, "seats", Value::Num(0.0));
    assert_eq!(problem(&rt, "NumberInput"), Some(Problem::Below(1.0)));
    put(&rt, "seats", Value::Num(10.5));
    assert_eq!(problem(&rt, "NumberInput"), Some(Problem::Above(10.0)));
    put(&rt, "seats", Value::Num(10.0));
    assert_eq!(problem(&rt, "NumberInput"), None);
}

#[test]
fn a_broken_rule_stops_the_submit_like_an_empty_required_field() {
    let rt = rt(SRC);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    put(&rt, "name", Value::str("Ada"));
    put(&rt, "mail", Value::str("ada"));
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField", 1)]);
    assert!(rt.submit(form, &f).is_empty());
    assert!(rt.form_stopped(form, &f));
    put(&rt, "mail", Value::str("ada@example.com"));
    assert_eq!(rt.submit(form, &f).len(), 1);
    assert!(!rt.form_stopped(form, &f));
}

#[test]
fn every_rule_has_its_own_line() {
    for (p, text) in [
        (Problem::Required, REQUIRED_TEXT),
        (Problem::TooShort(1), "Use at least 1 character."),
        (Problem::TooShort(8), "Use at least 8 characters."),
        (Problem::TooLong(140), "Use at most 140 characters."),
        (Problem::Below(0.5), "Enter 0.5 or more."),
        (Problem::Above(10.0), "Enter 10 or less."),
        (Problem::NotEmail, "Enter an email address."),
        (Problem::Before("09:00".into()), "Pick 09:00 or later."),
        (
            Problem::After("2026-03-31".into()),
            "Pick 2026-03-31 or earlier.",
        ),
    ] {
        assert_eq!(p.text(), text);
    }
}

#[test]
fn required_reads_each_kind_of_field_in_its_own_way() {
    let src = r#"<View local={{ ok: false, on: false, stars: 0, plan: null, size: null, day: null, level: 0 }}>
<Form>
  <Checkbox bind={local.ok} label="I agree" required />
  <Switch bind={local.on} label="Alerts" required />
  <Rating bind={local.stars} required />
  <RadioGroup bind={local.plan} options={["a", "b"]} required />
  <SegmentedControl bind={local.size} options={["s", "m"]} required />
  <DatePicker bind={local.day} required />
  <Slider bind={local.level} />
</Form></View>"#;
    let rt = rt(src);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    let fields = rt.form_fields(form, &f);
    assert_eq!(fields.len(), 7);
    // All but the slider, which holds a number and has no rule.
    assert_eq!(rt.form_problems(form, &f).len(), 6);
    for (name, v) in [
        ("ok", Value::Bool(true)),
        ("on", Value::Bool(true)),
        ("stars", Value::Num(1.0)),
        ("plan", Value::str("a")),
        ("size", Value::str("m")),
        ("day", Value::str("2026-12-06")),
    ] {
        put(&rt, name, v);
    }
    assert!(rt.form_problems(form, &f).is_empty());

    // A reset puts every kind back.
    put(&rt, "level", Value::Num(40.0));
    rt.reset(form, &f);
    assert_eq!(rt.form_problems(form, &f).len(), 6);
    assert_eq!(rt.get(&["local".into(), "level".into()]), Value::Num(0.0));
}

#[test]
fn limits_that_are_no_numbers_and_disabled_fields_are_ignored() {
    let src = r#"<View local={{ a: "abc", b: "", n: 5, x: "abc" }}>
<Form>
  <TextField bind={local.a} minLength="many" maxLength={-1} />
  <TextField bind={local.b} required disabled />
  <NumberInput bind={local.n} min="NaN" max={1 / 0} />
  <TextField bind={local.x} maxLength="2" />
</Form></View>"#;
    let rt = rt(src);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField", 2)]);
}

#[test]
fn fields_under_else_are_checked_only_while_their_branch_shows() {
    let src = r#"<View local={{ team: false, name: "", org: "" }}>
<Form>
  <If when={local.team}><TextField bind={local.org} required /></If>
  <Else><TextField bind={local.name} required /></Else>
</Form></View>"#;
    let rt = rt(src);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField", 1)]);
    put(&rt, "team", Value::Bool(true));
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "TextField", 0)]);
}

#[test]
fn a_time_is_hours_and_minutes_on_the_24_hour_clock() {
    for (text, minutes) in [
        ("09:30", Some(570)),
        ("9:30", Some(570)),
        ("9:5", Some(545)),
        ("00:00", Some(0)),
        ("23:59", Some(1439)),
        (" 09:30 ", Some(570)),
        // Seconds are read and dropped.
        ("09:30:15", Some(570)),
        ("09:30:59", Some(570)),
        ("09:30:60", None),
        ("24:00", None),
        ("09:60", None),
        ("09:30:1", None),
        ("09:30:", None),
        ("09:30:15:00", None),
        ("", None),
        ("09", None),
        ("009:30", None),
        ("ab:cd", None),
        ("+9:30", None),
        ("-1:30", None),
        ("9 :30", None),
        ("\u{663}:30", None),
    ] {
        assert_eq!(parse_time(text), minutes, "{text:?}");
    }
    for (minutes, text) in [
        (0, "00:00"),
        (570, "09:30"),
        (1439, "23:59"),
        (1440, "00:00"),
        (1500, "01:00"),
        (u32::MAX, "04:15"),
    ] {
        assert_eq!(format_time(minutes), text);
    }
}

fn record(start: Value, end: Value) -> Value {
    let both = [("start".to_string(), start), ("end".to_string(), end)];
    Value::map(both.into_iter().collect())
}

#[test]
fn a_day_is_a_date_or_text_and_a_span_runs_forward() {
    let day = Value::str;
    let march = |d: u32| views_expr::parse_date(&format!("2026-03-{d:02}")).expect("day");
    assert_eq!(day_of(&Value::Date(5)), Some(5));
    assert_eq!(day_of(&day("2026-03-04")), Some(march(4)));
    assert_eq!(day_of(&day(" 2026-03-04 ")), Some(march(4)));
    assert_eq!(
        day_of(&day("0001-01-01")),
        views_expr::parse_date("0001-01-01")
    );
    assert_eq!(
        day_of(&day("9999-12-31")),
        views_expr::parse_date("9999-12-31")
    );
    for none in [
        day("2026-02-30"),
        day("soon"),
        Value::Num(5.0),
        Value::Null,
        Value::Bool(true),
        // Days no calendar holds.
        Value::Date(i64::MAX),
        Value::Date(i64::MIN),
        Value::Date(views_expr::parse_date("9999-12-31").expect("day") + 1),
    ] {
        assert_eq!(day_of(&none), None, "{none:?}");
    }

    let (a, b) = (Value::Date(march(2)), Value::Date(march(9)));
    assert_eq!(
        span_of(&record(a.clone(), b.clone())),
        Some((march(2), march(9)))
    );
    assert_eq!(
        span_of(&record(a.clone(), a.clone())),
        Some((march(2), march(2)))
    );
    let text = record(day("2026-03-02"), day("2026-03-09"));
    assert_eq!(span_of(&text), Some((march(2), march(9))));
    assert_eq!(
        span_of(&record(day("2026-03-02"), b.clone())),
        Some((march(2), march(9)))
    );
    for none in [
        record(b.clone(), a.clone()),
        record(a.clone(), Value::Null),
        record(a.clone(), day("soon")),
        record(a.clone(), Value::Date(i64::MAX)),
        Value::map([("start".to_string(), a.clone())].into_iter().collect()),
        Value::list(vec![a.clone(), b.clone()]),
        a,
        Value::Null,
    ] {
        assert_eq!(span_of(&none), None, "{none:?}");
    }
}

const PICKERS: &str = r#"<View local={{ t: null, lo: "08:00", hi: "18:00", d: null, r: null, tags: [], opt: null, optd: null, optt: [] }}>
<Form>
  <TimePicker bind={local.t} required />
  <TimePicker bind={local.lo} min="9:00" />
  <TimePicker bind={local.hi} max="17:00" />
  <DatePicker bind={local.d} required min="2026-03-01" max="2026-03-31" />
  <DatePicker bind={local.r} range required min="2026-03-01" max="2026-03-31" />
  <TagInput bind={local.tags} required />
  <TimePicker bind={local.opt} min="09:00" max="soon" />
  <DatePicker bind={local.optd} min="2026-03-01" />
  <TagInput bind={local.optt} max={1} />
</Form></View>"#;

fn nth_problem(rt: &Runtime, tag: &str, nth: usize) -> Option<Problem> {
    rt.field_problem(node(rt, tag, nth), &Frame::root())
}

#[test]
fn a_time_must_be_given_and_lie_between_min_and_max() {
    let rt = rt(PICKERS);
    let time = |rt: &Runtime, nth| nth_problem(rt, "TimePicker", nth);
    assert_eq!(time(&rt, 0), Some(Problem::Required));
    // Text that is no time is as good as none.
    put(&rt, "t", Value::str("late"));
    assert_eq!(time(&rt, 0), Some(Problem::Required));
    put(&rt, "t", Value::str("10:00"));
    assert_eq!(time(&rt, 0), None);
    // The limit is written as the picker stores a time.
    assert_eq!(time(&rt, 1), Some(Problem::Before("09:00".into())));
    put(&rt, "lo", Value::str("09:00"));
    assert_eq!(time(&rt, 1), None);
    assert_eq!(time(&rt, 2), Some(Problem::After("17:00".into())));
    put(&rt, "hi", Value::str("17:00:30"));
    assert_eq!(time(&rt, 2), None);
    // Not required: empty or no time breaks no rule; a limit that is no time is ignored.
    assert_eq!(time(&rt, 3), None);
    put(&rt, "opt", Value::str("noon"));
    assert_eq!(time(&rt, 3), None);
    put(&rt, "opt", Value::str("23:00"));
    assert_eq!(time(&rt, 3), None);
    put(&rt, "opt", Value::str("08:59"));
    assert_eq!(time(&rt, 3), Some(Problem::Before("09:00".into())));
}

#[test]
fn a_day_or_a_range_must_lie_between_min_and_max() {
    let rt = rt(PICKERS);
    let date = |rt: &Runtime, nth| nth_problem(rt, "DatePicker", nth);
    let day = Value::str;
    let (early, late) = (
        Problem::Before("2026-03-01".into()),
        Problem::After("2026-03-31".into()),
    );
    assert_eq!(
        (date(&rt, 0), date(&rt, 1)),
        (Some(Problem::Required), Some(Problem::Required))
    );
    for (v, want) in [
        (day("2026-02-28"), Some(early.clone())),
        (day("2026-04-01"), Some(late.clone())),
        (day("2026-03-01"), None),
        (
            Value::Date(views_expr::parse_date("2026-03-31").expect("day")),
            None,
        ),
        (Value::Num(3.0), Some(Problem::Required)),
        (Value::Date(i64::MAX), Some(Problem::Required)),
    ] {
        put(&rt, "d", v.clone());
        assert_eq!(date(&rt, 0), want, "{v:?}");
    }
    for (v, want) in [
        // A range that crosses either limit.
        (record(day("2026-02-27"), day("2026-03-03")), Some(early)),
        (record(day("2026-03-30"), day("2026-04-02")), Some(late)),
        (record(day("2026-03-01"), day("2026-03-31")), None),
        // A last day before the first, or one end only, is no range.
        (
            record(day("2026-03-09"), day("2026-03-02")),
            Some(Problem::Required),
        ),
        (
            record(day("2026-03-09"), Value::Null),
            Some(Problem::Required),
        ),
    ] {
        put(&rt, "r", v.clone());
        assert_eq!(date(&rt, 1), want, "{v:?}");
    }
    // Not required and empty breaks no rule; a day before min does.
    assert_eq!(date(&rt, 2), None);
    put(&rt, "optd", day("2026-01-01"));
    assert_eq!(date(&rt, 2), Some(Problem::Before("2026-03-01".into())));
}

#[test]
fn a_tag_list_must_not_be_empty_when_required() {
    let rt = rt(PICKERS);
    assert_eq!(nth_problem(&rt, "TagInput", 0), Some(Problem::Required));
    put(&rt, "tags", Value::list(vec![Value::str("a")]));
    assert_eq!(nth_problem(&rt, "TagInput", 0), None);
    // `max` is how many the field takes, not a rule.
    put(
        &rt,
        "optt",
        Value::list(vec![Value::str("a"), Value::str("b")]),
    );
    assert_eq!(nth_problem(&rt, "TagInput", 1), None);
}

#[test]
fn a_form_of_pickers_submits_once_each_rule_holds_and_resets() {
    let rt = rt(PICKERS);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert_eq!(rt.form_fields(form, &f).len(), 9);
    assert_eq!(rt.form_problems(form, &f).len(), 6);
    rt.submit(form, &f);
    assert!(rt.form_stopped(form, &f));
    for (name, v) in [
        ("t", Value::str("10:00")),
        ("lo", Value::str("09:30")),
        ("hi", Value::str("12:00")),
        ("d", Value::str("2026-03-04")),
        (
            "r",
            record(Value::str("2026-03-04"), Value::str("2026-03-06")),
        ),
        ("tags", Value::list(vec![Value::str("a")])),
    ] {
        put(&rt, name, v);
    }
    assert!(rt.form_problems(form, &f).is_empty());
    rt.submit(form, &f);
    assert!(!rt.form_stopped(form, &f));
    rt.reset(form, &f);
    let get = |name: &str| rt.get(&["local".into(), name.into()]);
    assert_eq!(
        (get("t"), get("lo"), get("r")),
        (Value::Null, Value::str("08:00"), Value::Null)
    );
    assert_eq!(get("tags"), Value::list(vec![]));
    assert_eq!(rt.form_problems(form, &f).len(), 6);
}
