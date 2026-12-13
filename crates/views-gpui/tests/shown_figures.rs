// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Figures and layout pieces a reader changes by using the view, in a hidden window: a
//! `Progress`, a `ProgressRing` and a `Stat` stepped by presses and by the keyboard and put
//! back by `reset`; a `Chart` that gains rows and a second series; a `Skeleton` and a
//! `Spinner` that give way to the content; a `Spacer` that pushes a button to the row's end;
//! a `Grid` that wraps the items a press adds; a `Stat` `Label` and a `Divider`. Each case
//! acts as a reader does, then checks what the frame drew (notes, bounds, pixels) and the
//! state it left.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>\n{body}\n</View>")
}

const FIGURES: &str = r#"<Button onClick={set(local.p, local.p + 25)}>Step</Button>
<Button onClick={reset(local.p)}>Again</Button>
<Progress value={local.p} label="Upload" />
<ProgressRing value={local.p} />
<Stat label="Done" value={local.p} />"#;

/// Given a `Progress`, a `ProgressRing` and a `Stat` of one number, when the reader presses
/// Step (with the pointer, then with Enter after Tab), then all three show the new value in
/// the same frame; the bar and ring stop at 100 while the stat shows the whole number; a
/// press on Again puts the starting value back.
fn figures_follow_presses() {
    let mut s = Shown::of(view("p: 10", FIGURES));
    let shown = |s: &mut Shown| {
        [
            s.shown("Progress", 0),
            s.shown("ProgressRing", 0),
            s.shown("Stat", 0),
        ]
    };
    assert_eq!(shown(&mut s), ["10", "10", "10"]);
    s.press("Button", 0);
    assert_eq!(shown(&mut s), ["35", "35", "35"]);
    s.tab();
    s.key("enter");
    assert_eq!(
        s.local("p"),
        Value::Num(60.0),
        "Enter presses the focused button"
    );
    s.key("enter");
    s.key("enter");
    assert_eq!(s.local("p"), Value::Num(110.0));
    assert_eq!(shown(&mut s), ["100", "100", "110"]);
    s.press("Button", 1);
    assert_eq!(
        s.local("p"),
        Value::Num(10.0),
        "reset to the starting value"
    );
    assert_eq!(shown(&mut s), ["10", "10", "10"]);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given a progress bar of an unknown value, when the reader presses Step, then the bar
/// leaves its moving look and shows a number; the window draws as one that started there.
fn an_unknown_progress_becomes_known() {
    let bar = |p: &str| {
        view(
            &format!("p: {p}"),
            r#"<Button onClick={set(local.p, 40)}>Know</Button>
<Progress value={local.p} />"#,
        )
    };
    let mut s = Shown::of(bar("null"));
    assert_eq!(
        s.shown("Progress", 0),
        "",
        "an unknown value notes no number"
    );
    s.press("Button", 0);
    assert_eq!(s.shown("Progress", 0), "40");
    let mut known = Shown::of(bar("40"));
    known.press("Button", 0);
    assert_eq!(s.picture(), known.picture());
}

const SALES: &str = r#"<Button onClick={append(local.rows, {m: "Apr", web: 5, shop: 2})}>Add</Button>
<Button onClick={toggle(local.both)}>Both</Button>
<Chart type="bar" data={local.rows} x="m" y={local.both ? ["web", "shop"] : "web"} legend />"#;

const ROWS: &str = r#"rows: [{m: "Jan", web: 1, shop: 4}, {m: "Feb", web: 3, shop: 1}, {m: "Mar", web: 2, shop: 2}], both: false"#;

/// Given a chart of a local list, when the reader presses Add, then it has one more point;
/// when they press Both, it has two series and names them in its legend; pressing Both
/// again goes back to one series.
fn a_chart_follows_presses() {
    let mut s = Shown::of(view(ROWS, SALES));
    assert_eq!(s.shown("Chart", 0), "3 points: web");
    let three = s.picture();
    s.press("Button", 0);
    assert_eq!(s.shown("Chart", 0), "4 points: web");
    assert_ne!(s.picture(), three, "the new bar is drawn");
    s.press("Button", 1);
    assert_eq!(s.shown("Chart", 0), "4 points, 2 series: web, shop");
    s.press("Button", 1);
    assert_eq!(s.shown("Chart", 0), "4 points: web");
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

const LOADING: &str = r#"<Button onClick={toggle(local.loading)}>Load</Button>
<If when={local.loading}>
  <Skeleton height="lg" />
  <Spinner label="Loading" />
</If>
<Else><Text>Loaded</Text></Else>
<Button>Below</Button>"#;

/// Given a `Skeleton` and a `Spinner` shown while loading, when the reader presses Load,
/// then they go, the content shows, the button below moves up by the room they took, and
/// the window draws as one that started loaded; a second press brings them back.
fn placeholders_give_way_to_content() {
    let mut s = Shown::of(view("loading: true", LOADING));
    assert!(!s.is_drawn("Text", 0));
    let waiting = s.bounds("Button", 1);
    s.press("Button", 0);
    assert_eq!(s.local("loading"), Value::Bool(false));
    assert_eq!(s.shown("Text", 0), "Loaded");
    let loaded = s.bounds("Button", 1);
    assert!(
        loaded.origin.y < waiting.origin.y,
        "the button below moved up: {loaded:?} from {waiting:?}"
    );
    let mut fresh = Shown::of(view("loading: false", LOADING));
    fresh.press("Button", 0);
    fresh.press("Button", 0);
    assert_eq!(s.picture(), fresh.picture());
    s.press("Button", 0);
    assert_eq!(s.bounds("Button", 1), waiting, "back where it was");
    let mut again = Shown::of(view("loading: true", LOADING));
    again.hover("Button", 0);
    assert_eq!(
        s.picture(),
        again.picture(),
        "drawn as at the start, under the pointer"
    );
}

/// Given a row whose `Spacer` a press shows, when the reader presses, then the last button
/// moves to the row's right end; a second press brings it back next to the first.
fn a_spacer_pushes_to_the_end() {
    let mut s = Shown::of(view(
        "gap: false",
        r#"<Row>
  <Button onClick={toggle(local.gap)}>Push</Button>
  <If when={local.gap}><Spacer /></If>
  <Button>End</Button>
</Row>"#,
    ));
    let (first, near) = (s.bounds("Button", 0), s.bounds("Button", 1));
    assert!(near.origin.x - (first.origin.x + first.size.width) < ui::px(40.));
    s.press("Button", 0);
    let far = s.bounds("Button", 1);
    let right = far.origin.x + far.size.width;
    assert!(
        right > ui::px(WIDTH - 60.),
        "at the right end: {far:?} in a window {WIDTH} wide"
    );
    s.press("Button", 0);
    assert_eq!(s.bounds("Button", 1), near);
}

/// Given a three-column `Grid` of buttons from a list, when the reader adds items by
/// pressing Add, then the fourth starts a second row under the first, in the first
/// column, and every item of a row shares its top.
fn a_grid_wraps_added_items() {
    let mut s = Shown::of(view(
        "items: [\"a\", \"b\", \"c\"]",
        r#"<Button onClick={append(local.items, "n" + count(local.items))}>Add</Button>
<Grid cols={3}><For each={local.items} as="i"><Button>{i}</Button></For></Grid>"#,
    ));
    assert_eq!(s.nodes("Button").len(), 2, "one button node in the loop");
    s.press("Button", 0);
    assert_eq!(s.local("items"), list(&["a", "b", "c", "n3"]));
    let (button, each) = (s.node("Button", 1), s.node("For", 0));
    let cells = s.read(|p, _| {
        let frames = p.runtime().for_frames(each, &Frame::root());
        frames
            .iter()
            .map(|f| p.opener_id(button, f))
            .collect::<Vec<_>>()
    });
    assert_eq!(cells.len(), 4);
    let b: Vec<_> = cells
        .into_iter()
        .map(|eid| s.window(move |w, _| w.find(eid)).bounds())
        .collect();
    assert_eq!(b[0].origin.y, b[1].origin.y);
    assert_eq!(b[1].origin.y, b[2].origin.y);
    assert!(b[0].origin.x < b[1].origin.x && b[1].origin.x < b[2].origin.x);
    assert!(b[3].origin.y > b[0].origin.y, "the fourth starts a new row");
    assert_eq!(b[3].origin.x, b[0].origin.x, "in the first column");
}

/// Given a `Stat` whose `Label` reads a field and a `Divider` a press shows, when the
/// reader types and presses, then the label follows the text and the divider takes room:
/// the button under it moves down, and back up when it goes.
fn a_stat_label_and_a_divider_follow_the_reader() {
    let mut s = Shown::of(view(
        "what: \"Seats\", rule: false",
        r#"<TextField label="What" bind={local.what} />
<Stat value={12}><Label>{local.what} left</Label></Stat>
<Button onClick={toggle(local.rule)}>Rule</Button>
<If when={local.rule}><Divider /></If>
<Button>Under</Button>"#,
    ));
    assert_eq!(s.shown("Label", 0), "Seats left");
    s.write("TextField", 0, "Rooms");
    assert_eq!(s.shown("Label", 0), "Rooms left");
    assert_eq!(s.shown("Stat", 0), "12");
    let before = s.bounds("Button", 1);
    s.press("Button", 0);
    let after = s.bounds("Button", 1);
    assert!(
        after.origin.y > before.origin.y,
        "{after:?} under {before:?}"
    );
    s.press("Button", 0);
    assert_eq!(s.bounds("Button", 1), before);
}

fn main() {
    runner::run(
        "shown_figures",
        &[
            ("figures_follow_presses", figures_follow_presses),
            (
                "an_unknown_progress_becomes_known",
                an_unknown_progress_becomes_known,
            ),
            ("a_chart_follows_presses", a_chart_follows_presses),
            (
                "placeholders_give_way_to_content",
                placeholders_give_way_to_content,
            ),
            ("a_spacer_pushes_to_the_end", a_spacer_pushes_to_the_end),
            ("a_grid_wraps_added_items", a_grid_wraps_added_items),
            (
                "a_stat_label_and_a_divider_follow_the_reader",
                a_stat_label_and_a_divider_follow_the_reader,
            ),
        ],
    );
}
