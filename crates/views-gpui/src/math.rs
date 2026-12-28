// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Math`: a formula typeset from its TeX. The headless side (`views_runtime::math`) reads
//! the TeX and places each part with widths measured here in the pane's own font; this file
//! paints the parts in the text color. A display formula sits on its own line, centred, and
//! scrolls sideways when it is wider than the pane. The formula is read out in words.
//!
//! Inside a sentence (`<Text>… <Math tex="…" /> …</Text>`) the formula is one piece of the
//! paragraph: the text keeps room for it with joined spaces, so it wraps with the words
//! around it, and it is painted over that room at the size of the paragraph's own text.

use ui::{
    AnyElement, App, Bounds, Context, FontStyle, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, PathBuilder, Pixels, Role, SharedString, StatefulInteractiveElement, Styled,
    TestSupportExt, TextAlign, TextRun, Window, canvas, div, fill, point, px, size,
};
use views_ir::NodeId;
use views_runtime::{
    Frame,
    math::{Item, MathBox, layout_math, parse_tex, spoken},
};

use crate::{ViewPane, style};

/// The room kept around a formula, as a share of its text size, so accents and roots are
/// not cut.
const ROOM: f32 = 0.15;

fn run(text: &str, italic: bool, bold: bool, color: Hsla, window: &Window) -> TextRun {
    let mut font = window.text_style().font();
    if italic {
        font.style = FontStyle::Italic;
    }
    if bold {
        font.weight = FontWeight::BOLD;
    }
    TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

impl ViewPane {
    pub(crate) fn math_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = style::tokens(cx);
        let formula = self.formula(id, frame);
        let display = self.flag(id, "display", frame);
        let em = style::math_size(display);
        let mut measure = |text: &str, italic: bool, bold: bool| -> f64 {
            let r = run(text, italic, bold, t.foreground, window);
            let line = window.text_system().shape_line(
                SharedString::from(text.to_string()),
                em,
                &[r],
                None,
            );
            (line.width.as_f32() / em.as_f32()) as f64
        };
        let laid = layout_math(&formula.atoms, display, &mut measure);
        let words = self
            .s(id, "label", frame)
            .unwrap_or_else(|| spoken(&formula.atoms));
        self.note(id, frame, &words);
        let e = em.as_f32();
        let room = ROOM * e;
        let (w, h) = (
            laid.w as f32 * e + 2.0 * room,
            (laid.asc + laid.desc) as f32 * e + 2.0 * room,
        );
        let color = t.foreground;
        let painted = laid.clone();
        let art = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| paint_math(&painted, em, room, color, bounds, window, cx),
        )
        .w(px(w))
        .h(px(h))
        .flex_none();
        let el = div()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::Math)
            .aria_label(words);
        if display {
            el.w_full()
                .overflow_x_scroll()
                .flex()
                .child(div().mx_auto().child(art))
                .into_any_element()
        } else {
            el.max_w_full()
                .overflow_x_scroll()
                .child(art)
                .into_any_element()
        }
    }
}

/// A formula placed in a sentence: the bytes of the paragraph it takes, its parts in em, and
/// its spoken form.
#[derive(Clone)]
pub(crate) struct InSentence {
    pub at: std::ops::Range<usize>,
    pub laid: MathBox,
    pub words: String,
}

/// The space that keeps a formula's room in a sentence: it does not break, so the formula
/// wraps with the words beside it.
const ROOM_MARK: char = '\u{a0}';

impl ViewPane {
    /// The formula of `id`, its first problem reported on `tex`.
    fn formula(&self, id: NodeId, frame: &Frame) -> views_runtime::math::Formula {
        let tex = self.s(id, "tex", frame).unwrap_or_default();
        let formula = parse_tex(&tex);
        let problem = formula.problems.first().map(|p| {
            (
                p.clone(),
                "it is drawn as written; see Math in the guide for what is supported".to_string(),
            )
        });
        self.rt.checked_found(id, "tex", frame, problem);
        formula
    }

    /// The formula of `id` laid out for a sentence, and the joined spaces that keep its room,
    /// measured in the run's font (the theme's monospace one when `mono`). Widths are measured
    /// in em, so the room fits the formula at any text size.
    pub(crate) fn in_sentence(
        &self,
        id: NodeId,
        frame: &Frame,
        mono: bool,
        cx: &App,
    ) -> (MathBox, String) {
        let t = style::tokens(cx);
        let formula = self.formula(id, frame);
        let ts = cx.text_system();
        let em = t.text;
        let face = |italic: bool, bold: bool| {
            let mut f = ui::font(t.font_family.clone());
            if italic {
                f.style = FontStyle::Italic;
            }
            if bold {
                f.weight = FontWeight::BOLD;
            }
            ts.resolve_font(&f)
        };
        let advance = |c: char, italic: bool, bold: bool| -> f64 {
            let w = (ts.advance(face(italic, bold), em, c))
                .map(|s| s.width.as_f32())
                .unwrap_or(em.as_f32() / 2.);
            (w / em.as_f32()) as f64
        };
        let mut measure = |text: &str, italic: bool, bold: bool| -> f64 {
            text.chars().map(|c| advance(c, italic, bold)).sum()
        };
        let laid = layout_math(&formula.atoms, false, &mut measure);
        let space = match mono {
            true => (ts.advance(
                ts.resolve_font(&ui::font(t.mono_font_family.clone())),
                em,
                ROOM_MARK,
            ))
            .map(|s| s.width.as_f32() as f64 / em.as_f32() as f64)
            .unwrap_or(0.5),
            false => advance(ROOM_MARK, false, false),
        }
        .max(0.05);
        let wide = laid.w + 2.0 * ROOM as f64;
        let n = (wide / space).ceil().max(1.0) as usize;
        (laid, ROOM_MARK.to_string().repeat(n))
    }
}

/// `body`, a paragraph laid out as `layout`, with its formulas painted over the room it
/// keeps for them, at the size of the text there. For assistive technology the paragraph is
/// read from `said`, its plain text with each formula in words in its place, under the
/// element ID given there, so the room is never read and each formula is read where it is.
pub(crate) fn with_formulas(
    body: AnyElement,
    layout: ui::TextLayout,
    formulas: Vec<InSentence>,
    color: Hsla,
    said: (ui::ElementId, String),
) -> AnyElement {
    if formulas.is_empty() {
        return body;
    }
    let art = canvas(
        |_, _, _| {},
        move |_, _, window, cx| {
            for f in &formulas {
                let (Some(p), Some(line)) = (
                    layout.position_for_index(f.at.start),
                    layout.line_layout_for_index(f.at.start),
                ) else {
                    continue;
                };
                let line = &line.unwrapped_layout;
                let em = line.font_size;
                let e = em.as_f32();
                let lh = layout.line_height().as_f32();
                let base = p.y.as_f32()
                    + (lh - (line.ascent + line.descent).as_f32()) / 2.
                    + line.ascent.as_f32();
                let room = ROOM * e;
                let top = base - room - f.laid.asc as f32 * e;
                let w = f.laid.w as f32 * e + 2.0 * room;
                let h = (f.laid.asc + f.laid.desc) as f32 * e + 2.0 * room;
                let bounds = Bounds::new(point(p.x, px(top)), size(px(w), px(h)));
                paint_math(&f.laid, em, room, color, bounds, window, cx);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div()
        .id(said.0)
        .test_support()
        .role(Role::Paragraph)
        .aria_label(said.1)
        .relative()
        .child(body)
        .child(art)
        .into_any_element()
}

fn paint_math(
    b: &MathBox,
    em: Pixels,
    room: f32,
    color: Hsla,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let e = em.as_f32();
    let base = (
        bounds.origin.x.as_f32() + room,
        bounds.origin.y.as_f32() + room + b.asc as f32 * e,
    );
    let at = |x: f64, y: f64| point(px(base.0 + x as f32 * e), px(base.1 + y as f32 * e));
    for it in &b.items {
        match it {
            Item::Glyph {
                text,
                x,
                y,
                size: s,
                italic,
                bold,
            } => {
                let fs = px(e * *s as f32);
                let r = run(text, *italic, *bold, color, window);
                let line = window.text_system().shape_line(
                    SharedString::from(text.clone()),
                    fs,
                    &[r],
                    None,
                );
                let lh = line.ascent + line.descent;
                let o = at(*x, *y);
                let _ = line.paint(
                    point(o.x, o.y - line.ascent),
                    lh,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            Item::Rule { x, y, w, h } => {
                let o = at(*x, *y);
                let sz = size(px(*w as f32 * e), px((*h as f32 * e).max(1.0)));
                window.paint_quad(fill(Bounds::new(o, sz), color));
            }
            Item::Stroke { points, width } => {
                let mut p = PathBuilder::stroke(px((*width as f32 * e).max(1.0)));
                for (i, (x, y)) in points.iter().enumerate() {
                    if i == 0 {
                        p.move_to(at(*x, *y));
                    } else {
                        p.line_to(at(*x, *y));
                    }
                }
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            }
            _ => {}
        }
    }
}
