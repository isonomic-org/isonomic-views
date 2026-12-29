// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Timeline`, `Calendar`, `Board` and `FollowUps` in a hidden window: what they show, the
//! month a calendar steps to, the days and events it reports, the moves a board writes, and
//! the follow-up a press sends.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use std::rc::Rc;
use ui::{ElementId, test::TestWindowExt};
use views_expr::{Value, parse_date};
use views_runtime::Tier;

fn text(v: &str) -> Value {
    Value::str(v)
}

/// The element of part `part` of the `nth` node with this tag.
fn part(s: &mut Shown, tag: &str, nth: usize, part: &str) -> ElementId {
    let id = s.node(tag, nth);
    let part = part.to_string();
    s.read(move |p, _| p.part_id(id, &part))
}

fn click(s: &mut Shown, id: ElementId) {
    s.window(move |w, cx| w.click(id, cx));
    s.frames();
}

fn day(iso: &str) -> i64 {
    parse_date(iso).expect("a day")
}

const TIMELINE: &str = r#"<View version="0.1" local={{ newest: false }}>
  <Timeline reverse={local.newest} items={[
    {time: "2026-11-05", title: "Placed", body: "Paid by card"},
    "Packed",
    {time: "Today, 14:20", title: "Delivered", tone: "success"}
  ]} />
  <Timeline items={[]} empty="Nothing yet" />
</View>"#;

fn a_timeline_shows_its_events_in_order_and_reversed() {
    let mut s = Shown::of(TIMELINE);
    assert_eq!(s.shown("Timeline", 0), "Placed\nPacked\nDelivered");
    s.set("local.newest", Value::Bool(true));
    s.frames();
    assert_eq!(s.shown("Timeline", 0), "Delivered\nPacked\nPlaced");
    assert_eq!(s.shown("Timeline", 1), "");
    let d: Vec<String> = s.diagnostics().iter().map(|d| d.message.clone()).collect();
    assert!(d.is_empty(), "{d:?}");
}

const CALENDAR: &str = r#"<View version="0.1" local={{ month: "2026-11", picked: null, day: null }}>
  <Calendar bind={local.month} events={[
    {date: "2026-11-03", title: "Planning"},
    {date: "2026-11-03", title: "Review"},
    {date: "2026-11-03", title: "Sync"},
    {date: "2026-11-18", title: "Release", tone: "success"},
    {title: "No day"}
  ]} onEventClick={set(local.picked, event.title)} onDayClick={set(local.day, event)} />
  <Calendar month="2026-04" />
</View>"#;

fn a_calendar_steps_months_through_its_bind() {
    let mut s = Shown::of(CALENDAR);
    assert_eq!(s.shown("Calendar", 0), "November 2026");
    let next = part(&mut s, "Calendar", 0, "caln");
    click(&mut s, next);
    assert_eq!(s.local("month"), text("2026-12"));
    assert_eq!(s.shown("Calendar", 0), "December 2026");
    let prev = part(&mut s, "Calendar", 0, "calp");
    click(&mut s, prev.clone());
    click(&mut s, prev);
    assert_eq!(s.local("month"), text("2026-10"));
    // Without a bind, the month a reader steps to is kept by the calendar.
    assert_eq!(s.shown("Calendar", 1), "April 2026");
    let next = part(&mut s, "Calendar", 1, "caln");
    click(&mut s, next);
    assert_eq!(s.shown("Calendar", 1), "May 2026");
}

fn a_calendar_reports_days_and_events() {
    let mut s = Shown::of(CALENDAR);
    let d = day("2026-11-18");
    let cell = part(&mut s, "Calendar", 0, &format!("cald{d}_"));
    click(&mut s, cell);
    assert_eq!(s.local("day"), Value::Date(d));
    // An event's press is the event's, not its day's.
    s.set("local.day", Value::Null);
    let ev = part(&mut s, "Calendar", 0, "cale0_");
    click(&mut s, ev);
    assert_eq!(s.local("picked"), text("Planning"));
    assert_eq!(s.local("day"), Value::Null);
    // Two events of a day are written; the third is counted.
    let third = part(&mut s, "Calendar", 0, "cale2_");
    s.window(move |w, _| assert!(w.try_find(third).is_none(), "a third event is not drawn"));
}

fn a_calendar_starts_on_today_s_month() {
    // 2027-02-10, noon UTC.
    let noon = day("2027-02-10") as f64 * 86_400.0 + 43_200.0;
    let src = r#"<View version="0.1"><Calendar weekStart="sunday" /></View>"#;
    let mut s = Shown::with(src, FixtureHost::default().with_time(noon, 0));
    assert_eq!(s.shown("Calendar", 0), "February 2027");
}

/// Given a German reader, when a calendar is drawn, then its title and the days a screen
/// reader hears are in German.
fn a_calendar_names_its_month_and_days_in_the_readers_language() {
    let noon = day("2027-02-10") as f64 * 86_400.0 + 43_200.0;
    let src = r#"<View version="0.1"><Calendar /></View>"#;
    let ctx = views_runtime::HostContext::default().with_locale("de-DE");
    let host = FixtureHost::default().with_time(noon, 0).with_context(ctx);
    let mut s = Shown::with(src, host);
    assert_eq!(s.shown("Calendar", 0), "Februar 2027");
    let d = day("2027-02-10");
    let cell = part(&mut s, "Calendar", 0, &format!("cald{d}_"));
    let said = s.window(move |w, _| w.try_find(cell).and_then(|e| e.label().map(str::to_string)));
    assert_eq!(said.as_deref(), Some("Mittwoch, 10. Februar 2027"));
}

const BOARD: &str = r#"<View version="0.1" local={{ moved: null, open: null }} shared={{ tasks: [
  {id: "a", title: "Write", column: "todo"},
  {id: "b", title: "Build", column: "doing"},
  {id: "c", title: "Test", column: "todo"},
  {id: "d", title: "Ship", column: "done"}
] }}>
  <Board columns={["todo", "doing", {key: "done", label: "Done"}]} bind={shared.tasks} onMove={set(local.moved, event.card.id + ">" + event.to + "@" + event.index)} onCardClick={set(local.open, event.id)} />
</View>"#;

fn order(s: &mut Shown) -> Vec<String> {
    let tasks = s.get("shared.tasks");
    (tasks.as_list().unwrap_or(&[]).iter())
        .map(|t| {
            format!(
                "{}:{}",
                t.field("id").to_text(),
                t.field("column").to_text()
            )
        })
        .collect()
}

fn a_board_counts_its_columns() {
    let mut s = Shown::of(BOARD);
    assert_eq!(s.shown("Board", 0), "todo: 2\ndoing: 1\nDone: 1");
    let d: Vec<String> = s.diagnostics().iter().map(|d| d.message.clone()).collect();
    assert!(d.is_empty(), "{d:?}");
}

fn alt_and_an_arrow_move_the_focused_card() {
    let mut s = Shown::of(BOARD);
    let card = part(&mut s, "Board", 0, "bdk0_");
    click(&mut s, card);
    assert_eq!(s.local("open"), text("a"));
    s.window(|w, cx| w.press("alt-right", cx));
    s.frames();
    assert_eq!(order(&mut s), ["b:doing", "a:doing", "c:todo", "d:done"]);
    assert_eq!(s.local("moved"), text("a>doing@1"));
    // The focus stays with the card, now second in the list.
    s.window(|w, cx| w.press("alt-up", cx));
    s.frames();
    assert_eq!(order(&mut s), ["a:doing", "b:doing", "c:todo", "d:done"]);
    assert_eq!(s.shown("Board", 0), "todo: 1\ndoing: 2\nDone: 1");
}

fn a_dragged_card_lands_where_it_is_dropped() {
    let mut s = Shown::of(BOARD);
    // Dropped on a card, a card goes before it.
    let card = part(&mut s, "Board", 0, "bdk2_");
    let ship = part(&mut s, "Board", 0, "bdk3_");
    s.window(move |w, cx| w.drag_to(card, ship, cx));
    s.frames();
    assert_eq!(order(&mut s), ["a:todo", "b:doing", "c:done", "d:done"]);
    assert_eq!(s.local("moved"), text("c>done@0"));
    // Dropped on a column, in that column.
    let card = part(&mut s, "Board", 0, "bdk0_");
    let doing = part(&mut s, "Board", 0, "bdc1_");
    s.window(move |w, cx| w.drag_to(card, doing, cx));
    s.frames();
    assert!(order(&mut s).contains(&"a:doing".to_string()));
    assert!(s.local("moved").to_text().starts_with("a>doing@"));
}

const LONG_BOARD: &str = r#"<View version="0.1" local={{ moved: null }}>
  <Board columns={["todo", "doing"]} bind={shared.tasks} onMove={set(local.moved, event.to)} />
</View>"#;

/// Another viewer left more cards in the shared list than this pane may draw: a move must not
/// write back only the cards drawn.
fn a_move_never_drops_the_cards_past_the_list_limit() {
    let card = |id: &str| {
        Value::empty_map()
            .with_path(&["id"], text(id))
            .with_path(&["title"], text(id))
            .with_path(&["column"], text("todo"))
    };
    let store = MemoryStore::handle();
    let tasks = Value::list(["a", "b", "c", "d"].map(card).to_vec());
    store.borrow_mut().set(&["tasks".to_string()], tasks);
    let limits = views_gpui::Limits::default().with_max_list(3);
    let host = Rc::new(FixtureHost::default());
    let mut s = Shown::open_in(LONG_BOARD, host, store, limits, 600.);
    let first = part(&mut s, "Board", 0, "bdk0_");
    click(&mut s, first);
    s.window(|w, cx| w.press("alt-right", cx));
    s.frames();
    assert_eq!(order(&mut s), ["a:todo", "b:todo", "c:todo", "d:todo"]);
    assert_eq!(s.local("moved"), Value::Null);
}

const FOLLOW: &str = r#"<View version="0.1" local={{ next: null }}>
  <FollowUps title="Ask next" items={["Compare plans", {title: "Yearly cost", prompt: "What does it cost a year?"}, ""]} onSelect={set(local.next, event)} />
</View>"#;

fn follow_ups_send_their_text_in_a_conversation() {
    let mut s = Shown::with(FOLLOW, FixtureHost::default().in_tier(Tier::Conversation));
    assert_eq!(s.shown("FollowUps", 0), "Compare plans\nYearly cost");
    let eid = s.eid("FollowUps", 0);
    let chip = ElementId::from((eid, "chip-1".to_string()));
    s.window(move |w, cx| w.click(chip, cx));
    s.frames();
    assert_eq!(s.local("next"), text("What does it cost a year?"));
}

fn follow_ups_are_not_drawn_outside_a_conversation() {
    let mut s = Shown::of(FOLLOW);
    assert!(!s.shown("FollowUps", 0).contains("Compare"));
}

fn main() {
    runner::run(
        "data_views",
        &[
            (
                "a_timeline_shows_its_events_in_order_and_reversed",
                a_timeline_shows_its_events_in_order_and_reversed,
            ),
            (
                "a_calendar_steps_months_through_its_bind",
                a_calendar_steps_months_through_its_bind,
            ),
            (
                "a_calendar_reports_days_and_events",
                a_calendar_reports_days_and_events,
            ),
            (
                "a_calendar_names_its_month_and_days_in_the_readers_language",
                a_calendar_names_its_month_and_days_in_the_readers_language,
            ),
            (
                "a_calendar_starts_on_today_s_month",
                a_calendar_starts_on_today_s_month,
            ),
            ("a_board_counts_its_columns", a_board_counts_its_columns),
            (
                "alt_and_an_arrow_move_the_focused_card",
                alt_and_an_arrow_move_the_focused_card,
            ),
            (
                "a_dragged_card_lands_where_it_is_dropped",
                a_dragged_card_lands_where_it_is_dropped,
            ),
            (
                "a_move_never_drops_the_cards_past_the_list_limit",
                a_move_never_drops_the_cards_past_the_list_limit,
            ),
            (
                "follow_ups_send_their_text_in_a_conversation",
                follow_ups_send_their_text_in_a_conversation,
            ),
            (
                "follow_ups_are_not_drawn_outside_a_conversation",
                follow_ups_are_not_drawn_outside_a_conversation,
            ),
        ],
    );
}
