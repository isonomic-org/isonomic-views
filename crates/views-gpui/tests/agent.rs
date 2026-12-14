// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The agent components of the conversation tier, in a hidden window: drawn with the
//! library's components when the host says the conversation tier, and as unknown tags when it
//! does not; their presses run the view's actions with the item as `event`.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{ElementId, test::TestWindowExt};
use views_expr::Value;
use views_runtime::{FixtureHost, Tier};

const SRC: &str = r#"<View version="0.1" local={{ plan: null, undone: null, picked: null, opened: null }}>
  <StepTrail title="Move the site" steps={[
    {title: "Copy the files", state: "done"},
    {title: "Point the name here", state: "running", status: "Waiting for the name servers"},
    {title: "Ask the owner", state: "waiting"},
    "Turn off the old host"
  ]} />
  <RecommendationCard options={[
    {label: "Team plan", reason: "Five seats cost less", confidence: "high"},
    {label: "Single plans", confidence: "low"}
  ]} onAccept={set(local.plan, event.label)} onUndo={set(local.undone, event.label)} />
  <ResultCarousel title="Flights" items={[
    {title: "Morning", meta: "Direct", price: "$120", rating: 4.5, action: "Pick"},
    {title: "Evening", price: "$90", rating: 9, badge: "Cheapest", action: "Pick"}
  ]} onAction={set(local.picked, event.title)} onOpen={set(local.opened, event.title)} />
</View>"#;

fn talk() -> FixtureHost {
    FixtureHost::default().in_tier(Tier::Conversation)
}

fn text(v: &str) -> Value {
    Value::str(v)
}

/// The id the library gives a named part of a component.
fn part(s: &mut Shown, tag: &str, name: &str) -> ElementId {
    ElementId::from((s.eid(tag, 0), name.to_string()))
}

fn drawn_in_a_conversation() {
    let mut s = Shown::with(SRC, talk());
    assert_eq!(
        s.shown("StepTrail", 0),
        "Copy the files\nPoint the name here\nAsk the owner\nTurn off the old host"
    );
    assert_eq!(s.shown("RecommendationCard", 0), "Team plan\nSingle plans");
    assert_eq!(s.shown("ResultCarousel", 0), "Morning\nEvening");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

fn unknown_outside_a_conversation() {
    let mut s = Shown::with(SRC, FixtureHost::default());
    for tag in ["StepTrail", "RecommendationCard", "ResultCarousel"] {
        let shown = s.shown(tag, 0);
        assert!(!shown.contains("Team plan"), "{tag}: {shown}");
        assert!(!shown.contains("Morning"), "{tag}: {shown}");
    }
    let codes = s.codes();
    assert_eq!(
        codes.iter().filter(|c| *c == "outside-tier").count(),
        3,
        "{codes:?}"
    );
}

fn accepting_runs_on_accept_with_the_option() {
    let mut s = Shown::with(SRC, talk());
    let accept = part(&mut s, "RecommendationCard", "accept");
    s.window(move |w, cx| w.click(accept, cx));
    s.frames();
    assert_eq!(s.local("plan"), text("Team plan"));
    let undo = part(&mut s, "RecommendationCard", "undo");
    s.window(move |w, cx| w.click(undo, cx));
    s.frames();
    assert_eq!(s.local("undone"), text("Team plan"));
}

fn a_card_button_runs_on_action_with_the_item() {
    let mut s = Shown::with(SRC, talk());
    let pick = part(&mut s, "ResultCarousel", "action-1");
    s.window(move |w, cx| w.click(pick, cx));
    s.frames();
    assert_eq!(s.local("picked"), text("Evening"));
    let open = part(&mut s, "ResultCarousel", "title-0");
    s.window(move |w, cx| w.click(open, cx));
    s.frames();
    assert_eq!(s.local("opened"), text("Morning"));
}

fn a_component_still_being_written_runs_nothing() {
    let cut = SRC.find("onAction").expect("the carousel's handler");
    // The carousel's own tag is still open: the source stops inside its props.
    let src = format!(
        "{} onAction={{set(local.picked, event.title)}}",
        &SRC[..cut]
    );
    let mut s = Shown::with(src, talk());
    let id = s.node("ResultCarousel", 0);
    assert!(!s.read(move |p, _| p.runtime().doc().nodes[&id].complete));
    assert_eq!(s.shown("ResultCarousel", 0), "Morning\nEvening");
    let pick = part(&mut s, "ResultCarousel", "action-0");
    s.window(move |w, cx| {
        if w.try_find(pick.clone()).is_some() {
            w.click(pick, cx);
        }
    });
    s.frames();
    assert_eq!(s.local("picked"), Value::Null);
}

fn main() {
    runner::run(
        "agent",
        &[
            ("drawn_in_a_conversation", drawn_in_a_conversation),
            (
                "unknown_outside_a_conversation",
                unknown_outside_a_conversation,
            ),
            (
                "accepting_runs_on_accept_with_the_option",
                accepting_runs_on_accept_with_the_option,
            ),
            (
                "a_card_button_runs_on_action_with_the_item",
                a_card_button_runs_on_action_with_the_item,
            ),
            (
                "a_component_still_being_written_runs_nothing",
                a_component_still_being_written_runs_nothing,
            ),
        ],
    );
}
