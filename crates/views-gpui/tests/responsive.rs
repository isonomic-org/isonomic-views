// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout tests for responsive rules by the pane's width: `sm:`, `md:` and
//! `lg:` prefixes on the class subset, `Grid` columns that drop, and a pane resized across a
//! breakpoint keeping its nodes and state. Buttons serve as markers.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

#[path = "layout_support/mod.rs"]
mod layout_support;

use layout_support::{Shown, f, near, run};
use ui::{component::input::InputEvent, px};

/// Given `gap-2 md:gap-6 sm:p-2 lg:grid-cols-4`, and then
/// `xl:gap-2 md:hover:gap-2 md:p-[3px]`, when each is parsed, then the first has no bad word
/// and every word of the second is bad.
fn breakpoint_prefixes_parse_on_the_class_subset_only() {
    let (_, bad) = views_catalog::parse_class("gap-2 md:gap-6 sm:p-2 lg:grid-cols-4");
    assert!(bad.is_empty(), "{bad:?}");
    let (_, bad) = views_catalog::parse_class("xl:gap-2 md:hover:gap-2 md:p-[3px]");
    assert_eq!(bad, ["xl:gap-2", "md:hover:gap-2", "md:p-[3px]"]);
}

/// Given every class of a sample of the subset, when each is
/// written with each of the prefixes `sm:`, `md:` and `lg:`, then it parses exactly when the
/// bare class parses, for good and bad classes alike.
fn every_prefix_follows_the_bare_class() {
    let sample = [
        "gap-2",
        "p-4",
        "px-3",
        "w-full",
        "max-w-64",
        "grid-cols-3",
        "text-lg",
        "items-center",
        "justify-between",
        "gap-7",
        "w-17",
        "bg-red-500",
    ];
    for class in sample {
        let bare = views_catalog::parse_class(class).1.is_empty();
        for prefix in ["sm", "md", "lg"] {
            let word = format!("{prefix}:{class}");
            let ok = views_catalog::parse_class(&word).1.is_empty();
            assert_eq!(ok, bare, "{word}");
        }
    }
}

const GAPS: &str = r#"<View version="0.1"><Col class="gap-2 md:gap-6"><Button>a</Button><Button>b</Button></Col></View>"#;

fn gap(s: &mut Shown) -> f32 {
    let (a, b) = (s.bounds("Button", 0), s.bounds("Button", 1));
    f(b.origin.y - a.bottom())
}

/// Given `Col class="gap-2 md:gap-6"`, when the view is drawn in a
/// 400 px pane and in an 800 px pane, then the gap between its children is 8 px and 24 px:
/// the rule follows the pane's width.
fn a_prefixed_class_applies_from_its_breakpoint() {
    let mut narrow = Shown::open(GAPS, 400., 400.);
    assert!(narrow.codes().is_empty(), "{:?}", narrow.codes());
    let mut wide = Shown::open(GAPS, 800., 400.);
    assert_eq!((gap(&mut narrow), gap(&mut wide)), (8., 24.));
}

/// Given `Grid cols={{ base: 1, md: 2, lg: 4 }}` holding four
/// buttons, when it is drawn at pane widths 400, 800 and 1,200, then the buttons fall in 1,
/// 2 and 4 columns (counted as distinct left edges).
fn grid_columns_drop_at_narrow_widths() {
    let src = r#"<View version="0.1"><Grid cols={{ base: 1, md: 2, lg: 4 }}><Button>a</Button><Button>b</Button><Button>c</Button><Button>d</Button></Grid></View>"#;
    let mut got = Vec::new();
    for w in [400., 800., 1200.] {
        let mut s = Shown::open(src, w, 400.);
        let mut xs: Vec<i32> = (0..4)
            .map(|i| f(s.bounds("Button", i).origin.x).round() as i32)
            .collect();
        xs.sort();
        xs.dedup();
        got.push(xs.len());
    }
    assert_eq!(got, [1, 2, 4]);
}

const FIELD: &str = r#"<View version="0.1"><Col class="gap-2 md:gap-6"><Button>a</Button><Button>b</Button><TextField bind={local.name} /></Col><Row><Spacer /><Button>edge</Button></Row></View>"#;

/// Given a pane 400 px wide with text typed into a field, when the
/// window is resized to 800 px (across the `md` breakpoint), then the pane did widen (the
/// right-aligned button moved to the new edge), every node ID is the same, the field keeps
/// its state entity and its text, and the gap changes from 8 to 24 px.
fn crossing_a_breakpoint_keeps_nodes_and_state() {
    let mut s = Shown::open(FIELD, 400., 500.);
    let ids = s.nodes("Button");
    let pane = s.pane.clone();
    let field = s.node("TextField", 0);
    let input = s.cx.update(|cx| pane.read(cx).input(field)).expect("input");
    let i2 = input.clone();
    s.window(move |w, cx| {
        i2.update(cx, |st, cx| {
            st.set_value("typed", w, cx);
            cx.emit(InputEvent::Change);
        })
    });
    let before = gap(&mut s);
    s.resize(800., 500.);
    let edge = s.bounds("Button", 2);
    assert!(
        near(edge.right(), px(800. - 16.)),
        "edge at {}",
        f(edge.right())
    );
    assert_eq!(s.nodes("Button"), ids, "same nodes");
    let after =
        s.cx.update(|cx| pane.read(cx).input(field))
            .expect("input after");
    assert_eq!(after.entity_id(), input.entity_id(), "same state entity");
    assert_eq!(
        s.cx.update(|cx| after.read(cx).value().to_string()),
        "typed"
    );
    assert_eq!(
        (before, gap(&mut s)),
        (8., 24.),
        "the style follows the width"
    );
}

/// Given the same pane, when it is resized in ten steps from 400 to
/// 1,200 px and back, then the number of component states never changes and the gap is
/// 8 px exactly at the widths under the `md` breakpoint (720 px) and 24 px at or above it.
fn a_dragged_pane_rebuilds_no_state() {
    let mut s = Shown::open(FIELD, 400., 500.);
    let pane = s.pane.clone();
    let states = s.cx.update(|cx| pane.read(cx).state_count());
    let mut widths: Vec<f32> = (0..=10).map(|i| 400. + 80. * i as f32).collect();
    widths.extend((0..10).rev().map(|i| 400. + 80. * i as f32));
    let mut seen = Vec::new();
    for w in widths {
        s.resize(w, 500.);
        assert_eq!(
            s.cx.update(|cx| pane.read(cx).state_count()),
            states,
            "at {w}"
        );
        seen.push((w, gap(&mut s)));
    }
    for (w, g) in seen {
        let want = if w >= 720. { 24. } else { 8. };
        assert_eq!(g, want, "gap at {w}");
    }
}

fn main() {
    run(
        "lay-responsive",
        &[
            (
                "breakpoint_prefixes_parse_on_the_class_subset_only",
                breakpoint_prefixes_parse_on_the_class_subset_only,
            ),
            (
                "every_prefix_follows_the_bare_class",
                every_prefix_follows_the_bare_class,
            ),
            (
                "a_prefixed_class_applies_from_its_breakpoint",
                a_prefixed_class_applies_from_its_breakpoint,
            ),
            (
                "grid_columns_drop_at_narrow_widths",
                grid_columns_drop_at_narrow_widths,
            ),
            (
                "crossing_a_breakpoint_keeps_nodes_and_state",
                crossing_a_breakpoint_keeps_nodes_and_state,
            ),
            (
                "a_dragged_pane_rebuilds_no_state",
                a_dragged_pane_rebuilds_no_state,
            ),
        ],
    );
}
