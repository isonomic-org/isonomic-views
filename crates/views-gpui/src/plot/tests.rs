// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A plot writes its axis and its tooltip in the locale of the pane that drew it, even when
//! another pane, read in another language, drew after it: the canvas paints last.

use super::*;

fn german_plot() -> Plot {
    Plot {
        mark: Mark::Lines,
        stacked: false,
        labels: vec!["a".into(), "b".into()],
        xs: vec![None, None],
        series: vec![Drawn {
            label: "v".into(),
            color: Hsla::default(),
            values: vec![Some(1500.0), Some(2500.0)],
            spans: vec![],
        }],
        y_ticks: vec![0.0, 2000.0, 4000.0],
        x_ticks: vec![],
        sizes: vec![],
        size_range: None,
        grid: Hsla::default(),
        text: Hsla::default(),
        background: Hsla::default(),
        format: Some("number".into()),
        x_format: None,
        locale: Locale::of("de-DE"),
    }
}

#[test]
fn the_axis_and_the_tooltip_keep_the_panes_locale() {
    // An English pane drew last.
    crate::reader::set(views_runtime::Words::default(), Locale::english());
    let plot = german_plot();
    assert_eq!(
        axis_text(2000.0, &plot.y_ticks, plot.format.as_deref(), &plot.locale),
        "2.000"
    );
    let hit = Hit {
        index: 1,
        x: 0.0,
        dots: vec![(0, 0.0)],
    };
    let (title, rows) = plot.tip(&hit);
    assert_eq!(title, "b");
    assert_eq!(rows[0].2, "2.500");
}
