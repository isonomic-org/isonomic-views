// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The host's context: the reader's locale and zone reach every format, the `host` scope
//! says them to the view, and a change is seen in the next frame.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    Effect, FixtureHost, Frame, HostContext, MemoryStore, Runtime, Value, WORDS, english_word,
};

/// 2026-11-14 23:30:00 UTC.
const T0: f64 = 1_794_699_000.0;

const VIEW: &str = r##"<View>
  <Text>{number(1234.5, 1)}</Text>
  <Text>{currency(-5, "EUR")}</Text>
  <Text>{formatDate(date(2027, 3, 14), "long")}</Text>
  <Text>{plural(3, {one: "# plik", few: "# pliki", many: "# plików", other: "# pliku"})}</Text>
  <Text>{formatDateTime(now(), "HH:mm zzzz")}</Text>
  <Text>{host.locale} {host.language} {host.dark} {host.timeZone}</Text>
  <Text>{relativeTime(now() - 120)}</Text>
</View>"##;

fn rt(src: &str, host: Rc<FixtureHost>) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn texts(rt: &Runtime) -> Vec<String> {
    let ids: Vec<NodeId> = (rt.doc().preorder().into_iter())
        .filter(|id| rt.doc().nodes[id].tag == "Text")
        .collect();
    ids.into_iter()
        .map(|id| rt.text(id, &Frame::root()))
        .collect()
}

fn frame(rt: &Runtime) -> Vec<Effect> {
    rt.tick()
}

#[test]
fn without_a_locale_the_view_is_written_in_english() {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = rt(VIEW, host);
    frame(&rt);
    assert_eq!(
        texts(&rt),
        [
            "1,234.5",
            "-€5.00",
            "March 14, 2027",
            "3 pliku",
            "23:30 GMT",
            "en en false",
            "2 minutes ago",
        ]
    );
}

#[test]
fn the_hosts_locale_and_zone_reach_every_format_and_a_change_is_seen_next_frame() {
    let ctx = HostContext::default()
        .with_locale("pl-PL")
        .with_time_zone("Europe/Warsaw");
    let host = Rc::new(FixtureHost::default().with_time(T0, 60).with_context(ctx));
    let rt = rt(VIEW, host.clone());
    frame(&rt);
    assert_eq!(
        texts(&rt),
        [
            "1234,5",
            "-5,00\u{a0}€",
            "14 marca 2027",
            "3 pliki",
            "00:30 Europe/Warsaw",
            "pl-PL pl false Europe/Warsaw",
            "2 minuty temu",
        ]
    );
    // The reader switches to German and moves to New York while the view is open.
    host.set_context(
        HostContext::default()
            .with_locale("de-DE")
            .with_time_zone("America/New_York")
            .with_dark(true),
    );
    host.time.set(Some(views_runtime::Time::new(T0, -300)));
    frame(&rt);
    let t = texts(&rt);
    assert_eq!(t[0], "1.234,5");
    assert_eq!(t[2], "14. März 2027");
    assert_eq!(t[4], "18:30 America/New_York");
    assert_eq!(t[5], "de-DE de true America/New_York");
    assert_eq!(t[6], "vor 2 Minuten");
}

#[test]
fn a_locale_without_data_falls_back_to_english() {
    let host = Rc::new(
        FixtureHost::default()
            .with_time(T0, 0)
            .with_context(HostContext::default().with_locale("tlh-QS")),
    );
    let rt = rt(VIEW, host);
    frame(&rt);
    let t = texts(&rt);
    assert_eq!(t[0], "1,234.5");
    assert_eq!(t[5], "tlh-QS en false");
}

#[test]
fn the_host_scope_follows_what_the_renderer_shows_and_cannot_be_written() {
    let src = r#"<View>
  <Text>{host.dark} {host.textScale} {host.reducedMotion}</Text>
  <Button onClick={set(host.dark, true)}>Go</Button>
</View>"#;
    let host = Rc::new(FixtureHost::default());
    let rt = rt(src, host.clone());
    frame(&rt);
    assert_eq!(texts(&rt), ["false 1 false"]);
    rt.shown_as(true, 2.0, true);
    assert_eq!(texts(&rt), ["true 2 true"]);
    // The host's own word wins over what the renderer shows.
    host.set_context(HostContext::default().with_dark(false));
    frame(&rt);
    assert_eq!(texts(&rt), ["false 2 true"]);
    let button = (rt.doc().preorder().into_iter())
        .find(|id| rt.doc().nodes[id].tag == "Button")
        .unwrap_or_default();
    let _ = rt.dispatch(button, "onClick", &Frame::root(), Value::Null);
    assert_eq!(texts(&rt), ["false 2 true"], "host is read-only");
}

#[test]
fn the_engines_words_come_from_the_host_with_english_for_the_rest() {
    let host = Rc::new(
        FixtureHost::default().with_context(
            HostContext::default()
                .with_word("table.empty", "Keine Zeilen.")
                .with_word("close", " "),
        ),
    );
    let rt = rt("<View />", host);
    frame(&rt);
    let w = rt.words();
    assert_eq!(w.get("table.empty"), "Keine Zeilen.");
    assert_eq!(w.get("close"), "Close", "a blank translation keeps English");
    assert_eq!(w.get("chart.empty"), "No data");
    assert_eq!(english_word("nope"), "nope");
    assert!(WORDS.iter().all(|(k, t)| !k.is_empty() && !t.is_empty()));
}

#[test]
fn a_required_field_says_the_hosts_word() {
    let host = Rc::new(
        FixtureHost::default()
            .with_context(HostContext::default().with_word("field.required", "Pflichtfeld.")),
    );
    let rt = rt(
        r#"<View local={{name: ""}}><TextField bind={local.name} required /></View>"#,
        host,
    );
    frame(&rt);
    let field = (rt.doc().preorder().into_iter())
        .find(|id| rt.doc().nodes[id].tag == "TextField")
        .unwrap_or_default();
    assert_eq!(
        rt.field_line(field, &Frame::root()).as_deref(),
        Some("Pflichtfeld.")
    );
    assert_eq!(
        views_runtime::page_text_in(&views_runtime::page(25, 10, 1), 25, "von"),
        "11–20 von 25"
    );
}

#[test]
fn a_text_scale_that_is_not_a_number_is_left_open_and_others_are_held_in_range() {
    let src = "<View><Text>{host.textScale}</Text></View>";
    let host = Rc::new(
        FixtureHost::default().with_context(HostContext::default().with_text_scale(f32::NAN)),
    );
    let rt = rt(src, host.clone());
    frame(&rt);
    let first = rt.context();
    assert_eq!(first.text_scale, None);
    frame(&rt);
    // The same context each frame, so nothing that reads it is worked out again.
    assert_eq!(rt.context(), first);
    assert_eq!(texts(&rt), ["1"]);
    host.set_context(HostContext::default().with_text_scale(5.0));
    frame(&rt);
    assert_eq!(texts(&rt), ["3"], "the scale actually shown");
    host.set_context(HostContext::default().with_text_scale(f32::INFINITY));
    frame(&rt);
    assert_eq!(rt.context().text_scale, None);
}

#[test]
fn a_language_without_data_keeps_its_plural_rule() {
    let src = "<View><Text>{plural(3, {one: 'o', two: 't', few: 'f', other: 'x'})} {number(1234.5, 1)}</Text></View>";
    let host =
        Rc::new(FixtureHost::default().with_context(HostContext::default().with_locale("ar-EG")));
    let rt = rt(src, host);
    frame(&rt);
    assert_eq!(texts(&rt), ["3 f 1,234.5"]);
}
