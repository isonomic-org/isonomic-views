// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests for how `style.rs` maps tokens and classes onto the theme: each tone and palette name gives its theme colour, and each class gives a plain
//! element the same style as the library call it stands for, with the step times 4 pixels.

mod theme_support;

mod runner;

use theme_support::{plain, styled, styled_in, tokens};
use ui::{FontWeight, Styled, px, rems};
use views_catalog::{SIZES, SPACING};
use views_gpui::style;

/// Given the tokens in light and in dark, when each tone is looked up,
/// then `info`, `success`, `warning` and `danger` give their theme colours, `accent` the
/// primary colour, and `neutral` the foreground.
fn each_tone_gives_its_theme_colour() {
    for dark in [false, true] {
        let t = tokens(dark);
        assert_eq!(style::tone(&t, "info"), t.info);
        assert_eq!(style::tone(&t, "success"), t.success);
        assert_eq!(style::tone(&t, "warning"), t.warning);
        assert_eq!(style::tone(&t, "danger"), t.danger);
        assert_eq!(style::tone(&t, "accent"), t.primary);
        assert_eq!(style::tone(&t, "neutral"), t.foreground);
    }
}

/// Given the tokens in light and in dark, when each of the twelve
/// palette names is looked up, then each gives its named colour or chart series, `gray` the
/// muted foreground, and `chart-N` equals the (N-1)th series.
fn each_palette_name_gives_its_theme_colour() {
    for dark in [false, true] {
        let t = tokens(dark);
        for (name, want) in [
            ("blue", t.blue),
            ("green", t.green),
            ("red", t.red),
            ("yellow", t.yellow),
            ("magenta", t.magenta),
            ("cyan", t.cyan),
            ("gray", t.muted_foreground),
        ] {
            assert_eq!(style::palette(&t, name), want, "{name}");
        }
        for i in 0..5 {
            let name = format!("chart-{}", i + 1);
            assert_eq!(style::palette(&t, &name), t.chart[i], "{name}");
            assert_eq!(style::series(&t, i), t.chart[i]);
        }
    }
}

/// Given series indexes 0 to 99, when each series colour is looked up,
/// then series i and series i + 5 are the same colour, so a sixth series repeats the first.
fn series_colours_repeat_every_five() {
    let t = tokens(false);
    for i in 0..100 {
        assert_eq!(style::series(&t, i), style::series(&t, i + 5), "{i}");
    }
}

/// Given every spacing step, when `gap-N` and `p-N` are applied, then
/// the element gets the gap and padding of N times 4 pixels, and the unit is 4.
fn spacing_steps_are_four_pixels_each() {
    assert_eq!(style::UNIT, 4.0);
    for n in SPACING {
        let at = px(f32::from(*n) * 4.0);
        assert_eq!(style::step(*n), at);
        assert_eq!(styled(&format!("gap-{n}")), plain(|e| e.gap(at)), "gap-{n}");
        assert_eq!(styled(&format!("p-{n}")), plain(|e| e.p(at)), "p-{n}");
    }
}

/// Given every size step, when `w-N`, `h-N` and `max-w-N` are applied,
/// then the element gets N times 4 pixels.
fn size_steps_are_four_pixels_each() {
    for n in SIZES {
        let at = px(f32::from(*n) * 4.0);
        assert_eq!(style::size(*n), at);
        assert_eq!(styled(&format!("w-{n}")), plain(|e| e.w(at)), "w-{n}");
        assert_eq!(styled(&format!("h-{n}")), plain(|e| e.h(at)), "h-{n}");
        assert_eq!(styled(&format!("max-w-{n}")), plain(|e| e.max_w(at)));
    }
}

/// Given `gap-x-2` and `gap-y-5`, when they are applied, then the
/// element gets 8 pixels between columns and 20 between rows, and nothing else.
fn gap_on_one_axis() {
    assert_eq!(styled("gap-x-2"), plain(|e| e.gap_x(px(8.))));
    assert_eq!(styled("gap-y-5"), plain(|e| e.gap_y(px(20.))));
    assert_eq!(
        styled("gap-x-2 gap-y-5"),
        plain(|e| e.gap_x(px(8.)).gap_y(px(20.)))
    );
}

/// Given `px-2`, `py-3`, `pt-4` and `pb-5`, when each is applied, then
/// the element gets padding on those sides of the step times 4 pixels.
fn padding_on_each_side() {
    assert_eq!(styled("px-2"), plain(|e| e.px(px(8.))));
    assert_eq!(styled("py-3"), plain(|e| e.py(px(12.))));
    assert_eq!(styled("pt-4"), plain(|e| e.pt(px(16.))));
    assert_eq!(styled("pb-5"), plain(|e| e.pb(px(20.))));
    assert_eq!(styled("p-2 pt-4"), plain(|e| e.p(px(8.)).pt(px(16.))));
}

/// Given `w-full` and `h-full`, when they are applied, then the element
/// fills its parent's width and height.
fn full_width_and_height() {
    assert_eq!(styled("w-full"), plain(|e| e.w_full()));
    assert_eq!(styled("h-full"), plain(|e| e.h_full()));
}

/// Given `flex-1`, `grow`, `shrink-0`, `min-w-0` and `wrap`, when each
/// is applied, then the element gets the same flex style as the library call of that name;
/// `flex-1` also lets the box shrink below its content (`min-w-0`).
fn flex_behaviour() {
    assert_eq!(styled("flex-1"), plain(|e| e.flex_1().min_w_0()));
    assert_eq!(styled("grow"), plain(|e| e.flex_grow_1()));
    assert_eq!(styled("shrink-0"), plain(|e| e.flex_shrink_0()));
    assert_eq!(styled("min-w-0"), plain(|e| e.min_w_0()));
    assert_eq!(styled("wrap"), plain(|e| e.flex_wrap()));
    assert_ne!(styled("grow"), styled("flex-1"), "grow keeps its basis");
}

/// Given the four `items-*` words, when each is applied, then the
/// element gets that cross-axis alignment, each different from the others.
fn cross_axis_alignment() {
    let got = [
        styled("items-start"),
        styled("items-center"),
        styled("items-end"),
        styled("items-stretch"),
    ];
    assert_eq!(got[0], plain(|e| e.items_start()));
    assert_eq!(got[1], plain(|e| e.items_center()));
    assert_eq!(got[2], plain(|e| e.items_end()));
    assert_eq!(got[3], plain(|e| e.items_stretch()));
    for i in 0..4 {
        for j in i + 1..4 {
            assert_ne!(got[i], got[j], "{i} {j}");
        }
    }
}

/// Given the four `justify-*` words, when each is applied, then the
/// element gets that main-axis alignment, each different from the others.
fn main_axis_alignment() {
    let got = [
        styled("justify-start"),
        styled("justify-center"),
        styled("justify-end"),
        styled("justify-between"),
    ];
    assert_eq!(got[0], plain(|e| e.justify_start()));
    assert_eq!(got[1], plain(|e| e.justify_center()));
    assert_eq!(got[2], plain(|e| e.justify_end()));
    assert_eq!(got[3], plain(|e| e.justify_between()));
    for i in 0..4 {
        for j in i + 1..4 {
            assert_ne!(got[i], got[j], "{i} {j}");
        }
    }
}

/// Given `grid-cols-3` and `col-span-2`, when they are applied, then
/// the first makes the element a grid of three columns and the second spans two columns.
fn grid_columns_and_span() {
    assert_eq!(styled("grid-cols-3"), plain(|e| e.grid().grid_cols(3)));
    assert_eq!(styled("col-span-2"), plain(|e| e.col_span(2)));
    assert_ne!(styled("grid-cols-3"), styled("grid-cols-4"));
}

/// Given the six text size words, when each is applied, then the
/// font size is 0.75, 0.875, 1, 1.125, 1.25 and 1.5 rem.
fn text_sizes_follow_the_scale() {
    for (w, r) in [
        ("xs", 0.75),
        ("sm", 0.875),
        ("base", 1.0),
        ("lg", 1.125),
        ("xl", 1.25),
        ("2xl", 1.5),
    ] {
        let got = styled(&format!("text-{w}"));
        let want = plain(|e| e.text_size(rems(r)));
        assert_eq!(got.text.font_size, want.text.font_size, "text-{w}");
    }
}

/// Given the four weight words, when each is applied, then the weight
/// is 400, 500, 600 and 700.
fn text_weights_follow_the_scale() {
    for (w, n) in [
        ("normal", 400.0),
        ("medium", 500.0),
        ("semibold", 600.0),
        ("bold", 700.0),
    ] {
        let got = styled(&format!("font-{w}"));
        assert_eq!(got.text.font_weight, Some(FontWeight(n)), "font-{w}");
    }
}

/// Given `text-left`, `text-center`, `text-right`, `text-muted` and
/// `truncate`, when each is applied in light and dark, then the element gets that alignment,
/// the theme's muted foreground and a one-line cut.
fn text_alignment_muted_and_truncate() {
    assert_eq!(styled("text-left"), plain(|e| e.text_left()));
    assert_eq!(styled("text-center"), plain(|e| e.text_center()));
    assert_eq!(styled("text-right"), plain(|e| e.text_right()));
    assert_eq!(styled("truncate"), plain(|e| e.truncate()));
    for dark in [false, true] {
        let t = tokens(dark);
        assert_eq!(
            styled_in("text-muted", dark).text.color,
            Some(t.muted_foreground)
        );
    }
}

/// Given `bg-muted`, `bg-surface`, `bg-accent` and `border`, when each
/// is applied in light and dark, then the element gets the theme's muted, secondary and accent
/// backgrounds, and a one-pixel border in the border colour.
fn surfaces_and_border_come_from_the_theme() {
    for dark in [false, true] {
        let t = tokens(dark);
        assert_eq!(styled_in("bg-muted", dark), plain(|e| e.bg(t.muted)));
        assert_eq!(styled_in("bg-surface", dark), plain(|e| e.bg(t.secondary)));
        assert_eq!(styled_in("bg-accent", dark), plain(|e| e.bg(t.accent)));
        assert_eq!(
            styled_in("border", dark),
            plain(|e| e.border_1().border_color(t.border))
        );
    }
}

/// Given the seven radius words, when each is applied, then `rounded`
/// and `rounded-md` give the theme radius, `sm` half of it, `lg` the large radius, `xl` one
/// and a half times that, `full` fully round and `none` no radius.
fn radii_come_from_the_theme() {
    let t = tokens(false);
    assert_eq!(styled("rounded"), plain(|e| e.rounded(t.radius)));
    assert_eq!(styled("rounded-md"), plain(|e| e.rounded(t.radius)));
    assert_eq!(styled("rounded-sm"), plain(|e| e.rounded(t.radius * 0.5)));
    assert_eq!(styled("rounded-lg"), plain(|e| e.rounded(t.radius_lg)));
    assert_eq!(
        styled("rounded-xl"),
        plain(|e| e.rounded(t.radius_lg * 1.5))
    );
    assert_eq!(styled("rounded-full"), plain(|e| e.rounded_full()));
    assert_eq!(styled("rounded-none"), plain(|e| e.rounded_none()));
}

/// Given the tokens in light and in dark, when an `Accordion`'s box is styled, then it is full
/// width with a one-pixel border in the border colour, the large radius a `Card` has, and the
/// accordion's own surface, which is a colour that shows; a class still overrides the radius.
fn the_accordion_box_is_drawn_whole_like_a_card() {
    for dark in [false, true] {
        let t = tokens(dark);
        assert_eq!(
            plain(|e| style::accordion_box(e, &t)),
            plain(|e| e
                .w_full()
                .border_1()
                .border_color(t.border)
                .rounded(t.radius_lg)
                .bg(t.accordion)),
            "dark {dark}"
        );
        assert!(t.accordion.a > 0.0, "the surface shows, dark {dark}");
        assert_eq!(t.clear.a, 0.0, "sections draw no surface of their own");
    }
    let t = tokens(false);
    let boxed = plain(|e| style::accordion_box(e, &t));
    let square = app_styled_box(&t, "rounded-none");
    assert_ne!(boxed, square);
    assert_eq!(
        square,
        plain(|e| style::accordion_box(e, &t).rounded_none())
    );
}

/// The accordion box after the class attribute `class`, as the renderer applies it.
fn app_styled_box(t: &views_gpui::style::Tokens, class: &str) -> ui::StyleRefinement {
    theme_support::app(false).update(|cx| {
        let mut e = style::apply(style::accordion_box(ui::div(), t), Some(class), cx);
        ui::Styled::style(&mut e).clone()
    })
}

/// Given a class attribute that mixes `p-4` with words outside the
/// subset (`p-[13px]`, `bg-red-500`, `hover:bg-muted`, an unknown prefix `xl:`), when it is applied, then the element
/// gets only the padding of `p-4`: rejected words change nothing.
fn rejected_words_change_nothing() {
    assert_eq!(
        styled("p-[13px] bg-red-500 p-4 hover:bg-muted xl:p-8"),
        plain(|e| e.p(px(16.)))
    );
    assert_eq!(styled("text-[#f00] w-17"), plain(|e| e));
}

/// Given the tokens in light and dark, when a tone word outside the
/// list (`purple`, an empty word, `Danger`) is looked up, then it is drawn as `neutral` (the
/// foreground), and an unknown palette word is drawn as `chart-1`.
fn an_unknown_word_falls_back_to_neutral_or_the_first_series() {
    for dark in [false, true] {
        let t = tokens(dark);
        for w in ["purple", "", "Danger", "#ff0000"] {
            assert_eq!(style::tone(&t, w), style::tone(&t, "neutral"), "tone {w:?}");
            assert_eq!(style::palette(&t, w), t.chart[0], "palette {w:?}");
        }
    }
}

fn main() {
    runner::run(
        "tokens",
        &[
            (
                "each_tone_gives_its_theme_colour",
                each_tone_gives_its_theme_colour,
            ),
            (
                "each_palette_name_gives_its_theme_colour",
                each_palette_name_gives_its_theme_colour,
            ),
            (
                "series_colours_repeat_every_five",
                series_colours_repeat_every_five,
            ),
            (
                "spacing_steps_are_four_pixels_each",
                spacing_steps_are_four_pixels_each,
            ),
            (
                "size_steps_are_four_pixels_each",
                size_steps_are_four_pixels_each,
            ),
            ("gap_on_one_axis", gap_on_one_axis),
            ("padding_on_each_side", padding_on_each_side),
            ("full_width_and_height", full_width_and_height),
            ("flex_behaviour", flex_behaviour),
            ("cross_axis_alignment", cross_axis_alignment),
            ("main_axis_alignment", main_axis_alignment),
            ("grid_columns_and_span", grid_columns_and_span),
            ("text_sizes_follow_the_scale", text_sizes_follow_the_scale),
            (
                "text_weights_follow_the_scale",
                text_weights_follow_the_scale,
            ),
            (
                "text_alignment_muted_and_truncate",
                text_alignment_muted_and_truncate,
            ),
            (
                "surfaces_and_border_come_from_the_theme",
                surfaces_and_border_come_from_the_theme,
            ),
            ("radii_come_from_the_theme", radii_come_from_the_theme),
            (
                "the_accordion_box_is_drawn_whole_like_a_card",
                the_accordion_box_is_drawn_whole_like_a_card,
            ),
            (
                "rejected_words_change_nothing",
                rejected_words_change_nothing,
            ),
            (
                "an_unknown_word_falls_back_to_neutral_or_the_first_series",
                an_unknown_word_falls_back_to_neutral_or_the_first_series,
            ),
        ],
    );
}
