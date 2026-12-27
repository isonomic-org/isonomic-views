// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The agent components of the conversation tier: `StepTrail`, `RecommendationCard` and
//! `ResultCarousel`. They show; none of them approves, declines or answers for anyone.

use super::layout_text::p;
use crate::{Category as C, Children, Component, Type::*};

/// The states a step of a `StepTrail` may be in. A step that waits for a person is not one of
/// them: consent is the app's, never a view's.
pub const STEP_STATES: &[&str] = &["done", "running", "pending", "failed"];

/// How sure a recommendation is.
pub const CONFIDENCE: &[&str] = &["low", "medium", "high"];

pub const STEP_TRAIL: Component = Component {
    tag: "StepTrail",
    category: C::Display,
    role: "list",
    children: Children::None,
    parent: None,
    doc: "The steps of a piece of work, in order, as one quiet line each: done steps show a \
          check, the running one says what it does, what comes later is faded. Only in a view \
          written in a conversation. Use it for a procedure or a plan the reader follows, 3 to \
          12 steps.",
    props: &[
        p("title", Text, "What the steps are for, in the header."),
        p(
            "steps",
            List,
            "Records {title, state: done|running|pending|failed, status}: `status` is one line \
             under the title. A text item is a pending step with that title.",
        )
        .required(),
    ],
    example: "<StepTrail title=\"Move the site\" steps={[{title: \"Copy the files\", state: \"done\"}, {title: \"Point the name here\", state: \"running\", status: \"Waiting for the name servers\"}, {title: \"Turn off the old host\"}]} />",
};

pub const RECOMMENDATION_CARD: Component = Component {
    tag: "RecommendationCard",
    category: C::Display,
    role: "group",
    children: Children::None,
    parent: None,
    doc: "One suggested option with the reason for it and how sure it is; the other options \
          are offered as alternatives. Accepting one can be undone. Only in a view written in a \
          conversation. Use it when one choice is clearly best and the reader should see why.",
    props: &[
        p("title", Text, "The heading (default Recommendation)."),
        p(
            "options",
            List,
            "Records {label, reason, confidence: low|medium|high}, the recommended one first; \
             `label` is short, it names the accept button.",
        )
        .required(),
        p(
            "onAccept",
            Action,
            "Actions to run when an option is accepted; `event` is the option.",
        ),
        p(
            "onUndo",
            Action,
            "Actions to run when an accept is undone; `event` is the option.",
        ),
    ],
    example: "<RecommendationCard options={[{label: \"Team plan\", reason: \"Five seats cost less than five single plans\", confidence: \"high\"}, {label: \"Single plans\"}]} onAccept={set(local.plan, event.label)} />",
};

pub const RESULT_CAROUSEL: Component = Component {
    tag: "ResultCarousel",
    category: C::Display,
    role: "list",
    children: Children::None,
    parent: None,
    doc: "Similar results as cards in a row that scrolls sideways, each with a title, a quieter \
          line, a rating, a price and a badge. Only in a view written in a conversation. Use it \
          for 3 to 8 items the reader scans and picks from; for comparing fields, use Table.",
    props: &[
        p("title", Text, "What the results are.").required(),
        p(
            "subtitle",
            Text,
            "A line under the title in place of the count.",
        ),
        p(
            "items",
            List,
            "Records {title, meta, price, rating (0 to 5), badge, action}: `action` names the \
             card's button, shown with onAction.",
        )
        .required(),
        p("compact", Bool, "Narrower cards without the picture area."),
        p(
            "onAction",
            Action,
            "Actions to run when a card's button is pressed; `event` is the item.",
        ),
        p(
            "onOpen",
            Action,
            "Actions to run when a card's title is pressed; `event` is the item.",
        ),
    ],
    example: "<ResultCarousel title=\"Flights\" items={data.flights} onAction={set(local.picked, event)} />",
};

pub const FOLLOW_UPS: Component = Component {
    tag: "FollowUps",
    category: C::Display,
    role: "list",
    children: Children::None,
    parent: None,
    doc: "Short next questions or requests as chips in a row that wraps; pressing one runs \
          onSelect with its text, which is usually the next thing the reader says. Only in a view \
          written in a conversation. Use it under an answer, 2 to 5 of them, each a few words.",
    props: &[
        p(
            "title",
            Text,
            "A line above the chips, which also names the list.",
        ),
        p(
            "items",
            List,
            "Texts, or records {title, prompt}: `prompt` is the text sent when it is longer \
             than the title. At most 6 are shown.",
        )
        .required(),
        p(
            "onSelect",
            Action,
            "Actions to run when a chip is pressed; `event` is the text to send.",
        ),
    ],
    example: "<FollowUps items={[\"Compare the two plans\", \"What does it cost a year?\"]} onSelect={set(local.next, event)} />",
};
