// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the host says of the reader: their language and zone, how the view is shown, and the
//! engine's own words in the reader's language. The runtime asks once per frame; a change
//! is seen by every formula in that frame.

use std::collections::BTreeMap;

use views_expr::{Locale, Value};

use crate::Runtime;

/// The host's context for a view. Make one with [`HostContext::default`] and the `with_*`
/// setters; fields may be added. A field left `None` keeps what the app shows.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct HostContext {
    /// The reader's language and region as a tag, such as `de-CH`. Numbers, money, dates and
    /// plurals are written by it; a language the engine has no data for is English.
    pub locale: Option<String>,
    /// The name of the reader's zone, such as `Europe/Paris`. The offset comes with the time
    /// ([`Host::time`](crate::Host::time)); the name is what a date-time writes for `zzzz`.
    pub time_zone: Option<String>,
    /// Shown dark rather than light.
    pub dark: Option<bool>,
    /// Text and sizes times this: 2.0 is 200 percent.
    pub text_scale: Option<f32>,
    /// Transitions end at once and spinners stand still.
    pub reduce_motion: Option<bool>,
    /// The engine's own words in the reader's language, by their key in [`WORDS`]. A key
    /// it lacks is written in English.
    pub words: BTreeMap<String, String>,
}

impl HostContext {
    pub fn with_locale(mut self, tag: &str) -> Self {
        self.locale = Some(tag.to_string());
        self
    }

    pub fn with_time_zone(mut self, name: &str) -> Self {
        self.time_zone = Some(name.to_string());
        self
    }

    pub fn with_dark(mut self, dark: bool) -> Self {
        self.dark = Some(dark);
        self
    }

    pub fn with_text_scale(mut self, scale: f32) -> Self {
        self.text_scale = Some(scale);
        self
    }

    pub fn with_reduce_motion(mut self, reduce: bool) -> Self {
        self.reduce_motion = Some(reduce);
        self
    }

    /// The engine's word `key` (see [`WORDS`]) in the reader's language.
    pub fn with_word(mut self, key: &str, text: &str) -> Self {
        self.words.insert(key.to_string(), text.to_string());
        self
    }

    /// The locale numbers and dates are written by.
    pub fn locale(&self) -> Locale {
        self.locale
            .as_deref()
            .map_or_else(Locale::english, Locale::of)
    }

    /// The context as the runtime keeps it: a text scale that is not a number is left
    /// open, and any other is held to [`TEXT_SCALES`].
    pub(crate) fn cleaned(mut self) -> Self {
        let (lo, hi) = TEXT_SCALES;
        self.text_scale = self
            .text_scale
            .filter(|s| s.is_finite())
            .map(|s| s.clamp(lo, hi));
        self
    }
}

/// The lowest and highest text scale a view is shown at.
pub const TEXT_SCALES: (f32, f32) = (0.5, 3.0);

/// How the renderer shows the view now, for what the `host` scope says where the host's
/// context leaves a field open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shown {
    pub dark: bool,
    pub text_scale: f32,
    pub reduce_motion: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Shown {
            dark: false,
            text_scale: 1.0,
            reduce_motion: false,
        }
    }
}

/// The words the engine writes itself, by key, in English. A host translates them with
/// [`HostContext::with_word`].
pub const WORDS: &[(&str, &str)] = &[
    ("chart.empty", "No data"),
    (
        "chart.hidden",
        "Every series is hidden. Press one in the legend to show it.",
    ),
    ("table.empty", "No rows."),
    ("table.no_match", "No rows match."),
    ("table.previous", "Previous page"),
    ("table.next", "Next page"),
    ("table.of", "of"),
    ("list.cut", "Showing the first {shown} of {all}."),
    ("close", "Close"),
    ("dismiss", "Dismiss"),
    ("search", "Search"),
    ("clear", "Clear"),
    ("ok", "OK"),
    ("cancel", "Cancel"),
    ("copied", "Copied to the clipboard"),
    ("show_more", "Show more"),
    ("show_less", "Show less"),
    ("pick.day", "Pick a day"),
    ("pick.month", "Pick a month"),
    ("pick.year_before", "Year before"),
    ("pick.year_after", "Year after"),
    ("choice.none", "No choice"),
    ("choice.prompt", "Please select"),
    ("field.required", "This field is required."),
    (
        "budget.cut",
        "This view took too long to draw; part of it is hidden.",
    ),
];

/// The English text of the engine's word `key`; the key itself for one that is not a word.
pub fn english_word(key: &str) -> &str {
    WORDS
        .iter()
        .find(|(k, _)| *k == key)
        .map_or(key, |(_, t)| t)
}

/// The engine's words as a host gave them, English where it gave none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words(BTreeMap<String, String>);

impl Words {
    /// The word `key` in the reader's language.
    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        match self.0.get(key) {
            Some(t) if !t.trim().is_empty() => t,
            _ => english_word(key),
        }
    }
}

impl Runtime {
    /// The host's context as of the last frame.
    pub fn context(&self) -> HostContext {
        self.more.context.borrow().clone()
    }

    /// The locale the view's formats are written by.
    pub fn locale(&self) -> Locale {
        self.more.context.borrow().locale()
    }

    /// The engine's words, as the host translated them.
    pub fn words(&self) -> Words {
        Words(self.more.context.borrow().words.clone())
    }

    /// Tell the runtime how the view is shown now, for `host.dark`, `host.textScale` and
    /// `host.reducedMotion` where the host's context leaves them open. The renderer calls
    /// this each frame; a change is seen by the formulas that read them.
    pub fn shown_as(&self, dark: bool, text_scale: f32, reduce_motion: bool) {
        let now = Shown {
            dark,
            text_scale,
            reduce_motion,
        };
        if self.more.shown.replace(now) != now {
            self.invalidate(HOST);
        }
    }

    /// Ask the host for its context; when it changed, every formula that reads the locale,
    /// the zone or the `host` scope is worked out again.
    pub(crate) fn refresh_context(&self) {
        let ctx = self.host.context().cleaned();
        if *self.more.context.borrow() == ctx {
            return;
        }
        *self.more.context.borrow_mut() = ctx;
        self.invalidate(HOST);
        self.invalidate(views_expr::LOCALE);
        self.invalidate(views_expr::CLOCK);
    }

    /// The `host` scope: what a view may read of its context.
    pub(crate) fn host_value(&self) -> Value {
        let ctx = self.more.context.borrow();
        let shown = self.more.shown.get();
        let loc = ctx.locale();
        let tag = ctx.locale.clone().unwrap_or_else(|| "en".into());
        let mut m = BTreeMap::new();
        m.insert("locale".into(), Value::str(tag));
        m.insert("language".into(), Value::str(loc.language()));
        m.insert("dark".into(), Value::Bool(ctx.dark.unwrap_or(shown.dark)));
        let scale = ctx.text_scale.unwrap_or(shown.text_scale);
        m.insert("textScale".into(), Value::Num(f64::from(scale)));
        let reduce = ctx.reduce_motion.unwrap_or(shown.reduce_motion);
        m.insert("reducedMotion".into(), Value::Bool(reduce));
        let zone = ctx.time_zone.as_deref().map_or(Value::Null, Value::str);
        m.insert("timeZone".into(), zone);
        Value::map(m)
    }

    /// The tag formulas read for [`views_expr::LOCALE`].
    pub(crate) fn locale_value(&self) -> Value {
        // The tag as given: a language without data still has its own plural rule.
        let ctx = self.more.context.borrow();
        Value::str(ctx.locale.as_deref().unwrap_or("en"))
    }

    /// The name of the reader's zone, if the host gives one.
    pub(crate) fn zone_name(&self) -> Option<String> {
        self.more.context.borrow().time_zone.clone()
    }
}

/// The scope a view reads its context from: `host.locale`, `host.dark`.
pub const HOST: &str = "host";
