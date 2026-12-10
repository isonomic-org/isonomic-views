// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The edges of dialogs, popovers and the focus order, in a hidden window, both in a pane that
//! draws its popups inside itself and in one whose popups reach over the window: a dialog
//! open at load, removed by an edit, streamed into, or opened with another; a popover near
//! the edge, whose button goes out of sight, or disabled while its value is true; and Tab
//! order through the view, kept by node across streaming and edits.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod focus_support;
mod runner;

use field_support::*;
use focus_support::*;

fn dialogs(s: &mut Shown) -> usize {
    s.read(|p, _| p.open_dialogs())
}

fn edit(s: &mut Shown, find: &str, replace: &str) {
    let e = Edit::new(find, replace);
    s.update(|p, cx| p.apply_edits(&[e], cx).expect("edit"));
}

const AT_LOAD: &str = r#"<View version="0.1" local={{ d: true, name: "", closed: 0 }}>
  <Button>Behind</Button>
  <Dialog bind={local.d} title="Welcome" onClose={set(local.closed, local.closed + 1)}>
    <TextField bind={local.name} label="Name" />
  </Dialog>
</View>"#;

/// Given a dialog whose value is true when the view loads, then it is open after the first
/// frames, with the focus in its first field; Escape closes it and runs `onClose`.
fn a_dialog_true_at_load_opens_with_the_focus_inside() {
    for c in MODES {
        let mut s = shown(AT_LOAD, c);
        assert_eq!(dialogs(&mut s), 1, "{}", mode(c));
        assert!(has_focus(&mut s, "TextField", 0), "{}", mode(c));
        s.key("escape");
        assert_eq!(dialogs(&mut s), 0, "{}", mode(c));
        assert_eq!(s.local("d"), Value::Bool(false), "{}", mode(c));
        assert_eq!(s.local("closed"), Value::Num(1.0), "{}", mode(c));
    }
}

/// Given an open dialog, when an edit removes its node, then it closes without running
/// `onClose` and its value is left as it was; the view behind takes the keys again.
fn an_edit_that_removes_an_open_dialog_closes_it_quietly() {
    for c in MODES {
        let mut s = shown(AT_LOAD, c);
        assert_eq!(dialogs(&mut s), 1, "{}", mode(c));
        edit(
            &mut s,
            r#"  <Dialog bind={local.d} title="Welcome" onClose={set(local.closed, local.closed + 1)}>
    <TextField bind={local.name} label="Name" />
  </Dialog>
"#,
            "",
        );
        assert_eq!(dialogs(&mut s), 0, "{}", mode(c));
        assert_eq!(
            s.local("closed"),
            Value::Num(0.0),
            "{}: no onClose",
            mode(c)
        );
        assert_eq!(s.local("d"), Value::Bool(true), "{}: value kept", mode(c));
        s.tab();
        assert!(has_focus(&mut s, "Button", 0), "{}: the view's", mode(c));
    }
}

/// Given a dialog open while its content is still streaming in, when the rest arrives, then
/// it stays open, the field that has the focus keeps it and its text, and the new content
/// shows.
fn text_streams_into_an_open_dialog() {
    let head = r#"<View version="0.1" local={{ d: true, name: "" }}>
  <Dialog bind={local.d} title="Streaming">
    <TextField bind={local.name} label="Name" />
"#;
    let rest = r#"    <Text>Arrived later</Text>
    <Button>Save</Button>
  </Dialog>
</View>"#;
    for c in MODES {
        let mut s = shown(head, c);
        assert_eq!(dialogs(&mut s), 1, "{}", mode(c));
        assert!(has_focus(&mut s, "TextField", 0), "{}", mode(c));
        s.type_text("Ada");
        for piece in rest.split_inclusive('>') {
            s.update(|p, cx| p.append(piece, cx));
            assert_eq!(dialogs(&mut s), 1, "{}: after {piece:?}", mode(c));
        }
        assert!(has_focus(&mut s, "TextField", 0), "{}: kept", mode(c));
        assert_eq!(s.local("name"), Value::str("Ada"), "{}", mode(c));
        assert_eq!(s.shown("Text", 0), "Arrived later", "{}", mode(c));
        s.key("tab");
        assert!(
            has_focus(&mut s, "Button", 0),
            "{}: the new button",
            mode(c)
        );
    }
}

const TWO: &str = r#"<View version="0.1" local={{ a: false, b: false, x: "", y: "" }}>
  <Button onClick={set(local.a, true); set(local.b, true)}>Both</Button>
  <Dialog bind={local.a} title="First"><TextField bind={local.x} label="X" /></Dialog>
  <Dialog bind={local.b} title="Second"><TextField bind={local.y} label="Y" /></Dialog>
</View>"#;

/// Given one action that opens two dialogs, then both are open, the later one on top with
/// the focus in its field; Escape closes only it and the focus goes to the first; Escape
/// again closes that one and the focus goes back to the button.
fn two_dialogs_open_at_once_stack() {
    for c in MODES {
        let mut s = shown(TWO, c);
        s.tab();
        s.key("enter");
        s.frames();
        assert_eq!(dialogs(&mut s), 2, "{}", mode(c));
        assert!(
            has_focus(&mut s, "TextField", 1),
            "{}: the top one",
            mode(c)
        );
        s.key("escape");
        wait(&mut s);
        assert_eq!(dialogs(&mut s), 1, "{}", mode(c));
        assert_eq!(s.local("b"), Value::Bool(false), "{}", mode(c));
        assert_eq!(s.local("a"), Value::Bool(true), "{}", mode(c));
        s.key("escape");
        wait(&mut s);
        assert_eq!(dialogs(&mut s), 0, "{}: the first had the focus", mode(c));
        assert!(has_focus(&mut s, "Button", 0), "{}: back", mode(c));
    }
}

/// The bounds of what the `nth` popover shows open, if it shows.
fn popup(s: &mut Shown, nth: usize) -> Option<ui::Bounds<ui::Pixels>> {
    let id = s.node("Popover", nth);
    let eid = s.read(|p, _| p.popup_id(id, &Frame::root()));
    s.window(move |w, _| w.try_find(eid))
        .filter(|e| e.visible())
        .map(|e| e.bounds())
}

/// Given popovers whose buttons are at the right and bottom edges of the pane, when they
/// open, then each lies wholly inside the pane (here the window).
fn a_popover_near_the_edge_stays_inside() {
    let src = r#"<View version="0.1" local={{ p: true, q: true }}>
  <Row justify="end"><Popover label="Right" bind={local.p} width="lg"><Text>On the right edge, a wide popover.</Text></Popover></Row>
  <Text>a</Text><Text>b</Text><Text>c</Text>
  <Popover label="Low" bind={local.q}><Text>Near the bottom.</Text><Text>Two lines.</Text></Popover>
</View>"#;
    for c in MODES {
        let host = if c {
            FixtureHost::default().contained()
        } else {
            FixtureHost::default()
        };
        let height = 260.;
        let mut s = Shown::open(src, std::rc::Rc::new(host), Limits::default(), height);
        for n in 0..2 {
            let b = popup(&mut s, n).unwrap_or_else(|| panic!("{}: {n} open", mode(c)));
            let inside = b.left() >= ui::px(0.)
                && b.right() <= ui::px(WIDTH)
                && b.top() >= ui::px(0.)
                && b.bottom() <= ui::px(height);
            assert!(inside, "{}: popover {n} at {b:?}", mode(c));
        }
    }
}

/// Given an open popover, when rows come in above it and push its button out of sight, then
/// it closes and its value turns false.
fn a_popover_whose_button_goes_out_of_sight_closes() {
    let src = r#"<View version="0.1" local={{ p: true, rows: [] }}>
  <For each={local.rows} as="r"><Text>{r}</Text></For>
  <Popover label="More" bind={local.p}><Text>Inside</Text></Popover>
</View>"#;
    for c in MODES {
        let mut s = shown(src, c);
        assert!(popup(&mut s, 0).is_some(), "{}: open", mode(c));
        let rows: Vec<String> = (0..80).map(|n| format!("row {n}")).collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        s.set("local.rows", list(&rows));
        s.frames();
        assert_eq!(s.local("p"), Value::Bool(false), "{}", mode(c));
        assert!(popup(&mut s, 0).is_none(), "{}: closed", mode(c));
    }
}

/// Given a disabled popover whose value is true, then it stays closed and its value is left
/// true; when it is enabled again, it opens.
fn a_disabled_popover_stays_closed_while_its_value_is_true() {
    let src = r#"<View version="0.1" local={{ p: true, off: true }}>
  <Popover label="More" bind={local.p} disabled={local.off}><Text>Inside</Text></Popover>
</View>"#;
    for c in MODES {
        let mut s = shown(src, c);
        assert!(popup(&mut s, 0).is_none(), "{}: closed", mode(c));
        assert_eq!(s.snap("Popover", 0).disabled(), Some(true), "{}", mode(c));
        assert_eq!(s.local("p"), Value::Bool(true), "{}", mode(c));
        s.set("local.off", Value::Bool(false));
        assert!(popup(&mut s, 0).is_some(), "{}: open once enabled", mode(c));
    }
}

const ORDER: &str = r#"<View version="0.1" local={{ a: "", b: "" }}>
  <TextField bind={local.a} label="First" />
  <Button>Second</Button>
  <Row><TextField bind={local.b} label="Third" /><Button>Fourth</Button></Row>
</View>"#;

/// Which of the four stops has the focus.
fn stop(s: &mut Shown) -> Option<usize> {
    let stops = [
        ("TextField", 0),
        ("Button", 0),
        ("TextField", 1),
        ("Button", 1),
    ];
    stops.iter().position(|(t, n)| has_focus(s, t, *n))
}

/// Given a view of fields and buttons, when Tab is pressed, then the focus goes through them
/// in document order and round; Shift+Tab goes back the same way.
fn tab_follows_the_document() {
    for c in MODES {
        let mut s = shown(ORDER, c);
        s.tab();
        let mut seen = vec![stop(&mut s)];
        for _ in 0..4 {
            s.key("tab");
            seen.push(stop(&mut s));
        }
        assert_eq!(seen, [0, 1, 2, 3, 0].map(Some), "{}: Tab", mode(c));
        let mut back = vec![];
        for _ in 0..4 {
            s.key("shift-tab");
            back.push(stop(&mut s));
        }
        assert_eq!(back, [3, 2, 1, 0].map(Some), "{}: Shift+Tab", mode(c));
    }
}

/// Given a field with the focus and some text, when more of the view streams in and then an
/// edit puts a button before it, then the field keeps the focus and its text, and Tab and
/// Shift+Tab see the new controls in document order.
fn the_focus_is_kept_by_node_across_streaming_and_edits() {
    let head = r#"<View version="0.1" local={{ a: "" }}>
  <TextField bind={local.a} label="First" />
"#;
    for c in MODES {
        let mut s = shown(head, c);
        s.tab();
        s.type_text("kept");
        s.update(|p, cx| p.append("  <Button>Later</Button>\n</View>", cx));
        assert!(has_focus(&mut s, "TextField", 0), "{}: streamed", mode(c));
        edit(
            &mut s,
            "  <TextField",
            "  <Button>Earlier</Button>\n  <TextField",
        );
        assert!(has_focus(&mut s, "TextField", 0), "{}: edited", mode(c));
        assert_eq!(s.local("a"), Value::str("kept"), "{}", mode(c));
        s.key("tab");
        assert!(has_focus(&mut s, "Button", 1), "{}: Later", mode(c));
        s.key("shift-tab");
        s.key("shift-tab");
        assert!(has_focus(&mut s, "Button", 0), "{}: Earlier", mode(c));
    }
}

/// Given two dialogs open at once, when the top one closes because its value turns false,
/// then the other stays open and keeps the focus: it does not go to the button behind, and
/// Escape closes the one left.
fn the_top_dialog_closed_by_its_value_leaves_the_focus_in_the_other() {
    for c in MODES {
        let mut s = shown(TWO, c);
        s.tab();
        s.key("enter");
        s.frames();
        assert_eq!(dialogs(&mut s), 2, "{}", mode(c));
        s.set("local.b", Value::Bool(false));
        wait(&mut s);
        assert_eq!(dialogs(&mut s), 1, "{}", mode(c));
        assert!(!has_focus(&mut s, "Button", 0), "{}: not behind", mode(c));
        s.key("escape");
        wait(&mut s);
        assert_eq!(dialogs(&mut s), 0, "{}: the first had the focus", mode(c));
        assert_eq!(s.local("a"), Value::Bool(false), "{}", mode(c));
    }
}

/// Given a popover closed because its button went out of sight, when it is opened again while
/// the button is still out of sight, then it closes again; once the button is back in sight,
/// it opens and stays open.
fn a_popover_out_of_sight_is_told_again_only_after_it_closed_or_was_seen() {
    let src = r#"<View version="0.1" local={{ p: true, rows: [] }}>
  <For each={local.rows} as="r"><Text>{r}</Text></For>
  <Popover label="More" bind={local.p}><Text>Inside</Text></Popover>
</View>"#;
    for c in MODES {
        let mut s = shown(src, c);
        let rows: Vec<String> = (0..80).map(|n| format!("row {n}")).collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        s.set("local.rows", list(&rows));
        assert_eq!(s.local("p"), Value::Bool(false), "{}: closed", mode(c));
        s.set("local.p", Value::Bool(true));
        s.frames();
        assert_eq!(
            s.local("p"),
            Value::Bool(false),
            "{}: closed again",
            mode(c)
        );
        s.set("local.rows", list(&[]));
        s.set("local.p", Value::Bool(true));
        s.frames();
        assert_eq!(s.local("p"), Value::Bool(true), "{}: in sight", mode(c));
        assert!(popup(&mut s, 0).is_some(), "{}: open", mode(c));
    }
}

fn main() {
    runner::run(
        "overlay_edges",
        &[
            (
                "a_dialog_true_at_load_opens_with_the_focus_inside",
                a_dialog_true_at_load_opens_with_the_focus_inside,
            ),
            (
                "an_edit_that_removes_an_open_dialog_closes_it_quietly",
                an_edit_that_removes_an_open_dialog_closes_it_quietly,
            ),
            (
                "text_streams_into_an_open_dialog",
                text_streams_into_an_open_dialog,
            ),
            (
                "two_dialogs_open_at_once_stack",
                two_dialogs_open_at_once_stack,
            ),
            (
                "a_popover_near_the_edge_stays_inside",
                a_popover_near_the_edge_stays_inside,
            ),
            (
                "a_popover_whose_button_goes_out_of_sight_closes",
                a_popover_whose_button_goes_out_of_sight_closes,
            ),
            (
                "a_disabled_popover_stays_closed_while_its_value_is_true",
                a_disabled_popover_stays_closed_while_its_value_is_true,
            ),
            ("tab_follows_the_document", tab_follows_the_document),
            (
                "the_focus_is_kept_by_node_across_streaming_and_edits",
                the_focus_is_kept_by_node_across_streaming_and_edits,
            ),
            (
                "the_top_dialog_closed_by_its_value_leaves_the_focus_in_the_other",
                the_top_dialog_closed_by_its_value_leaves_the_focus_in_the_other,
            ),
            (
                "a_popover_out_of_sight_is_told_again_only_after_it_closed_or_was_seen",
                a_popover_out_of_sight_is_told_again_only_after_it_closed_or_was_seen,
            ),
        ],
    );
}
