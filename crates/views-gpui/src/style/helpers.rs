// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Style helpers built only on the tokens and sizes of `style.rs`: they read no theme and
//! hold no raw value.

use super::{Tokens, palette, ring, size, tone};
use ui::{Hsla, Pixels, Styled, px};

/// The width of a notification in a window `room` wide whose notifications keep `margins`
/// from its two sides together, and are at most `wide`.
pub fn notification_width(room: Pixels, margins: Pixels, wide: Pixels) -> Pixels {
    (room - margins).max(px(0.)).min(wide)
}

/// The thickness of an underline or a strike-through: one device-independent pixel.
pub fn hairline() -> Pixels {
    px(1.)
}

/// A table row's focus ring, inside the (relative) row.
pub fn row_ring(t: &Tokens) -> ui::Div {
    let mut d = ui::div().absolute().inset_0().border_color(t.ring);
    let w = Some(ring().into());
    let b = &mut d.style().border_widths;
    (b.top, b.right, b.bottom, b.left) = (w, w, w, w);
    d
}

/// Digits of one width, so numbers in a column or a ticking number line up.
pub fn tabular() -> ui::FontFeatures {
    ui::FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
}

/// The width of `text` in the window's text style, with digits of one width.
pub fn text_width(text: &str, window: &ui::Window) -> Pixels {
    let style = window.text_style();
    let size = style.font_size.to_pixels(window.rem_size());
    let mut run = style.to_run(text.len());
    run.font.features = tabular();
    window
        .text_system()
        .shape_line(text.to_string().into(), size, &[run], None)
        .width
}

/// A key name as a view writes it (`"ctrl+shift+s"`, `"meta+enter"`, `"ctrl++"`) in the
/// component library's keystroke text (`"ctrl-shift-s"`, `"cmd-enter"`, `"ctrl-+"`).
pub fn keystroke(key: &str) -> String {
    let (mods, last) = match key.strip_suffix("++") {
        Some(m) => (m, "+"),
        None => match key.rsplit_once('+') {
            Some((m, k)) if !k.is_empty() => (m, k),
            _ => ("", key),
        },
    };
    let mut out: Vec<&str> = mods
        .split('+')
        .filter(|m| !m.is_empty())
        .map(|m| if m == "meta" { "cmd" } else { m })
        .collect();
    out.push(last);
    out.join("-")
}

/// The key hint at the end of a menu row, drawn as the library's menus draw theirs: the keys
/// in the platform's own symbols, with no box around them. None for a key it cannot read.
pub fn key_hint(key: &str) -> Option<ui::AnyElement> {
    use ui::{IntoElement, Styled as _};
    let stroke = ui::Keystroke::parse(crate::menu_lines::hint(key)?).ok()?;
    Some(
        ui::component::key_hint::KeyHint::new(stroke)
            .p_0()
            .flex_nowrap()
            .border_0()
            .into_any_element(),
    )
}

/// The side of a `ProgressRing` of size `sm`, `md` or `lg`.
pub fn ring_size(word: &str) -> Pixels {
    match word {
        "sm" => size(10),
        "lg" => size(24),
        _ => size(16),
    }
}

/// The color a drawn shape's color word names: a tone or a palette color; none is no color.
pub fn mark_color(t: &Tokens, word: &str) -> Option<Hsla> {
    match word {
        "none" => None,
        w if views_catalog::TONES.contains(&w) => Some(tone(t, w)),
        w => Some(palette(t, w)),
    }
}

/// A diagram's gap between nodes side by side, and between layers.
pub fn diagram_gaps() -> (Pixels, Pixels) {
    (size(6), size(12))
}

/// The height of a sparkline without a `height`.
pub fn sparkline_height() -> Pixels {
    size(8)
}
