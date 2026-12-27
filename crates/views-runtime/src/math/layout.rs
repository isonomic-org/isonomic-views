// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Places a formula's parts. Sizes are in em of the formula's text size; `y` grows
//! downward from the baseline. Glyph widths come from the caller, who has the fonts.

use super::parse::Atom;
use super::symbols::Class;

/// Glyph height above and below the baseline, and the axis fractions centre on.
const ASC: f64 = 0.75;
const DESC: f64 = 0.25;
const AXIS: f64 = 0.25;
/// Thickness of a fraction bar or a root's line.
pub const RULE: f64 = 0.06;
/// Scripts and the parts of an inline fraction are this much smaller.
const SCRIPT: f64 = 0.7;
const SMALLEST: f64 = 0.5;
/// A large operator in display form is this much bigger.
const BIG: f64 = 1.4;

/// One thing to draw.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Item {
    /// Text with its baseline at `y`, at `size` em.
    Glyph {
        text: String,
        x: f64,
        y: f64,
        size: f64,
        italic: bool,
        bold: bool,
    },
    /// A filled bar from its top-left corner.
    Rule { x: f64, y: f64, w: f64, h: f64 },
    /// A line through these points, this thick.
    Stroke { points: Vec<(f64, f64)>, width: f64 },
}

/// A placed formula, or part of one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MathBox {
    pub w: f64,
    pub asc: f64,
    pub desc: f64,
    pub items: Vec<Item>,
}

impl MathBox {
    fn shifted(mut self, dx: f64, dy: f64) -> Vec<Item> {
        for it in &mut self.items {
            match it {
                Item::Glyph { x, y, .. } | Item::Rule { x, y, .. } => {
                    *x += dx;
                    *y += dy;
                }
                Item::Stroke { points, .. } => {
                    for p in points {
                        p.0 += dx;
                        p.1 += dy;
                    }
                }
            }
        }
        self.items
    }
}

/// How wide text is, in em at size 1.
pub trait Measure {
    fn width(&mut self, text: &str, italic: bool, bold: bool) -> f64;
}

impl<F: FnMut(&str, bool, bool) -> f64> Measure for F {
    fn width(&mut self, text: &str, italic: bool, bold: bool) -> f64 {
        self(text, italic, bold)
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    size: f64,
    display: bool,
    bold: bool,
    upright: bool,
}

impl Ctx {
    fn smaller(self) -> Ctx {
        Ctx {
            size: (self.size * SCRIPT).max(SMALLEST),
            display: false,
            ..self
        }
    }
}

/// Places `atoms` at text size 1; `display` sets large operators big with limits above and
/// below, and fractions at full size.
pub fn layout_math(atoms: &[Atom], display: bool, m: &mut dyn Measure) -> MathBox {
    let cx = Ctx {
        size: 1.0,
        display,
        bold: false,
        upright: false,
    };
    list(atoms, cx, m)
}

fn class_of(a: &Atom) -> Class {
    match a {
        Atom::Sym { class, .. } => *class,
        Atom::Scripts { base, .. } => class_of(base),
        Atom::Func { .. } => Class::Big,
        _ => Class::Ord,
    }
}

fn list(atoms: &[Atom], cx: Ctx, m: &mut dyn Measure) -> MathBox {
    let mut out = MathBox::default();
    let mut prev: Option<Class> = None;
    for (i, a) in atoms.iter().enumerate() {
        let mut class = class_of(a);
        // An operator with nothing on its left is a sign, as in -x.
        if class == Class::Bin
            && matches!(
                prev,
                None | Some(Class::Bin | Class::Rel | Class::Open | Class::Punct)
            )
        {
            class = Class::Ord;
        }
        let next_is_end = i + 1 == atoms.len();
        if class == Class::Bin && next_is_end {
            class = Class::Ord;
        }
        let full = cx.size >= 1.0;
        let gap = match (prev, class) {
            (Some(_), Class::Rel) if full => 0.28,
            (Some(_), Class::Bin) if full => 0.22,
            (Some(Class::Rel), _) if full => 0.28,
            (Some(Class::Bin), _) if full => 0.22,
            (Some(Class::Punct), _) => 0.17,
            (Some(Class::Big), Class::Ord | Class::Open) => 0.17,
            _ => 0.0,
        } * cx.size;
        let b = atom(a, cx, m);
        let x = out.w + gap;
        out.asc = out.asc.max(b.asc);
        out.desc = out.desc.max(b.desc);
        out.w = x + b.w;
        out.items.extend(b.shifted(x, 0.0));
        prev = Some(class);
    }
    out
}

fn glyph(text: &str, italic: bool, cx: Ctx, m: &mut dyn Measure) -> MathBox {
    let italic = italic && !cx.upright && !cx.bold;
    MathBox {
        w: m.width(text, italic, cx.bold) * cx.size,
        asc: ASC * cx.size,
        desc: DESC * cx.size,
        items: vec![Item::Glyph {
            text: text.into(),
            x: 0.0,
            y: 0.0,
            size: cx.size,
            italic,
            bold: cx.bold,
        }],
    }
}

fn atom(a: &Atom, cx: Ctx, m: &mut dyn Measure) -> MathBox {
    match a {
        Atom::Sym {
            text,
            class,
            italic,
            ..
        } => {
            if *class == Class::Big && cx.display {
                let big = Ctx {
                    size: cx.size * BIG,
                    ..cx
                };
                let mut b = glyph(text, false, big, m);
                // Centred on the axis.
                let dy = (ASC - DESC) / 2.0 * big.size - AXIS * cx.size;
                b.asc -= dy;
                b.desc += dy;
                for it in &mut b.items {
                    if let Item::Glyph { y, .. } = it {
                        *y += dy;
                    }
                }
                b
            } else {
                glyph(text, *italic, cx, m)
            }
        }
        Atom::Func { name, .. } => glyph(name, false, cx, m),
        Atom::Text(t) => glyph(
            t,
            false,
            Ctx {
                upright: true,
                ..cx
            },
            m,
        ),
        Atom::Source(s) => glyph(
            s,
            false,
            Ctx {
                upright: true,
                ..cx
            },
            m,
        ),
        Atom::Space(w) => MathBox {
            w: w * cx.size,
            ..MathBox::default()
        },
        Atom::Group(atoms) => list(atoms, cx, m),
        Atom::Font { bold, body } => atom(
            body,
            Ctx {
                bold: *bold || cx.bold,
                upright: true,
                ..cx
            },
            m,
        ),
        Atom::Scripts { base, sup, sub } => scripts(base, sup.as_deref(), sub.as_deref(), cx, m),
        Atom::Frac(a, b) => frac(a, b, cx, m),
        Atom::Sqrt { body, index } => sqrt(body, index.as_deref(), cx, m),
        Atom::Fenced { open, body, close } => fenced(open, body, close, cx, m),
        Atom::Over { body, mark } => over(body, mark, cx, m),
    }
}

fn limits_below(base: &Atom, cx: Ctx) -> bool {
    cx.display
        && match base {
            Atom::Sym { class, text, .. } => {
                *class == Class::Big
                    && !text.contains('∫')
                    && !text.contains('∬')
                    && !text.contains('∮')
            }
            Atom::Func { limits, .. } => *limits,
            _ => false,
        }
}

fn scripts(
    base: &Atom,
    sup: Option<&Atom>,
    sub: Option<&Atom>,
    cx: Ctx,
    m: &mut dyn Measure,
) -> MathBox {
    let b = atom(base, cx, m);
    let small = cx.smaller();
    let up = sup.map(|a| atom(a, small, m));
    let down = sub.map(|a| atom(a, small, m));
    if limits_below(base, cx) {
        let w = [
            Some(b.w),
            up.as_ref().map(|u| u.w),
            down.as_ref().map(|d| d.w),
        ]
        .into_iter()
        .flatten()
        .fold(0.0, f64::max);
        let gap = 0.1 * cx.size;
        let mut out = MathBox {
            w,
            asc: b.asc,
            desc: b.desc,
            items: vec![],
        };
        if let Some(u) = up {
            let y = -(b.asc + gap + u.desc);
            out.asc = b.asc + gap + u.desc + u.asc;
            out.items.extend(u.clone().shifted((w - u.w) / 2.0, y));
        }
        if let Some(d) = down {
            let y = b.desc + gap + d.asc;
            out.desc = y + d.desc;
            out.items.extend(d.clone().shifted((w - d.w) / 2.0, y));
        }
        out.items.extend(b.clone().shifted((w - b.w) / 2.0, 0.0));
        return out;
    }
    let mut out = MathBox {
        w: b.w,
        asc: b.asc,
        desc: b.desc,
        items: b.items.clone(),
    };
    let x = b.w + 0.04 * cx.size;
    let mut right = x;
    let rise = (b.asc - 0.35 * cx.size).max(0.4 * cx.size);
    let mut drop = (b.desc + 0.05 * cx.size).max(0.22 * cx.size);
    if let (Some(u), Some(d)) = (&up, &down) {
        // Keep the two apart.
        let clear = (rise - u.desc) - (drop - d.asc);
        if clear < 0.15 * cx.size {
            drop += 0.15 * cx.size - clear;
        }
    }
    if let Some(u) = up {
        out.asc = out.asc.max(rise + u.asc);
        right = right.max(x + u.w);
        out.items.extend(u.shifted(x, -rise));
    }
    if let Some(d) = down {
        out.desc = out.desc.max(drop + d.desc);
        right = right.max(x + d.w);
        out.items.extend(d.shifted(x, drop));
    }
    out.w = right;
    out
}

fn frac(a: &Atom, b: &Atom, cx: Ctx, m: &mut dyn Measure) -> MathBox {
    let part = if cx.display {
        Ctx {
            display: false,
            ..cx
        }
    } else {
        cx.smaller()
    };
    let top = atom(a, part, m);
    let bot = atom(b, part, m);
    let pad = 0.12 * cx.size;
    let w = top.w.max(bot.w) + 2.0 * pad;
    let axis = -AXIS * cx.size;
    let rule = RULE * cx.size;
    let gap = 0.12 * cx.size;
    let top_y = axis - rule / 2.0 - gap - top.desc;
    let bot_y = axis + rule / 2.0 + gap + bot.asc;
    let mut items = vec![Item::Rule {
        x: pad / 2.0,
        y: axis - rule / 2.0,
        w: w - pad,
        h: rule,
    }];
    let (asc, desc) = (-(top_y - top.asc), bot_y + bot.desc);
    items.extend(top.clone().shifted((w - top.w) / 2.0, top_y));
    items.extend(bot.clone().shifted((w - bot.w) / 2.0, bot_y));
    MathBox {
        w,
        asc,
        desc,
        items,
    }
}

fn sqrt(body: &Atom, index: Option<&Atom>, cx: Ctx, m: &mut dyn Measure) -> MathBox {
    let b = atom(body, cx, m);
    let s = cx.size;
    let sign = 0.6 * s;
    let top = b.asc + 0.14 * s;
    let bottom = b.desc.max(0.1 * s);
    let line = RULE * s;
    let mut items = vec![Item::Stroke {
        points: vec![
            (0.05 * s, -0.25 * s),
            (0.18 * s, -0.33 * s),
            (0.34 * s, bottom),
            (sign - 0.05 * s, -top),
            (sign + b.w + 0.08 * s, -top),
        ],
        width: line,
    }];
    let mut asc = top + line;
    if let Some(i) = index {
        let tiny = Ctx {
            size: (s * 0.5).max(SMALLEST * 0.8),
            display: false,
            ..cx
        };
        let ib = atom(i, tiny, m);
        let y = -(0.45 * s);
        asc = asc.max(-y + ib.asc);
        items.extend(ib.shifted(0.0, y));
    }
    items.extend(b.clone().shifted(sign, 0.0));
    MathBox {
        w: sign + b.w + 0.12 * s,
        asc,
        desc: bottom.max(b.desc),
        items,
    }
}

fn fenced(open: &str, body: &[Atom], close: &str, cx: Ctx, m: &mut dyn Measure) -> MathBox {
    let b = list(body, cx, m);
    // Brackets grow, centred on the axis, to cover what they hold.
    let axis = AXIS * cx.size;
    let reach = (b.asc - axis)
        .max(b.desc + axis)
        .max((ASC + DESC) / 2.0 * cx.size);
    let g = Ctx {
        size: 2.0 * reach / (ASC + DESC),
        upright: true,
        ..cx
    };
    let dy = (ASC - DESC) / 2.0 * g.size - axis;
    let mut out = MathBox {
        w: 0.0,
        asc: b.asc.max(axis + reach),
        desc: b.desc.max(reach - axis),
        items: vec![],
    };
    for (i, d) in [open, "", close].iter().enumerate() {
        let part = if i == 1 {
            b.clone()
        } else if d.is_empty() {
            continue;
        } else {
            let mut gb = glyph(d, false, g, m);
            // Tall brackets are drawn narrower than their size suggests.
            gb.w =
                gb.w.min(0.5 * g.size)
                    .max(m.width(d, false, false) * cx.size);
            gb
        };
        let y = if i == 1 { 0.0 } else { dy };
        let x = out.w;
        out.w += part.w;
        out.items.extend(part.shifted(x, y));
    }
    out
}

fn over(body: &Atom, mark: &str, cx: Ctx, m: &mut dyn Measure) -> MathBox {
    let b = atom(body, cx, m);
    let s = cx.size;
    let mut out = MathBox {
        w: b.w,
        asc: b.asc + 0.2 * s,
        desc: b.desc,
        items: vec![],
    };
    if mark == "‾" {
        out.items.push(Item::Rule {
            x: 0.0,
            y: -(b.asc + 0.1 * s),
            w: b.w,
            h: RULE * s,
        });
    } else {
        let mk = glyph(
            mark,
            false,
            Ctx {
                upright: true,
                ..cx
            },
            m,
        );
        out.asc = b.asc + 0.25 * s;
        out.items
            .extend(mk.clone().shifted((b.w - mk.w) / 2.0, -(b.asc - 0.55 * s)));
    }
    out.items.extend(b.items);
    out
}

#[cfg(test)]
mod tests {
    use super::super::parse::parse_tex;
    use super::*;

    fn mono(t: &str, _: bool, _: bool) -> f64 {
        t.chars().count() as f64 * 0.5
    }

    fn lay(tex: &str, display: bool) -> MathBox {
        layout_math(&parse_tex(tex).atoms, display, &mut mono)
    }

    #[test]
    fn spaces_operators_and_signs() {
        // a + b: two glyphs and two operator gaps.
        let b = lay("a+b", false);
        assert!((b.w - (1.5 + 0.44)).abs() < 1e-9, "{}", b.w);
        // A leading minus is a sign and takes no gap.
        assert!((lay("-b", false).w - 1.0).abs() < 1e-9);
    }

    #[test]
    fn scripts_rise_and_shrink() {
        let b = lay("x^2", false);
        let Item::Glyph { y, size, .. } = &b.items[1] else {
            panic!()
        };
        assert!(*y < 0.0 && *size < 1.0);
        assert!(b.asc > ASC);
    }

    #[test]
    fn fractions_stack_over_a_bar() {
        let b = lay(r"\frac{a}{b}", true);
        assert!(b.items.iter().any(|i| matches!(i, Item::Rule { .. })));
        assert!(b.asc > ASC && b.desc > DESC);
        let inline = lay(r"\frac{a}{b}", false);
        assert!(inline.asc < b.asc);
    }

    #[test]
    fn limits_go_below_in_display_only() {
        let d = lay(r"\sum_{i=1}^n i", true);
        let t = lay(r"\sum_{i=1}^n i", false);
        assert!(d.asc > t.asc && d.desc > t.desc);
    }

    #[test]
    fn roots_and_fences_cover_what_they_hold() {
        let r = lay(r"\sqrt{\frac{a}{b}}", true);
        assert!(r.items.iter().any(|i| matches!(i, Item::Stroke { .. })));
        let f = lay(r"\left( \frac{a}{b} \right)", true);
        let sizes: Vec<f64> = f
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Glyph { text, size, .. } if text == "(" => Some(*size),
                _ => None,
            })
            .collect();
        assert!(sizes[0] > 1.0);
    }
}
