// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tokens and utility classes mapped onto the design system's theme. No raw values: every
//! color comes from the theme, every size from the spacing scale or the theme's radii.
//!
//! The class mapping is in `style/classes.rs`, which draws with [`Tokens`] too.
//!
//! This file is the only place that reads the component library's theme. Everything else in
//! the renderer draws with [`Tokens`], so a theme rename in the library changes [`tokens`]
//! and nothing else.

use std::{collections::HashMap, sync::OnceLock};

use ui::{
    App, Global, Hsla, Pixels, SharedString, Styled, Subscription, Window,
    assets::IconName,
    component::{ActiveTheme, Theme, ThemeMode},
    px,
};
mod classes;
mod presentation;

pub use classes::{apply, clamp, hold, scrolls, selectable, text_size, truncates, weight};
pub use presentation::{
    Direction, TEXT_SCALES, direction, enter_time, follow_system_motion, reduce_motion,
    set_direction, set_reduce_motion, set_text_scale, text_scale,
};
pub(crate) use presentation::{aligned, begin_dir, enter_dir, restore_dir, rtl, scaled};
mod navs;

pub use navs::*;

/// One spacing step in pixels, at a text scale of 1.
pub const UNIT: f32 = 4.0;

/// `n` spacing steps, at the text scale (see [`set_text_scale`]).
pub fn step(n: u8) -> Pixels {
    px(n as f32 * UNIT * presentation::scale())
}

/// A size of `n` steps, at the text scale.
pub fn size(n: u16) -> Pixels {
    px(n as f32 * UNIT * presentation::scale())
}

/// The theme values the renderer draws with. Fields may be added.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Tokens {
    pub background: Hsla,
    pub foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub secondary: Hsla,
    pub accent: Hsla,
    pub border: Hsla,
    pub primary: Hsla,
    pub info: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    /// A link's text at rest, under the pointer and pressed, and its underline at rest.
    pub link: Hsla,
    pub link_hover: Hsla,
    pub link_pressed: Hsla,
    pub link_rule: Hsla,
    /// The background of selected text.
    pub selection: Hsla,
    pub table_head: Hsla,
    pub table_head_foreground: Hsla,
    pub table_row_border: Hsla,
    pub table_even: Hsla,
    pub table_hover: Hsla,
    pub table_foot: Hsla,
    pub table_foot_foreground: Hsla,
    /// The keyboard focus ring.
    pub ring: Hsla,
    pub chart: [Hsla; 5],
    /// The grid lines behind a chart.
    pub chart_grid: Hsla,
    /// An accordion's surface.
    pub accordion: Hsla,
    /// No color at all, for the parts drawn on a surface.
    pub clear: Hsla,
    /// The veil behind a dialog.
    pub overlay: Hsla,
    pub blue: Hsla,
    pub green: Hsla,
    pub red: Hsla,
    pub yellow: Hsla,
    pub magenta: Hsla,
    pub cyan: Hsla,
    pub radius: Pixels,
    pub radius_lg: Pixels,
    pub font_family: SharedString,
    pub mono_font_family: SharedString,
    /// The base text size, at the text scale.
    pub text: Pixels,
}

/// Light or dark, for every view in the app: an app switches with this and every window is
/// drawn again. Views only use tokens, so nothing in a view changes but its colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Appearance {
    #[default]
    Light,
    Dark,
}

/// Show every view in light or dark.
pub fn set_appearance(appearance: Appearance, cx: &mut App) {
    let mode = match appearance {
        Appearance::Light => ThemeMode::Light,
        Appearance::Dark => ThemeMode::Dark,
    };
    Theme::change(mode, None, cx);
}

/// Whether views are shown in light or dark now.
pub fn appearance(cx: &App) -> Appearance {
    if cx.theme().is_dark() {
        Appearance::Dark
    } else {
        Appearance::Light
    }
}

/// An `Accordion`'s box, drawn around its sections as a `Card`'s is: full width, a one-pixel
/// rounded border in the border color, on the accordion's surface. The border is painted over
/// the sections, so its corners stay whole.
pub fn accordion_box<E: Styled>(e: E, t: &Tokens) -> E {
    e.w_full()
        .border_1()
        .border_color(t.border)
        .rounded(t.radius_lg)
        .bg(t.accordion)
}

/// The title of an `Accordion` section's header: it takes the keyboard focus, and shows it
/// on the accent surface while the focus came from the keyboard.
pub fn accordion_head<E: Styled + ui::InteractiveElement>(e: E, t: &Tokens) -> E {
    let accent = t.accent;
    e.flex_1()
        .min_w_0()
        .rounded(t.radius)
        .focus_visible(move |s| s.bg(accent))
}

/// The current theme as tokens.
pub fn tokens(cx: &App) -> Tokens {
    let t = cx.theme();
    Tokens {
        background: t.background,
        foreground: t.foreground,
        muted: t.muted,
        muted_foreground: t.muted_foreground,
        secondary: t.secondary,
        accent: t.accent,
        border: t.border,
        primary: t.primary,
        info: t.info,
        success: t.success,
        warning: t.warning,
        danger: t.danger,
        // The same steps the library's own link draws with, laid over the background: a
        // highlight's colour is blended onto the text colour, so a see-through link colour
        // would vanish wherever the link token is the text colour.
        link: t.link,
        link_hover: t.background.blend(t.link.opacity(0.8)),
        link_pressed: t.background.blend(t.link.opacity(0.6)),
        link_rule: t.link.opacity(0.5),
        selection: t.selection,
        table_head: t.table_head,
        table_head_foreground: t.table_head_foreground,
        table_row_border: t.table_row_border,
        table_even: t.table_even,
        table_hover: t.table_hover,
        table_foot: t.table_foot,
        table_foot_foreground: t.table_foot_foreground,
        ring: t.ring,
        chart: [t.chart_1, t.chart_2, t.chart_3, t.chart_4, t.chart_5],
        chart_grid: t.chart_grid,
        accordion: *t.tokens.accordion,
        clear: t.transparent,
        overlay: t.overlay,
        blue: t.blue,
        green: t.green,
        red: t.red,
        yellow: t.yellow,
        magenta: t.magenta,
        cyan: t.cyan,
        radius: t.radius,
        radius_lg: t.radius_lg,
        font_family: t.font_family.clone(),
        mono_font_family: t.mono_font_family.clone(),
        text: t.font_size,
    }
}

/// The notification width of the theme, and the width this crate last gave notifications
/// to fit the windows. The component library keeps one notification width for the whole
/// app, so it is fitted to the narrowest window.
struct NotificationWidth {
    theme: Pixels,
    fitted: Pixels,
    /// Fits them again when a window closes: the narrowest may be gone.
    _closed: Subscription,
}

impl Global for NotificationWidth {}

/// Make notifications no wider than the room between the side margins of the narrowest
/// open window, `window` among them, so a toast stays inside every window; once no window
/// is that narrow, they get the theme's width back.
pub(crate) fn fit_notifications(window: &Window, cx: &mut App) {
    fit(Some(window.viewport_size().width), cx);
}

/// Fit notifications to the open windows and to one more `room` wide: the window being
/// updated, which the app cannot update again until it is done. A width the theme was
/// given since the last fit is the theme's new width.
fn fit(room: Option<Pixels>, cx: &mut App) {
    let now = cx.theme().notification.width;
    let mut narrowest = room;
    for handle in cx.windows() {
        if let Ok(w) = handle.update(cx, |_, w, _| w.viewport_size().width) {
            narrowest = Some(narrowest.map_or(w, |n| n.min(w)));
        }
    }
    let m = &cx.theme().notification.margins;
    let sides = m.left + m.right;
    match cx.try_global::<NotificationWidth>() {
        Some(w) => {
            let theme = if w.fitted == now { w.theme } else { now };
            let width = narrowest.map_or(theme, |n| notification_width(n, sides, theme));
            let w = cx.global_mut::<NotificationWidth>();
            (w.theme, w.fitted) = (theme, width);
            set_notification_width(width, now, cx);
        }
        None => {
            let width = narrowest.map_or(now, |n| notification_width(n, sides, now));
            let closed = cx.on_window_closed(|cx, _| fit(None, cx));
            cx.set_global(NotificationWidth {
                theme: now,
                fitted: width,
                _closed: closed,
            });
            set_notification_width(width, now, cx);
        }
    }
}

fn set_notification_width(width: Pixels, now: Pixels, cx: &mut App) {
    if width != now {
        Theme::global_mut(cx).notification.width = width;
    }
}

/// How long a notification stays up before it goes by itself, as the window's own do.
pub fn notification_time() -> std::time::Duration {
    std::time::Duration::from_secs(5)
}

/// The width of a notification in a window `room` wide whose notifications keep `margins`
/// from its two sides together, and are at most `wide`.
pub fn notification_width(room: Pixels, margins: Pixels, wide: Pixels) -> Pixels {
    (room - margins).max(px(0.)).min(wide)
}

/// The thickness of an underline or a strike-through: one device-independent pixel.
pub fn hairline() -> Pixels {
    px(1.)
}

/// The look the library gives a field with an error, its danger ring, around `el`: a
/// control the library draws without one of its own, such as an opener button.
pub fn invalid_ring(el: ui::AnyElement, cx: &App) -> ui::AnyElement {
    use ui::{IntoElement, ParentElement};
    ui::div()
        .w_full()
        .rounded(cx.theme().radius)
        .shadow(ui::component::look::surface::field_invalid(cx))
        .child(el)
        .into_any_element()
}

/// A table row's focus ring, inside the (relative) row.
pub fn row_ring(t: &Tokens) -> ui::Div {
    let mut d = ui::div().absolute().inset_0().border_color(t.ring);
    let w = Some(ring().into());
    let b = &mut d.style().border_widths;
    (b.top, b.right, b.bottom, b.left) = (w, w, w, w);
    d
}

/// The thickness of the ring around a picked swatch: half a spacing step.
pub fn ring() -> Pixels {
    px(UNIT / 2.)
}

/// The least width of a key cap in `Kbd`, so one-letter keys are square: five spacing steps.
pub fn key_cap_width() -> Pixels {
    px(UNIT * 5.)
}

/// The height of one text line of a `Skeleton`: three and a half spacing steps.
pub fn skeleton_line() -> Pixels {
    px(UNIT * 3.5)
}

/// The least width of the number beside a `Slider`, so the track does not move as it
/// changes: ten spacing steps.
pub fn slider_value_width() -> Pixels {
    px(UNIT * 10.)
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

/// The radius that makes any box fully round.
pub fn round() -> Pixels {
    px(9999.)
}

/// Color of a semantic tone.
pub fn tone(t: &Tokens, name: &str) -> Hsla {
    match name {
        "info" => t.info,
        "success" => t.success,
        "warning" => t.warning,
        "danger" => t.danger,
        "accent" => t.primary,
        "muted" => t.muted_foreground,
        _ => t.foreground,
    }
}

/// Color of a palette name.
pub fn palette(t: &Tokens, name: &str) -> Hsla {
    match name {
        "blue" => t.blue,
        "green" => t.green,
        "red" => t.red,
        "yellow" => t.yellow,
        "magenta" => t.magenta,
        "cyan" => t.cyan,
        "gray" => t.muted_foreground,
        "chart-2" => t.chart[1],
        "chart-3" => t.chart[2],
        "chart-4" => t.chart[3],
        "chart-5" => t.chart[4],
        _ => t.chart[0],
    }
}

/// The nth series color.
pub fn series(t: &Tokens, i: usize) -> Hsla {
    t.chart[i % 5]
}

/// The library icon that draws a catalog icon name, or None for a name outside the catalog.
/// This is the only place catalog icon names meet the library's icon set: a catalog name is
/// the library's file name for the icon.
pub fn icon(name: &str) -> Option<IconName> {
    static BY_NAME: OnceLock<HashMap<String, IconName>> = OnceLock::new();
    if !views_catalog::is_icon(name) {
        return None;
    }
    // Right to left, an arrow along the line points the other way.
    if rtl()
        && let Some(m) = mirrored(name)
        && let Some(i) = icon_named(&m, &BY_NAME)
    {
        return Some(i);
    }
    icon_named(name, &BY_NAME)
}

/// The name of the icon that points the other way along the line, for an arrow, a chevron or
/// a caret that points left or right.
pub fn mirrored(name: &str) -> Option<String> {
    let pointer = ["arrow", "chevron", "caret"]
        .iter()
        .any(|p| name.contains(p));
    if !pointer {
        return None;
    }
    let (l, r) = (name.contains("left"), name.contains("right"));
    match (l, r) {
        (true, false) => Some(name.replace("left", "right")),
        (false, true) => Some(name.replace("right", "left")),
        _ => None,
    }
}

fn icon_named(name: &str, by_name: &OnceLock<HashMap<String, IconName>>) -> Option<IconName> {
    by_name
        .get_or_init(|| {
            IconName::ALL
                .iter()
                .filter_map(|i| Some((file_name(&i.path())?.to_owned(), *i)))
                .collect()
        })
        .get(name)
        .copied()
}

/// The icon a `Callout` of this tone shows when it names none, so that the tone is not told
/// by colour alone: a check for success, a triangle for warning, a cross for danger, sparkles
/// for accent and the information mark for info, neutral and any other tone.
pub fn callout_icon(tone: &str) -> IconName {
    let name = match tone {
        "success" => "circle-check",
        "warning" => "triangle-alert",
        "danger" => "circle-x",
        "accent" => "sparkles",
        _ => "info",
    };
    icon(name).unwrap_or_else(fallback_icon)
}

/// Text, fill and border of a `Callout`: a toned one draws the tone's colour for the text
/// and the icon over a faint wash of it inside a light rule; a neutral one is the page's.
pub fn callout_colors(t: &Tokens, name: &str) -> (Hsla, Hsla, Hsla) {
    if !matches!(name, "info" | "success" | "warning" | "danger" | "accent") {
        return (t.foreground, t.background, t.border);
    }
    let c = tone(t, name);
    (c, c.opacity(CALLOUT_WASH), c.opacity(CALLOUT_RULE))
}

/// How strong the wash and the rule of a toned callout are: the steps of the library's own
/// toned alerts.
const CALLOUT_WASH: f32 = 0.04;
const CALLOUT_RULE: f32 = 0.3;

/// The icon drawn in place of a name outside the catalog.
pub fn fallback_icon() -> IconName {
    IconName::Square
}

/// The icon on the button of a `FileInput`.
pub fn upload_icon() -> IconName {
    icon("upload").unwrap_or_else(fallback_icon)
}

/// The icon on the button that takes a tag out of a list.
pub fn remove_icon() -> IconName {
    IconName::Close
}

/// The mark at the end of a menu row that opens a submenu: an arrow pointing right, or down
/// when the submenu is shown open below it.
pub fn submenu_icon(open: bool) -> IconName {
    icon(if open {
        "chevron-down"
    } else {
        "chevron-right"
    })
    .unwrap_or_else(fallback_icon)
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

/// The arrow beside the header of the column a table is sorted by: up, or down for
/// largest first.
pub fn sort_icon(desc: bool) -> IconName {
    icon(if desc { "arrow-down" } else { "arrow-up" }).unwrap_or_else(fallback_icon)
}

/// The arrow beside a stat's change: up, down, or none when it is flat.
pub fn trend_icon(up: bool, down: bool) -> Option<IconName> {
    let name = match (up, down) {
        (true, _) => "arrow-up",
        (_, true) => "arrow-down",
        _ => return None,
    };
    Some(icon(name).unwrap_or_else(fallback_icon))
}

/// The side of a `ProgressRing` of size `sm`, `md` or `lg`.
pub fn ring_size(word: &str) -> Pixels {
    match word {
        "sm" => size(10),
        "lg" => size(24),
        _ => size(16),
    }
}

/// The outline width of a drawn shape without a `strokeWidth`: a spacing step and a half,
/// in quarters.
pub fn mark_stroke() -> Pixels {
    px(UNIT * 0.375)
}

/// A dashed line's dash and gap.
pub fn mark_dash() -> [Pixels; 2] {
    [px(UNIT), px(UNIT * 0.75)]
}

/// The text size of a drawing's `Caption`, by its `size` word.
pub fn caption_size(word: &str) -> Pixels {
    match word {
        "lg" => px(UNIT * 4.5),
        "md" => px(UNIT * 3.5),
        _ => px(UNIT * 3.),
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

/// The text size of a formula, inline and on its own line.
pub fn math_size(display: bool) -> Pixels {
    if display {
        px(UNIT * 5.)
    } else {
        px(UNIT * 4.)
    }
}

/// The text size of a diagram node's label; the node is measured at the same size.
pub fn node_text_size() -> Pixels {
    px(UNIT * 3.5)
}

/// The height of a sparkline without a `height`.
pub fn sparkline_height() -> Pixels {
    size(8)
}

/// The width of a sparkline's stroke, and the room it keeps at the top and bottom.
pub fn sparkline_stroke() -> Pixels {
    px(UNIT / 2.)
}

/// The mark of a done step and of a step that failed.
pub fn step_marks() -> (IconName, IconName) {
    (
        icon("check").unwrap_or_else(fallback_icon),
        icon("close").unwrap_or_else(fallback_icon),
    )
}

/// The arrow of a tree row that opens and of one that is open.
pub fn tree_arrow(open: bool) -> IconName {
    icon(if open {
        "chevron-down"
    } else {
        "chevron-right"
    })
    .unwrap_or_else(fallback_icon)
}

/// The mark of a row chosen in a tree that takes several.
pub fn tree_chosen() -> IconName {
    icon("check").unwrap_or_else(fallback_icon)
}

/// The icons on the buttons that step back and forward.
pub fn step_icons() -> (IconName, IconName) {
    if rtl() {
        (IconName::ChevronRight, IconName::ChevronLeft)
    } else {
        (IconName::ChevronLeft, IconName::ChevronRight)
    }
}

/// `search` from `icons/search.svg`.
fn file_name(path: &str) -> Option<&str> {
    path.rsplit('/').next()?.strip_suffix(".svg")
}

/// The theme's base text size.
fn base_text(cx: &App) -> Pixels {
    cx.theme().font_size
}

/// Set the theme's base text size; every window refreshes.
fn set_base_text(size: Pixels, cx: &mut App) {
    Theme::update(cx, |t| t.font_size = size);
}

/// The theme's fast motion duration.
fn fast_motion(cx: &App) -> std::time::Duration {
    cx.theme().motion_tokens().duration_fast
}

#[cfg(test)]
mod tests {
    use ui::assets::IconName;

    #[test]
    fn every_catalog_icon_has_a_library_icon() {
        let missing: Vec<&str> = views_catalog::icons()
            .iter()
            .copied()
            .filter(|n| super::icon(n).is_none())
            .collect();
        assert!(missing.is_empty(), "no library icon for {missing:?}");
        assert!(super::icon("no-such-icon").is_none());
    }

    /// The catalog leaves out the library's brand and product marks and two icons whose
    /// drawing does not match their name. When the library's icon set changes, this count
    /// changes: bring the lists in `views-catalog/src/icons/` up to date with it.
    #[test]
    fn the_catalog_follows_the_library_icon_set() {
        const LEFT_OUT: usize = 334;
        assert_eq!(
            IconName::ALL.len(),
            views_catalog::icons().len() + LEFT_OUT,
            "the library's icon set changed"
        );
    }
}
