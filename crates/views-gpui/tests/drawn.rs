// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Drawing`, `Diagram` and `Math` drawn in a headless window: shapes paint, a press on a
//! shape or a node runs its actions, a bad view box draws a note and a warning, a diagram's
//! nodes are read out with what they lead to, a formula is read out in words, every prefix
//! of a view that uses them draws, and Escape in a view tells the app.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

mod kbd_support;

use kbd_support::{Shown, run};
use ui::{ElementId, test::TestWindowExt};
use views_gpui::ViewEvent;
use views_runtime::Value;

/// The ID of a part of the first instance of the `nth` `tag`: `v<node>-<hash>` becomes
/// `<part><node>-<hash>`.
fn part_id(s: &mut Shown, tag: &str, part: &str) -> ElementId {
    let ElementId::Name(base) = s.eid(tag, 0) else {
        panic!("a named id")
    };
    ElementId::Name(format!("{part}{}", &base[1..]).into())
}

fn local(s: &mut Shown, path: &str) -> Value {
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.read(cx).state(path))
}

fn spoken(s: &mut Shown, tag: &str) -> String {
    let id = s.node(tag, 0);
    let pane = s.pane.clone();
    s.cx.update(|cx| pane.read(cx).shown(id).unwrap_or_default().to_string())
}

/// given a drawing with a filled rectangle, when it is drawn, then it paints ink; and given
/// the same drawing with a zero-size view box, then nothing is painted where it was and the
/// view box is reported.
fn a_drawing_paints_and_a_bad_view_box_is_reported() {
    let good = r#"<Drawing viewBox="0 0 10 10" label="Box"><Rect x={0} y={0} width={10} height={10} fill="accent" /></Drawing>"#;
    let mut s = Shown::new(good);
    assert!(s.pic().ink().is_some());
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let mut bad = Shown::new(&good.replace("0 0 10 10", "0 0 0 10"));
    assert!(
        bad.codes().contains(&"bad-value".to_string()),
        "{:?}",
        bad.codes()
    );
    assert_ne!(s.pic(), bad.pic());
}

/// given a shape with onClick, when its box is pressed, then its actions run.
fn pressing_a_shape_runs_its_actions() {
    let body = r#"<Drawing viewBox="0 0 100 50" label="Map"><Rect x={10} y={10} width={30} height={30} label="Room" onClick={set(local.n, 1)} /></Drawing>"#;
    let mut s = Shown::new(body);
    let id = part_id(&mut s, "Rect", "mk0-");
    assert!(s.found(id.clone()));
    s.cx.update_window(s.h, |_, window, cx| window.click(id, cx))
        .expect("click");
    s.frames();
    assert_eq!(local(&mut s, "local.n"), Value::Num(1.0));
}

/// given shapes in a For and in a Group, when drawn, then each is painted: the drawing with
/// three dots differs from the one with one.
fn shapes_in_loops_and_groups_are_drawn() {
    let dots = |n: usize| {
        let xs: Vec<String> = (0..n).map(|i| (i * 30 + 10).to_string()).collect();
        format!(
            r#"<Drawing viewBox="0 0 100 20" label="Dots"><Group y={{10}}><For each={{[{}]}} as="x"><Circle cx={{x}} cy={{0}} r={{8}} fill="chart-1" /></For></Group></Drawing>"#,
            xs.join(",")
        )
    };
    let one = Shown::new(&dots(1)).pic();
    let three = Shown::new(&dots(3)).pic();
    assert!(three.ink().is_some());
    assert_ne!(one, three);
}

/// given a flow of three nodes, when drawn, then the diagram is named with its counts and
/// a node with onClick runs its actions when pressed.
fn a_diagram_lays_out_and_its_nodes_take_a_press() {
    let body = r#"<Diagram label="Steps"><Node id="a" label="Start" onClick={set(local.n, 2)} /><Node id="b" label="Middle" /><Node id="c" label="End" /><Edge from="a" to="b" /><Edge from="b" to="c" /><Edge from="c" to="a" /></Diagram>"#;
    let mut s = Shown::sized(body, 400., 600., std::rc::Rc::new(views_runtime::DenyAll));
    assert_eq!(spoken(&mut s, "Diagram"), "Steps: 3 nodes, 3 edges");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let first = part_id(&mut s, "Diagram", "dn0-");
    s.cx.update_window(s.h, |_, window, cx| window.click(first, cx))
        .expect("click");
    s.frames();
    assert_eq!(local(&mut s, "local.n"), Value::Num(2.0));
}

/// given a tree whose node has two parents, when drawn, then it is drawn as a flow with a
/// warning; and a sequence with a message to an unknown node leaves it out with a warning.
fn diagrams_that_cannot_be_drawn_as_asked_say_so() {
    let mut s = Shown::new(
        r#"<Diagram kind="tree" label="T" nodes={[{id: "a"}, {id: "b"}, {id: "c"}]} edges={[{from: "a", to: "c"}, {from: "b", to: "c"}]} />"#,
    );
    assert!(
        s.codes().contains(&"bad-value".to_string()),
        "{:?}",
        s.codes()
    );
    let mut q = Shown::new(
        r#"<Diagram kind="sequence" label="S" nodes={[{id: "a"}, {id: "b"}]} edges={[{from: "a", to: "zz"}, {from: "a", to: "b"}]} />"#,
    );
    assert!(
        q.codes().contains(&"bad-value".to_string()),
        "{:?}",
        q.codes()
    );
    assert_eq!(spoken(&mut q, "Diagram"), "S: 2 nodes, 1 edges");
}

/// given formulas, when drawn, then each paints ink and is read out in words, and an
/// unsupported command is drawn as written with a warning.
fn a_formula_is_drawn_and_read_out() {
    let mut s = Shown::new(r#"<Math tex="a^2 + b^2 = c^2" />"#);
    assert!(s.pic().ink().is_some());
    assert_eq!(
        spoken(&mut s, "Math"),
        "a squared plus b squared equals c squared"
    );
    let mut d = Shown::new(r#"<Math display tex="\frac{1}{2} \foo" />"#);
    assert!(d.pic().ink().is_some());
    assert!(
        d.codes().contains(&"bad-value".to_string()),
        "{:?}",
        d.codes()
    );
    let mut named = Shown::new(r#"<Math tex="x" label="the unknown" />"#);
    assert_eq!(spoken(&mut named, "Math"), "the unknown");
}

/// given a view with a drawing, a diagram and a formula, when every prefix of it is set as
/// the source and drawn, then nothing panics.
fn every_prefix_draws() {
    let body = r#"<Drawing viewBox="0 0 50 20" label="D"><Path d="M 0 0 L 50 20 Q 25 0 0 20 Z" fill="chart-2" /><Caption x={25} y={10} anchor="middle">Hi</Caption><Line x1={0} y1={0} x2={50} y2={0} dashed /></Drawing><Diagram kind="sequence" label="S"><Node id="a" /><Node id="b" /><Edge from="a" to="b" label="ping" /><Edge from="b" to="b" /></Diagram><Math display tex="\sqrt[3]{\left( \sum_{i=1}^n x_i \right)}" />"#;
    let src = kbd_support::view(body);
    let mut s = Shown::new("");
    let pane = s.pane.clone();
    for end in (1..=src.len()).step_by(7) {
        if !src.is_char_boundary(end) {
            continue;
        }
        let part = &src[..end];
        s.cx.update(|cx| pane.update(cx, |p, cx| p.set_source(part, cx)));
        s.cx.update_window(s.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }
}

/// given a view with a button, when Escape is pressed in it, then the app hears that the
/// view let the key go.
fn escape_in_a_view_tells_the_app() {
    let mut s = Shown::new(r#"<Button label="Go" />"#);
    let pane = s.pane.clone();
    let heard = std::rc::Rc::new(std::cell::Cell::new(false));
    let h2 = heard.clone();
    let _sub = s.cx.update(|cx| {
        cx.subscribe(&pane, move |_, ev: &ViewEvent, _| {
            if *ev == ViewEvent::Escaped {
                h2.set(true);
            }
        })
    });
    let into =
        s.cx.update_window(s.h, |_, window, cx| {
            pane.update(cx, |p, cx| p.focus_into(false, window, cx))
        })
        .expect("focus");
    assert!(into, "the view has a control to focus");
    s.cx.update_window(s.h, |_, window, cx| window.press("escape", cx))
        .expect("key");
    s.frames();
    assert!(heard.get());
}

const TESTS: &[(&str, fn())] = &[
    (
        "a_drawing_paints_and_a_bad_view_box_is_reported",
        a_drawing_paints_and_a_bad_view_box_is_reported,
    ),
    (
        "pressing_a_shape_runs_its_actions",
        pressing_a_shape_runs_its_actions,
    ),
    (
        "shapes_in_loops_and_groups_are_drawn",
        shapes_in_loops_and_groups_are_drawn,
    ),
    (
        "a_diagram_lays_out_and_its_nodes_take_a_press",
        a_diagram_lays_out_and_its_nodes_take_a_press,
    ),
    (
        "diagrams_that_cannot_be_drawn_as_asked_say_so",
        diagrams_that_cannot_be_drawn_as_asked_say_so,
    ),
    (
        "a_formula_is_drawn_and_read_out",
        a_formula_is_drawn_and_read_out,
    ),
    ("every_prefix_draws", every_prefix_draws),
    (
        "escape_in_a_view_tells_the_app",
        escape_in_a_view_tells_the_app,
    ),
];

fn main() {
    run(TESTS);
}
