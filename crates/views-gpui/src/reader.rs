// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The reader's locale and the engine's own words in the reader's language, as the host's
//! context gives them. The pane sets them at the start of each frame; the parts it draws,
//! and the pickers it opens, read them from here while it renders. Only while it renders:
//! another pane may render next, so what is written later (as a canvas paints, or from a
//! click) takes the pane's own words and locale from its runtime instead.

use std::cell::RefCell;

use ui::SharedString;
use views_expr::Locale;
use views_runtime::Words;

thread_local! {
    static NOW: RefCell<(Words, Locale)> = RefCell::new((Words::default(), Locale::english()));
}

/// What this frame's view is read in.
pub(crate) fn set(words: Words, locale: Locale) {
    NOW.with(|n| *n.borrow_mut() = (words, locale));
}

/// The engine's word `key`, in the reader's language.
pub(crate) fn word(key: &str) -> SharedString {
    NOW.with(|n| SharedString::from(n.borrow().0.get(key).to_string()))
}

/// The locale numbers and dates are written by.
pub(crate) fn locale() -> Locale {
    NOW.with(|n| n.borrow().1)
}
