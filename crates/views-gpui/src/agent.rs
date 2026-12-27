// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The agent components of the conversation tier, drawn with the library's extra components:
//! `StepTrail`, `RecommendationCard`, `ResultCarousel` and `FollowUps` (in `follow_ups.rs`).
//! They are drawn only when the host says the conversation tier; elsewhere they are unknown
//! tags, except `FollowUps`, which is drawn as nothing. None of them is given a way to
//! approve or decline: a step never waits for a person here.
//!
//! While a component's source is still arriving it is drawn in its writing state, at the size
//! its text will give it, and nothing in it can be pressed.

use ui::{
    AnyElement, App, Context, IntoElement, SharedString, Styled, WeakEntity, Window,
    extra::{
        recommendation_card::{Confidence, RecommendationCard, RecommendationOption},
        result_carousel::{ResultCarousel, ResultItem},
        step_trail::{StepTrail, TrailState, TrailStep},
    },
};
use views_expr::Value;
use views_ir::{Node, NodeId};
use views_runtime::Frame;

use crate::ViewPane;

/// The tags drawn here.
pub(crate) const AGENT_TAGS: &[&str] = &[
    "StepTrail",
    "RecommendationCard",
    "ResultCarousel",
    "FollowUps",
];

/// A record's field as text; a text item is its own `title` (or `label`).
pub(crate) fn text(item: &Value, key: &str) -> String {
    match item {
        Value::Map(_) => item.field(key).to_text(),
        Value::Str(s) if matches!(key, "title" | "label") => s.to_string(),
        _ => String::new(),
    }
}

/// A record's field as text, or nothing when it is empty.
fn some(item: &Value, key: &str) -> Option<String> {
    Some(text(item, key)).filter(|t| !t.trim().is_empty())
}

fn step_state(word: &str) -> TrailState {
    match word {
        "done" => TrailState::Done,
        "running" => TrailState::Running,
        "failed" => TrailState::Failed,
        // A step that waits for a person, or was declined by one, is the app's to show.
        _ => TrailState::Pending,
    }
}

fn confidence(word: &str) -> Confidence {
    match word {
        "low" => Confidence::Low,
        "medium" => Confidence::Medium,
        "high" => Confidence::High,
        _ => Confidence::Unknown,
    }
}

/// A handler for the library's components, which report an item by its id (here, its
/// position): runs the event prop with that item of the list prop as `event`.
fn reporter(
    pane: WeakEntity<ViewPane>,
    id: NodeId,
    list: &'static str,
    prop: &'static str,
    frame: Frame,
) -> impl Fn(&SharedString, &mut Window, &mut App) + 'static {
    move |at, _, cx| {
        let Ok(at) = at.parse::<usize>() else { return };
        let _ = pane.update(cx, |this, cx| {
            let items = this.rt.eval(id, list, &frame);
            if let Some(item) = items.as_list().and_then(|l| l.get(at)).cloned() {
                this.fire(id, prop, &frame, item, cx);
            }
        });
    }
}

impl ViewPane {
    /// The items of a list prop, at most the list limit of them.
    pub(crate) fn agent_items(&self, id: NodeId, prop: &str, frame: &Frame) -> Vec<Value> {
        let max = self.rt.limits().max_list;
        let items = self.rt.eval(id, prop, frame);
        items
            .as_list()
            .unwrap_or(&[])
            .iter()
            .take(max)
            .cloned()
            .collect()
    }

    pub(crate) fn agent(&mut self, n: &Node, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let id = n.id;
        let writing = !n.complete;
        let eid = self.eid(id, frame);
        let pane = cx.entity().downgrade();
        match n.tag.as_str() {
            "StepTrail" => {
                let steps = self.agent_items(id, "steps", frame);
                let mut trail = StepTrail::new(eid).writing(writing);
                if let Some(t) = self.s(id, "title", frame) {
                    trail = trail.title(t);
                }
                let mut words = vec![];
                for (i, s) in steps.iter().enumerate() {
                    let title = text(s, "title");
                    words.push(title.clone());
                    let mut step =
                        TrailStep::new(i.to_string(), title).state(step_state(&text(s, "state")));
                    if let Some(line) = some(s, "status") {
                        step = step.status(line);
                    }
                    trail = trail.step(step);
                }
                self.note(id, frame, &words.join("\n"));
                trail.w_full().into_any_element()
            }
            "RecommendationCard" => {
                let options = self.agent_items(id, "options", frame);
                let mut card = RecommendationCard::new(eid).writing(writing);
                if let Some(t) = self.s(id, "title", frame) {
                    card = card.title(t);
                }
                let mut words = vec![];
                for (i, o) in options.iter().enumerate() {
                    let label = text(o, "label");
                    words.push(label.clone());
                    card = card.option(
                        RecommendationOption::new(i.to_string(), label)
                            .reason(text(o, "reason"))
                            .confidence(confidence(&text(o, "confidence"))),
                    );
                }
                self.note(id, frame, &words.join("\n"));
                card.on_accept(reporter(
                    pane.clone(),
                    id,
                    "options",
                    "onAccept",
                    frame.clone(),
                ))
                .on_undo(reporter(pane, id, "options", "onUndo", frame.clone()))
                .into_any_element()
            }
            "FollowUps" => self.follow_ups(id, frame, eid, writing, cx),
            _ => {
                let items = self.agent_items(id, "items", frame);
                let mut words = vec![];
                let mut cards = vec![];
                for (i, it) in items.iter().enumerate() {
                    let title = text(it, "title");
                    words.push(title.clone());
                    let mut card = ResultItem::new(i.to_string(), title);
                    if let Some(m) = some(it, "meta") {
                        card = card.meta(m);
                    }
                    if let Some(p) = some(it, "price") {
                        card = card.price(p);
                    }
                    if let Some(b) = some(it, "badge") {
                        card = card.badge(b);
                    }
                    if let Some(a) = some(it, "action") {
                        card = card.action(a);
                    }
                    if let Some(r) = it.field("rating").as_num().filter(|r| r.is_finite()) {
                        card = card.rating(r as f32);
                    }
                    cards.push(card);
                }
                self.note(id, frame, &words.join("\n"));
                let title = self.s(id, "title", frame).unwrap_or_default();
                let mut c = ResultCarousel::new(eid, title, cards).writing(writing);
                if let Some(s) = self.s(id, "subtitle", frame) {
                    c = c.subtitle(s);
                }
                if self.flag(id, "compact", frame) {
                    c = c.compact();
                }
                if self.rt.has(id, "onAction") {
                    c = c.on_action(reporter(
                        pane.clone(),
                        id,
                        "items",
                        "onAction",
                        frame.clone(),
                    ));
                }
                if self.rt.has(id, "onOpen") {
                    c = c.on_open(reporter(pane, id, "items", "onOpen", frame.clone()));
                }
                c.into_any_element()
            }
        }
    }
}
