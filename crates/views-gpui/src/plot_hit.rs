// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a canvas chart shows a value for: the record under the pointer or the one the
//! keyboard is on, a dot on each series there, and the box of values beside them.

use ui::{Hsla, Pixels, Point, Size};
use views_runtime::{Value, format_or_text};

use crate::{
    plot::{Mark, Plot, share},
    style,
};

/// The point shown: the record, the crosshair's place along x when there is one, and a dot
/// per series that has a value there (its place among the drawn series, and where it is).
pub(crate) struct Hit {
    pub(crate) index: usize,
    pub(crate) cross: Option<f32>,
    pub(crate) dots: Vec<(usize, f32, f32)>,
}

impl Plot {
    /// What is under `at`, a point in a plot area of `size`. Along bars, lines and areas
    /// that is the record whose band `at` is in; in a scatter chart, the dot nearest to it
    /// within a hit radius.
    pub(crate) fn hit(&self, at: Point<Pixels>, area: Size<Pixels>) -> Option<Hit> {
        let (w, h) = (area.width.as_f32(), area.height.as_f32());
        let (ax, ay) = (at.x.as_f32(), at.y.as_f32());
        if !(0. ..=w).contains(&ax) || !(0. ..=h).contains(&ay) {
            return None;
        }
        if self.mark == Mark::Dots {
            let x = |v: f64| w * share(v, &self.x_ticks);
            let reach = style::step(3).as_f32();
            let mut best: Option<(f32, usize, usize)> = None;
            for (s, d) in self.series.iter().enumerate() {
                for (i, (xv, yv)) in self.xs.iter().zip(&d.values).enumerate() {
                    let (Some(xv), Some(yv)) = (xv, yv) else {
                        continue;
                    };
                    let far = (x(*xv) - ax).hypot(self.value_px(*yv, w, h) - ay);
                    if far <= reach.max(self.radius(i)) && best.is_none_or(|b| far < b.0) {
                        best = Some((far, s, i));
                    }
                }
            }
            let (_, s, i) = best?;
            return self.dot_hit(s, i, area);
        }
        let n = self.labels.len();
        if n == 0 {
            return None;
        }
        if self.mark == Mark::Cells {
            let (cw, ch) = self.cell(w, h);
            let i = ((ay / ch) as usize).min(n - 1);
            let j = ((ax / cw) as usize).min(self.series.len().checked_sub(1)?);
            self.series[j].values.get(i).copied().flatten()?;
            let dot = (j, (j as f32 + 0.5) * cw, (i as f32 + 0.5) * ch);
            return Some(Hit {
                index: i,
                cross: None,
                dots: vec![dot],
            });
        }
        let step = self.step(w, h);
        let along = if self.horizontal { ay } else { ax };
        self.at(((along / step) as usize).min(n - 1), area)
    }

    /// Record `i` of a bar, line or area chart, as the keyboard shows it; in a scatter
    /// chart, the dot of the first series that has one there.
    pub(crate) fn at(&self, i: usize, area: Size<Pixels>) -> Option<Hit> {
        let (w, h) = (area.width.as_f32(), area.height.as_f32());
        if self.mark == Mark::Dots {
            let s =
                (self.series.iter()).position(|d| d.values.get(i).copied().flatten().is_some())?;
            return self.dot_hit(s, i, area);
        }
        if i >= self.labels.len() {
            return None;
        }
        if self.mark == Mark::Cells {
            let (cw, ch) = self.cell(w, h);
            let dots = (self.series.iter().enumerate())
                .filter(|(_, d)| d.values.get(i).copied().flatten().is_some())
                .map(|(j, _)| (j, (j as f32 + 0.5) * cw, (i as f32 + 0.5) * ch))
                .collect();
            return Some(Hit {
                index: i,
                cross: None,
                dots,
            });
        }
        let mid = (i as f32 + 0.5) * self.step(w, h);
        let dots = (self.series.iter().enumerate())
            .filter_map(|(s, d)| {
                let v = (*d.values.get(i)?)?;
                let top = match self.mark {
                    Mark::Lines => v,
                    _ if self.stacked => d.spans.get(i)?.1,
                    _ => v,
                };
                let at = self.value_px(top, w, h);
                Some(if self.horizontal {
                    (s, at, mid)
                } else {
                    (s, mid, at)
                })
            })
            .collect();
        Some(Hit {
            index: i,
            cross: (!self.horizontal).then_some(mid),
            dots,
        })
    }

    fn dot_hit(&self, s: usize, i: usize, area: Size<Pixels>) -> Option<Hit> {
        let (w, h) = (area.width.as_f32(), area.height.as_f32());
        let xv = self.xs.get(i).copied().flatten()?;
        let yv = self.series.get(s)?.values.get(i).copied().flatten()?;
        let x = w * share(xv, &self.x_ticks);
        Some(Hit {
            index: i,
            cross: Some(x),
            dots: vec![(s, x, self.value_px(yv, w, h))],
        })
    }

    /// The tooltip's title and rows (color, name, value) for `hit`.
    pub(crate) fn tip(&self, hit: &Hit) -> (String, Vec<(Hsla, String, String)>) {
        let text = |v: f64, f: Option<&str>| format_or_text(&Value::Num(v), f);
        let fmt = self.format.as_deref();
        if self.mark == Mark::Dots {
            let Some(&(s, _, _)) = hit.dots.first() else {
                return (String::new(), vec![]);
            };
            let d = &self.series[s];
            let mut rows = Vec::new();
            if let Some(Some(x)) = self.xs.get(hit.index) {
                rows.push((d.color, "x".into(), text(*x, self.x_format.as_deref())));
            }
            if let Some(Some(y)) = d.values.get(hit.index) {
                rows.push((d.color, "y".into(), text(*y, fmt)));
            }
            if let Some(Some(z)) = self.sizes.get(hit.index) {
                rows.push((d.color, "size".into(), text(*z, None)));
            }
            return (d.label.to_string(), rows);
        }
        let rows = (hit.dots.iter())
            .filter_map(|(s, _, _)| {
                let d = &self.series[*s];
                let v = (*d.values.get(hit.index)?)?;
                let color = if self.mark == Mark::Cells {
                    self.heat(v)
                } else {
                    d.color
                };
                Some((color, d.label.to_string(), text(v, fmt)))
            })
            .collect();
        let title = self.labels.get(hit.index).map(|l| l.to_string());
        (title.unwrap_or_default(), rows)
    }

    /// The color of the series drawn `s`-th.
    pub(crate) fn color(&self, s: usize) -> Hsla {
        self.series.get(s).map(|d| d.color).unwrap_or_default()
    }

    /// How many records the keyboard walks.
    pub(crate) fn len(&self) -> usize {
        self.labels.len()
    }
}
