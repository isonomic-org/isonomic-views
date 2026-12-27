// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Math`: a formula typeset from its TeX. The headless side (`views_runtime::math`) reads
//! the TeX and places each part with widths measured here in the pane's own font; this file
//! paints the parts in the text color. A display formula sits on its own line, centred, and
//! scrolls sideways when it is wider than the pane. The formula is read out in words.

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
        let tex = self.s(id, "tex", frame).unwrap_or_default();
        let formula = parse_tex(&tex);
        let problem = formula.problems.first().map(|p| {
            (
                p.clone(),
                "it is drawn as written; see Math in the guide for what is supported".to_string(),
            )
        });
        self.rt.checked_found(id, "tex", frame, problem);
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
