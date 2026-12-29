// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The system-prompt text that teaches a model to write views: how to use the two tools, then
//! the authoring guide for the tools' tier, long or short.

use views_catalog::{Tier, authoring_guide_in, authoring_guide_short, tier_guide};

use crate::spec::{CREATE, UPDATE};

/// Which authoring guide the prompt carries. More choices may be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Guide {
    /// The long guide: every prop's meaning and complete example views.
    Full,
    /// The short guide: every name and rule, no prose or examples.
    Short,
    /// The long guide when the whole prompt fits in this many bytes, else the short one.
    Fit(usize),
}

/// The corpus views the long guide quotes (`views_catalog::GUIDE_EXAMPLES`), built in.
pub const GUIDE_EXAMPLE_SOURCES: &[(&str, &str)] = &[
    (
        "seat-cost-calculator",
        include_str!("../../../corpus/seat-cost-calculator.view"),
    ),
    ("todo-list", include_str!("../../../corpus/todo-list.view")),
    (
        "sales-dashboard",
        include_str!("../../../corpus/sales-dashboard.view"),
    ),
    (
        "capitals-quiz",
        include_str!("../../../corpus/capitals-quiz.view"),
    ),
    (
        "event-signup",
        include_str!("../../../corpus/event-signup.view"),
    ),
    (
        "order-search",
        include_str!("../../../corpus/order-search.view"),
    ),
];

/// How to use the tools; the guide follows it.
fn preamble() -> String {
    format!(
        "VIEWS\n\
Use the markup below for interactive views people keep or work on across turns, such as \
calculators, checklists, dashboards, forms and quizzes. Answer one-off questions in words.\n\
\n\
- {CREATE} takes a one-line `title` and the complete `source` of one <View version=\"0.1\"> \
document. It appears as you write, so put what readers need first at the top.\n\
- {UPDATE} takes the view's `id` and find-and-replace `edits`. Each `find` must match exactly \
once in the current source. Prefer small edits to preserve input and selections elsewhere.\n\
- Every result has `ok`, the view's `id` and `version`, and `diagnostics`. When `ok` is false, \
fix each error diagnostic with {UPDATE} before you go on. A result with `error` stored nothing; \
its `message` says why. With `cancelled` the call was stopped before it finished: when the \
message says the person stopped it, do not write it again unless they ask; when it broke off \
or took too long, write it again.\n\
- Pressing something in a view can send you a message: declare `actions` on <View> and run \
call(name, values) from a press.\n\n"
    )
}

/// The prompt text for views checked against `tier`, with the guide `guide` picks.
pub fn system_prompt(tier: Tier, guide: Guide) -> String {
    let head = preamble();
    let short = || format!("{head}{}{}", authoring_guide_short(), tier_guide(tier));
    match guide {
        Guide::Short => short(),
        Guide::Full => format!("{head}{}", authoring_guide_in(GUIDE_EXAMPLE_SOURCES, tier)),
        Guide::Fit(budget) => {
            let full = format!("{head}{}", authoring_guide_in(GUIDE_EXAMPLE_SOURCES, tier));
            if full.len() <= budget { full } else { short() }
        }
    }
}
