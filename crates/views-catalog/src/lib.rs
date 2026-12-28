// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Isonomic Views component catalog.
//!
//! A versioned registry mapping each tag to a component with a typed prop schema, its events
//! and its accessibility role. From it come a JSON Schema, a plain-text authoring guide for
//! models, and a validator whose diagnostics are machine-readable so a model can repair its
//! own output.

mod classes;
mod components;
mod fixes;
mod guide;
mod guide_short;
mod icons;
mod repair;
mod report;
mod schema;
mod tier;
mod tokens;
mod validate;
mod view_actions;
mod writability;

use serde::Serialize;

pub use classes::{PATTERNS, PLACES, Utility, at_width, parse_class, resolve_class};
pub use components::{
    COMPONENTS, CONFIDENCE, CONVERSATION, MARKS, STEP_STATES, STEPS_STATES, TRACKS, WEEK_STARTS,
};
pub use guide::{authoring_guide, authoring_guide_in, tier_guide};
pub use guide_short::{GUIDE_BUDGET, SHORT_GUIDE_BUDGET, authoring_guide_short};
pub use icons::{COMMON_ICONS, icon_hint, icons, is_icon, suggest_icons};
pub use repair::{ALIASES, Repaired, repair};
pub use report::{
    Report, check, content_rules, validate, validate_artifact, validate_complete, with_fixes,
};
pub use schema::json_schema;
pub use tier::{
    GATES, Tier, added, admits, check_in, is_gate, validate_artifact_in, validate_complete_in,
    validate_in,
};
pub use tokens::{BREAKPOINTS, PALETTE, SIZES, SPACING, TONES, size_px};
pub use validate::{
    HEADING_LEVELS, MAX_LINES, MAX_MENU_DEPTH, clamp_lines, heading_level, is_mark_color,
    writes_items,
};
pub use view_actions::{
    ACTION_KINDS, MAX_ACTION_LABEL, MAX_ACTION_NAME, MAX_ACTION_VALUES, MAX_ACTIONS, ViewAction,
    view_actions,
};
pub use views_runtime::PICKER_COLORS;
pub use writability::{Brief, PASS_RATE, Score, Summary, TABLE_HEADER, score, table_row};

/// Corpus views (file stems) quoted as examples at the end of the authoring guide.
pub const GUIDE_EXAMPLES: &[&str] = &[
    "seat-cost-calculator",
    "todo-list",
    "sales-dashboard",
    "capitals-quiz",
    "event-signup",
    "order-search",
];

/// The catalog version a view declares with `<View version="0.1">`.
pub const VERSION: &str = "0.1";

/// Props every element accepts.
pub const UNIVERSAL: &[Prop] = &[
    Prop::new(
        "class",
        Type::Class,
        "Layout and spacing utilities (see Class utilities).",
    )
    .literal(),
    Prop::new(
        "key",
        Type::Any,
        "Identity among siblings, so state stays with the right item.",
    ),
];

/// Where a component is listed. More categories may be added, so a `match` needs a `_` arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Category {
    Layout,
    Text,
    Input,
    Display,
    Control,
}

impl Category {
    pub fn name(self) -> &'static str {
        match self {
            Category::Layout => "layout",
            Category::Text => "text",
            Category::Input => "input",
            Category::Display => "display",
            Category::Control => "control",
        }
    }
}

/// What a prop accepts. More types may be added, so a `match` needs a `_` arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Type {
    Text,
    Number,
    Bool,
    Enum(&'static [&'static str]),
    /// A semantic tone: neutral, info, success, warning, danger, accent.
    Tone,
    /// A palette color name.
    Color,
    /// An icon name from the icon set.
    Icon,
    /// Utility classes.
    Class,
    /// A list value.
    List,
    /// A record value.
    Record,
    /// Any value.
    Any,
    /// A calendar date (`"2026-03-01"` or a date value).
    Date,
    /// A writable state path holding a value of this kind.
    Bind(&'static str),
    /// An event handler: a `;`-separated list of actions.
    Action,
    /// A name the host resolves (an image). Never a URL.
    Asset,
}

impl Type {
    pub fn describe(self) -> String {
        match self {
            Type::Text => "text".into(),
            Type::Number => "number".into(),
            Type::Bool => "boolean".into(),
            Type::Enum(v) => v.join(" | "),
            Type::Tone => TONES.join(" | "),
            Type::Color => "palette color".into(),
            Type::Icon => "icon name".into(),
            Type::Class => "utility classes".into(),
            Type::List => "list".into(),
            Type::Record => "record".into(),
            Type::Any => "any value".into(),
            Type::Date => "date".into(),
            Type::Bind(k) => format!("state path ({k})"),
            Type::Action => "actions".into(),
            Type::Asset => "host asset name".into(),
        }
    }
}

/// A prop of a component, as the catalog lists it. Fields may be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Prop {
    pub name: &'static str,
    pub ty: Type,
    pub required: bool,
    /// Must be written as a literal (`name="..."`), never as `{expression}`.
    pub literal_only: bool,
    pub doc: &'static str,
}

impl Prop {
    pub const fn new(name: &'static str, ty: Type, doc: &'static str) -> Prop {
        Prop {
            name,
            ty,
            required: false,
            literal_only: false,
            doc,
        }
    }

    pub const fn required(mut self) -> Prop {
        self.required = true;
        self
    }

    pub const fn literal(mut self) -> Prop {
        self.literal_only = true;
        self
    }
}

/// What a component takes as children. More policies may be added, so a `match` outside
/// this crate needs a `_` arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Children {
    None,
    /// Text and `{expressions}` only.
    Text,
    /// Text, `{expressions}` and the inline tags that style part of a sentence.
    Inline,
    /// Text, `{expressions}` and the inline tags that style text, but no `Link`: for a label
    /// that is itself pressed or read as one word, such as a button's or a badge's.
    Styled,
    Any,
    /// Only these tags.
    Only(&'static [&'static str]),
}

/// A component, as the catalog lists it. Fields may be added.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Component {
    pub tag: &'static str,
    pub category: Category,
    pub doc: &'static str,
    pub props: &'static [Prop],
    /// Accessibility role.
    pub role: &'static str,
    pub children: Children,
    /// The only tag this may appear directly inside, if restricted.
    pub parent: Option<&'static str>,
    /// A short example.
    pub example: &'static str,
}

impl Component {
    pub fn prop(&self, name: &str) -> Option<&'static Prop> {
        self.props
            .iter()
            .chain(UNIVERSAL.iter())
            .find(|p| p.name == name)
    }

    /// Event props (`onClick`, `onChange`).
    pub fn events(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.props
            .iter()
            .filter(|p| p.ty == Type::Action)
            .map(|p| p.name)
    }
}

/// Tags that style part of a sentence: allowed inside `Children::Inline` components.
pub const INLINE_TAGS: &[&str] = views_runtime::INLINE_TAGS;

/// Tags that stand in a sentence as one piece, such as a formula: allowed inside
/// `Children::Inline` components too, and on their own.
pub const INLINE_ATOMS: &[&str] = views_runtime::INLINE_ATOMS;

/// The inline tags that only style text: allowed inside `Children::Styled` components.
pub const STYLE_TAGS: &[&str] = &["Strong", "Em", "Underline", "Strike", "Mono"];

/// Look up a component by tag, in any tier: whether a tier admits it is
/// [`admits`].
pub fn component(tag: &str) -> Option<&'static Component> {
    COMPONENTS
        .iter()
        .chain(CONVERSATION.iter())
        .find(|c| c.tag == tag)
}

/// The closest known tag, for "did you mean" hints.
pub fn closest<'a>(word: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let word = word.to_lowercase();
    let len = word.chars().count();
    // A name of one or two letters is near too many names for a hint to help, unless it
    // differs from one only in case.
    if len < 3 {
        let mut c = candidates;
        return c.find(|c| c.to_lowercase() == word);
    }
    candidates
        // The distance is at least the difference in length, so a candidate far shorter or
        // longer than the word is skipped without computing it.
        .filter(|c| len.abs_diff(c.chars().count()) <= 2.max(c.len() / 3))
        .map(|c| (distance(&word, &c.to_lowercase()), c))
        .filter(|(d, c)| *d <= 2.max(c.len() / 3))
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != *cb))
                .min(prev[j + 1] + 1)
                .min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}
