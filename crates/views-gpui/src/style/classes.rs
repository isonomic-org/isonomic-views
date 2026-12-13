// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Utility classes mapped onto an element. Colors and radii come from [`super::Tokens`];
//! this file reads no theme of its own.

use ui::{App, Overflow, Styled};
use views_catalog::{Utility, parse_class};

use super::{size, step, tokens};

/// Cut the text inside after `lines` lines, with an ellipsis.
pub fn clamp<E: Styled>(e: E, lines: usize) -> E {
    e.line_clamp(lines).text_ellipsis()
}

/// Whether a class attribute keeps text to one line (`truncate`).
pub fn truncates(class: Option<&str>) -> bool {
    class.is_some_and(|c| parse_class(c).0.contains(&Utility::Truncate))
}

/// What a class attribute says about selecting text: `Some(false)` for `select-none`,
/// `Some(true)` for `select-text`, `None` when it says nothing. The last word wins.
pub fn selectable(class: Option<&str>) -> Option<bool> {
    parse_class(class?).0.iter().rev().find_map(|u| match u {
        Utility::SelectNone => Some(false),
        Utility::SelectText => Some(true),
        _ => None,
    })
}

/// Apply a class attribute to an element. Unknown words were reported by the validator and
/// are ignored here.
pub fn apply<E: Styled>(mut e: E, class: Option<&str>, cx: &App) -> E {
    let Some(class) = class else { return e };
    let theme = tokens(cx);
    let (utils, _) = parse_class(class);
    for u in utils {
        e = match u {
            Utility::Gap(n) => e.gap(step(n)),
            Utility::GapX(n) => e.gap_x(step(n)),
            Utility::GapY(n) => e.gap_y(step(n)),
            Utility::P(n) => e.p(step(n)),
            Utility::Px(n) => e.px(step(n)),
            Utility::Py(n) => e.py(step(n)),
            Utility::Pt(n) => e.pt(step(n)),
            Utility::Pb(n) => e.pb(step(n)),
            Utility::WFull => e.w_full(),
            Utility::W(n) => e.w(size(n)),
            Utility::MaxW(n) => e.max_w(size(n)),
            Utility::HFull => e.h_full(),
            Utility::H(n) => e.h(size(n)),
            Utility::MinH(n) => e.min_h(size(n)),
            // Grows to the cap, then scrolls; the renderer gives a capped container the ID
            // that keeps its scroll offset (see `scrolls`).
            // How it shrinks in its parent is up to `hold`.
            Utility::MaxH(n) => {
                let mut e = e.max_h(size(n));
                e.style().overflow.x = Some(Overflow::Hidden);
                e.style().overflow.y = Some(Overflow::Scroll);
                e
            }
            Utility::Aspect(r) => match r.split_once('/') {
                Some((w, h)) => match (w.parse::<f32>(), h.parse::<f32>()) {
                    (Ok(w), Ok(h)) if w > 0. && h > 0. => e.aspect_ratio(w / h),
                    _ => e,
                },
                None => e,
            },
            // Read by the `Stack` the element is in.
            Utility::Place(_) => e,
            // A box that takes what is left may also give up its content width, so a long
            // word inside it never pushes its neighbours out of the row.
            Utility::Flex1 => e.flex_1().min_w_0(),
            Utility::Grow => e.flex_grow_1(),
            Utility::Shrink0 => e.flex_shrink_0(),
            Utility::Wrap => e.flex_wrap(),
            Utility::ItemsStart => e.items_start(),
            Utility::ItemsCenter => e.items_center(),
            Utility::ItemsEnd => e.items_end(),
            Utility::ItemsStretch => e.items_stretch(),
            Utility::JustifyStart => e.justify_start(),
            Utility::JustifyCenter => e.justify_center(),
            Utility::JustifyEnd => e.justify_end(),
            Utility::JustifyBetween => e.justify_between(),
            Utility::GridCols(n) => e.grid().grid_cols(n as u16),
            Utility::ColSpan(n) => e.col_span(n as u16),
            Utility::RowSpan(n) => e.row_span(n as u16),
            Utility::TextSize(s) => text_size(e, s),
            Utility::Font(w) => weight(e, w),
            Utility::TextLeft => e.text_left(),
            Utility::TextCenter => e.text_center(),
            Utility::TextRight => e.text_right(),
            Utility::TextMuted => e.text_color(theme.muted_foreground),
            Utility::Truncate => e.truncate(),
            Utility::Bg(b) => match b {
                "muted" => e.bg(theme.muted),
                "accent" => e.bg(theme.accent),
                _ => e.bg(theme.secondary),
            },
            Utility::Border => e.border_1().border_color(theme.border),
            Utility::Rounded(r) => match r {
                "none" => e.rounded_none(),
                "sm" => e.rounded(theme.radius * 0.5),
                "lg" => e.rounded(theme.radius_lg),
                "xl" => e.rounded(theme.radius_lg * 1.5),
                "full" => e.rounded_full(),
                _ => e.rounded(theme.radius),
            },
            Utility::MinW0 => e.min_w_0(),
            // Read by the renderer as it walks the tree; nothing to style.
            Utility::SelectNone | Utility::SelectText => e,
            Utility::LineClamp(n) => clamp(e, n as usize),
            // Deliberate fallback for a variant a later release may add.
            _ => e,
        };
    }
    e
}

pub fn text_size<E: Styled>(e: E, s: &str) -> E {
    match s {
        "xs" => e.text_xs(),
        "sm" => e.text_sm(),
        "lg" => e.text_lg(),
        "xl" => e.text_xl(),
        "2xl" => e.text_2xl(),
        _ => e.text_base(),
    }
}

pub fn weight<E: Styled>(e: E, w: &str) -> E {
    match w {
        "medium" => e.font_weight(ui::FontWeight::MEDIUM),
        "semibold" => e.font_weight(ui::FontWeight::SEMIBOLD),
        "bold" => e.font_weight(ui::FontWeight::BOLD),
        _ => e.font_weight(ui::FontWeight::NORMAL),
    }
}

/// A box that `apply` capped with `max-h-N` does not shrink in a parent that lays out as a
/// column, so a capped box inside another capped box keeps its height and the outer one
/// scrolls. In a row (`in_row`) it shrinks in width like any other box, so capped boxes side
/// by side share the row.
///
/// In a row every box may shrink below its content width (unless it says `shrink-0`), so a
/// row that does not wrap never draws past its pane: its children share what there is.
pub fn hold<E: Styled>(mut e: E, in_row: bool) -> E {
    if in_row {
        if e.style().flex_shrink == Some(0.) {
            e
        } else {
            e.min_w_0()
        }
    } else if scrolls(&mut e) {
        e.flex_shrink_0()
    } else {
        e
    }
}

/// Whether `apply` made the element scroll down, as a `max-h-N` class does. Such an element
/// scrolls once it has an element ID.
pub fn scrolls<E: Styled>(e: &mut E) -> bool {
    e.style().overflow.y == Some(Overflow::Scroll)
}
