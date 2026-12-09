// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on the pickers: a month, a day with a time of day, and the limits that are written
//! as constants on a `TimePicker`, a `MonthPicker` and a `TagInput`.

use views_catalog::{check, component};
use views_ir::Severity;

fn view(body: &str) -> String {
    format!(
        r#"<View version="0.1" local={{{{ at: "09:30", month: "2027-03", send: null, days: null, tags: [], n: 2, on: true }}}}>{body}</View>"#
    )
}

fn codes(body: &str) -> Vec<String> {
    let found = check(&view(body)).diagnostics;
    found.into_iter().map(|d| d.code).collect()
}

/// The message and the hint of the one thing wrong with `body`.
fn said(body: &str) -> (String, String) {
    let mut found = check(&view(body)).diagnostics;
    assert_eq!(found.len(), 1, "{body}: {found:?}");
    let d = found.remove(0);
    (d.message, d.hint.unwrap_or_default())
}

#[test]
fn a_month_picker_is_a_field_with_limits() {
    let c = component("MonthPicker").expect("MonthPicker");
    for prop in [
        "bind",
        "label",
        "description",
        "required",
        "error",
        "placeholder",
        "min",
        "max",
        "disabled",
        "onChange",
    ] {
        assert!(c.props.iter().any(|p| p.name == prop), "{prop}");
    }
    for ok in [
        r#"<MonthPicker bind={local.month} />"#,
        r#"<MonthPicker bind={local.month} label="Month" min="2026-07" max="2027-06" required />"#,
        r#"<MonthPicker bind={local.month} min="2026-07-15" max={today()} placeholder="Any month" />"#,
        r#"<MonthPicker bind={local.month} min="" error={local.month < "2027-01" ? "Too early." : null} onChange={set(local.n, 1)} />"#,
        r#"<Form><MonthPicker bind={local.month} required disabled={local.on} /><Button type="submit">Go</Button></Form>"#,
        r#"<Text>{formatDate(local.month, "MMMM yyyy")}</Text>"#,
    ] {
        assert!(codes(ok).is_empty(), "{ok}: {:?}", codes(ok));
    }
    for (bad, code) in [
        (
            r#"<MonthPicker bind={local.month} min="March" />"#,
            "bad-value",
        ),
        (
            r#"<MonthPicker bind={local.month} max="2027-13" />"#,
            "bad-value",
        ),
        (
            r#"<MonthPicker bind={local.month} max="2027-3" />"#,
            "bad-value",
        ),
        (
            r#"<MonthPicker bind={local.month} min="03/2027" />"#,
            "bad-value",
        ),
        (r#"<MonthPicker bind="month" />"#, "bad-value"),
        (
            r#"<MonthPicker bind={local.month} range />"#,
            "unknown-prop",
        ),
        (
            r#"<MonthPicker bind={local.month}>March</MonthPicker>"#,
            "invalid-child",
        ),
    ] {
        assert_eq!(codes(bad), [code], "{bad}");
    }
    assert_eq!(
        codes(r#"<MonthPicker bind={local.month} min="soon" max="later" />"#),
        ["bad-value", "bad-value"]
    );
    let (message, hint) = said(r#"<MonthPicker bind={local.month} min="March" />"#);
    assert_eq!(message, "min: 'March' is not a month");
    assert!(hint.contains("YYYY-MM"), "{hint}");
}

#[test]
fn a_date_picker_takes_a_time_of_day() {
    let c = component("DatePicker").expect("DatePicker");
    for prop in ["time", "hours", "range", "min", "max"] {
        assert!(c.props.iter().any(|p| p.name == prop), "{prop}");
    }
    for ok in [
        r#"<DatePicker time bind={local.send} />"#,
        r#"<DatePicker time hours="12" bind={local.send} min="2027-04-01T08:00" max="2027-04-30" />"#,
        r#"<DatePicker time={local.on} bind={local.send} required />"#,
        r#"<DatePicker time="false" range bind={local.days} />"#,
        r#"<DatePicker time={local.on} range bind={local.days} />"#,
        r#"<Text>{formatTime(local.send, "h:mm a") + formatTime(local.at)}</Text>"#,
    ] {
        assert!(codes(ok).is_empty(), "{ok}: {:?}", codes(ok));
    }
    for (bad, code) in [
        (
            r#"<DatePicker time hours="13" bind={local.send} />"#,
            "bad-value",
        ),
        (
            r#"<DatePicker time="yes" bind={local.send} />"#,
            "bad-value",
        ),
        (
            r#"<DatePicker time bind={local.send} min="9am" />"#,
            "bad-value",
        ),
        (
            r#"<DatePicker time bind={local.send} step={15} />"#,
            "unknown-prop",
        ),
    ] {
        assert_eq!(codes(bad), [code], "{bad}");
    }
    // A range picks days only: `time` beside it is pointed out, and the view still stands.
    let r = check(&view(r#"<DatePicker time range bind={local.days} />"#));
    assert!(r.ok, "{:?}", r.diagnostics);
    assert_eq!(r.diagnostics.len(), 1);
    assert_eq!(r.diagnostics[0].severity, Severity::Warning);
    assert!(r.diagnostics[0].message.starts_with("time:"));
}

#[test]
fn a_time_limit_must_read_as_a_time_of_day() {
    for ok in [
        r#"<TimePicker bind={local.at} min="09:00" max="17:30" />"#,
        r#"<TimePicker bind={local.at} min="9:00" max="23:59:59" />"#,
        r#"<TimePicker bind={local.at} min="9am" max="5:30 PM" />"#,
        r#"<TimePicker bind={local.at} min="12 am" max="12pm" />"#,
        r#"<TimePicker bind={local.at} min="" />"#,
        // A computed limit is read when the field is checked.
        r#"<TimePicker bind={local.at} min={local.on ? "09:00" : "soon"} />"#,
    ] {
        assert!(codes(ok).is_empty(), "{ok}: {:?}", codes(ok));
    }
    for bad in [
        r#"<TimePicker bind={local.at} min="9 o'clock" />"#,
        r#"<TimePicker bind={local.at} min="9" />"#,
        r#"<TimePicker bind={local.at} max="24:00" />"#,
        r#"<TimePicker bind={local.at} max="17.30" />"#,
        r#"<TimePicker bind={local.at} max="13pm" />"#,
        r#"<TimePicker bind={local.at} min="noon" />"#,
        r#"<TimePicker bind={local.at} min="2027-03-14T09:00" />"#,
    ] {
        assert_eq!(codes(bad), ["bad-value"], "{bad}");
    }
    assert_eq!(
        codes(r#"<TimePicker bind={local.at} min="early" max="late" />"#),
        ["bad-value", "bad-value"]
    );
    let (message, hint) = said(r#"<TimePicker bind={local.at} max="5 in the afternoon" />"#);
    assert_eq!(message, "max: '5 in the afternoon' is not a time of day");
    assert!(
        hint.contains("\"17:30\"") && hint.contains("\"5:30 PM\""),
        "{hint}"
    );
    assert!(!check(&view(r#"<TimePicker bind={local.at} min="9" />"#)).ok);
}

#[test]
fn the_most_tags_is_a_whole_number() {
    for ok in [
        r#"<TagInput bind={local.tags} max={5} />"#,
        r#"<TagInput bind={local.tags} max="5" />"#,
        r#"<TagInput bind={local.tags} max={0} />"#,
        r#"<TagInput bind={local.tags} max={local.n} />"#,
        r#"<TagInput bind={local.tags} max={local.n - 3.5} />"#,
    ] {
        assert!(codes(ok).is_empty(), "{ok}: {:?}", codes(ok));
    }
    for bad in [
        r#"<TagInput bind={local.tags} max={2.5} />"#,
        r#"<TagInput bind={local.tags} max="2.5" />"#,
        r#"<TagInput bind={local.tags} max={-1} />"#,
        r#"<TagInput bind={local.tags} max="-3" />"#,
    ] {
        assert_eq!(codes(bad), ["bad-value"], "{bad}");
    }
    let (message, hint) = said(r#"<TagInput bind={local.tags} max={2.5} />"#);
    assert_eq!(message, "max: 2.5 is not a number of tags");
    assert!(hint.contains("whole number"), "{hint}");
}

#[test]
fn the_guide_and_the_schema_know_the_new_pickers() {
    let guide = views_catalog::authoring_guide(&[]);
    assert!(guide.contains("<MonthPicker"), "month picker in the guide");
    assert!(guide.contains("<DatePicker time"), "time in the guide");
    let schema = views_catalog::json_schema().to_string();
    assert!(schema.contains("MonthPicker"));
}
