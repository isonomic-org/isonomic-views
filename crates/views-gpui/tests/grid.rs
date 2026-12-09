// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless window tests for `Grid`: equal columns filled in order, `cols`, `col-span-N`,
//! columns by a least width, row span and unequal tracks.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "grid_support/mod.rs"]
mod grid_support;

use grid_support::{Shown, f, probe, run};
use ui::{Bounds, Pixels};

const W: f32 = 480.;
/// The width inside the view's 16 px padding.
const INNER: f32 = W - 32.;
const GAP: f32 = 12.;

fn near(a: f32, b: f32, what: &str) {
    assert!((a - b).abs() <= 1.0, "{what}: {a} is not {b}");
}

/// A grid with `props` and `class` holding `n` measurable cells, the first with `first`.
fn grid(props: &str, n: usize, first: &str) -> String {
    let cells: String = (0..n)
        .map(|i| probe(&format!("C{i}"), if i == 0 { first } else { "" }))
        .collect();
    format!(r#"<View version="0.1"><Grid{props}>{cells}</Grid></View>"#)
}

fn cells(s: &mut Shown, n: usize) -> Vec<Bounds<Pixels>> {
    (0..n).map(|i| s.text_bounds("Text", i)).collect()
}

/// Distinct left edges, rounded, in order.
fn columns(b: &[Bounds<Pixels>]) -> Vec<i32> {
    let mut xs: Vec<i32> = b.iter().map(|r| f(r.left()).round() as i32).collect();
    xs.sort();
    xs.dedup();
    xs
}

fn col_width(n: f32) -> f32 {
    (INNER - (n - 1.) * GAP) / n
}

/// Given `Grid cols={3}` with seven cells, when drawn, then there
/// are three equal columns 12 px apart, three rows, and the seventh cell starts the third row.
fn a_grid_fills_equal_columns_row_by_row() {
    let mut s = Shown::new(&grid(" cols={3}", 7, ""), W, 400.);
    let b = cells(&mut s, 7);
    assert_eq!(columns(&b).len(), 3);
    for r in &b {
        near(f(r.size.width), col_width(3.), "equal columns");
    }
    near(f(b[1].left()) - f(b[0].right()), GAP, "column gap");
    near(f(b[6].left()), 16., "the seventh cell starts a row");
    assert!(f(b[6].top()) > f(b[3].top()), "on the third row");
    near(f(b[3].top()) - f(b[0].bottom()), GAP, "row gap");
}

/// Given `Grid cols={3}` whose first cell has `col-span-2`, when
/// drawn, then that cell is two columns and a gap wide and the next cell takes the third
/// column of the same row.
fn col_span_widens_a_cell() {
    let mut s = Shown::new(&grid(" cols={3}", 3, "col-span-2"), W, 400.);
    let b = cells(&mut s, 3);
    near(
        f(b[0].size.width),
        2. * col_width(3.) + GAP,
        "two columns wide",
    );
    near(f(b[1].top()), f(b[0].top()), "the next cell shares the row");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given a three-column grid of nine cells, when drawn, then cell
/// k is in row k / 3 and column k % 3, the reading order the reference products all use.
fn cells_are_placed_in_reading_order() {
    let mut s = Shown::new(&grid(" cols={3}", 9, ""), W, 400.);
    let b = cells(&mut s, 9);
    for k in 0..9 {
        near(f(b[k].left()), f(b[k % 3].left()), "column");
        near(f(b[k].top()), f(b[(k / 3) * 3].top()), "row");
    }
}

/// Given a `Grid` without `cols`, when drawn, then it has two
/// columns; given `cols={7}`, then the renderer keeps it to six.
fn cols_defaults_to_two_and_stops_at_six() {
    let mut s = Shown::new(&grid("", 4, ""), W, 400.);
    let b = cells(&mut s, 4);
    assert_eq!(columns(&b).len(), 2, "default two columns");
    near(f(b[0].size.width), col_width(2.), "half width");
    let mut s = Shown::new(&grid(" cols={7}", 8, ""), W, 400.);
    let b = cells(&mut s, 8);
    assert_eq!(columns(&b).len(), 6, "at most six columns");
}

/// Given every `cols` from 1 to 6 and 1 to 8 cells, when each grid
/// is drawn, then it shows min(cols, cells) columns of the same width, each cols-th share of
/// the row.
fn every_column_count_gives_equal_columns() {
    for cols in 1..=6usize {
        for n in [1, cols, cols + 2] {
            let mut s = Shown::new(&grid(&format!(" cols={{{cols}}}"), n, ""), W, 600.);
            let b = cells(&mut s, n);
            assert_eq!(columns(&b).len(), cols.min(n), "cols={cols} n={n}");
            for r in &b {
                near(
                    f(r.size.width),
                    col_width(cols as f32),
                    &format!("cols={cols} n={n}"),
                );
            }
        }
    }
}

/// Given `Grid min="32"` (columns at least 128 px) in a 480 px pane,
/// when drawn, then it validates with no diagnostic and fits three columns.
fn min_fits_as_many_columns_as_the_width_allows() {
    let mut s = Shown::new(&grid(" min=\"32\"", 6, ""), W, 400.);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let b = cells(&mut s, 6);
    assert_eq!(columns(&b).len(), 3, "three 128 px columns fit in 448 px");
}

/// Given `Grid cols={6} min="32"` in a 240 px pane, when drawn,
/// then the minimum width wins and the cells stack in one column.
fn min_drops_columns_in_a_narrow_pane() {
    let mut s = Shown::new(&grid(" cols={6} min=\"32\"", 4, ""), 240., 400.);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let b = cells(&mut s, 4);
    assert_eq!(columns(&b).len(), 1, "one column of at least 128 px");
}

/// Given a two-column grid whose first cell has `row-span-2`, when drawn, then the class is
/// accepted, the second cell sits beside the first, and the third goes under the second, in
/// the second column, because the first still fills its column there.
fn row_span_makes_a_cell_two_rows_tall() {
    let mut s = Shown::new(&grid(" cols={2}", 3, "row-span-2"), W, 400.);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let b = cells(&mut s, 3);
    near(f(b[0].top()), f(b[1].top()), "the second beside the first");
    near(f(b[1].left()), f(b[2].left()), "both beside the tall cell");
    assert!(
        f(b[2].top()) >= f(b[1].bottom()),
        "the third under the second"
    );
}

/// Given `Grid tracks="1fr 2fr"`, when drawn, then it validates
/// with no diagnostic and the second column is twice as wide as the first.
fn tracks_give_unequal_columns() {
    let mut s = Shown::new(&grid(" tracks=\"1fr 2fr\"", 2, ""), W, 400.);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let b = cells(&mut s, 2);
    let one = (INNER - GAP) / 3.;
    near(f(b[0].size.width), one, "1fr");
    near(f(b[1].size.width), 2. * one, "2fr");
}

fn main() {
    run(&[
        (
            "a_grid_fills_equal_columns_row_by_row",
            a_grid_fills_equal_columns_row_by_row,
        ),
        ("col_span_widens_a_cell", col_span_widens_a_cell),
        (
            "cells_are_placed_in_reading_order",
            cells_are_placed_in_reading_order,
        ),
        (
            "cols_defaults_to_two_and_stops_at_six",
            cols_defaults_to_two_and_stops_at_six,
        ),
        (
            "every_column_count_gives_equal_columns",
            every_column_count_gives_equal_columns,
        ),
        (
            "min_fits_as_many_columns_as_the_width_allows",
            min_fits_as_many_columns_as_the_width_allows,
        ),
        (
            "min_drops_columns_in_a_narrow_pane",
            min_drops_columns_in_a_narrow_pane,
        ),
        (
            "row_span_makes_a_cell_two_rows_tall",
            row_span_makes_a_cell_two_rows_tall,
        ),
        ("tracks_give_unequal_columns", tracks_give_unequal_columns),
    ]);
}
