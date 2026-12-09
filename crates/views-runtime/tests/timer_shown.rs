// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `Timer` hidden between two frames does not run in the next one, and timers due in the
//! same frame run in document order. Frames are made as the renderer makes them: tick, then
//! walk the tree (`If`, `Else` and `For` expand in place) and name every `Timer` met. The
//! fixture host's clock is moved by hand.

use std::rc::Rc;

use views_ir::{Doc, Kind, Limits, NodeId};
use views_runtime::{Chain, FixtureHost, Frame, MemoryStore, Runtime, Value};

/// 2026-11-14 23:30:00 UTC.
const T0: f64 = 1_794_699_000.0;

fn start(src: &str) -> (Rc<FixtureHost>, Runtime) {
    let host = Rc::new(FixtureHost::default().with_time(T0, 0));
    let rt = Runtime::new(
        Doc::parse(src, &Limits::default()),
        host.clone(),
        MemoryStore::handle(),
        Limits::default(),
    );
    (host, rt)
}

fn walk(rt: &Runtime, ids: &[NodeId], frame: &Frame) {
    let mut chain = Chain::default();
    for &id in ids {
        let Some(n) = rt.doc().node(id) else {
            continue;
        };
        let kids = n.children.clone();
        if let Some(shown) = rt.branch(id, frame, &mut chain) {
            if shown {
                walk(rt, &kids, frame);
            }
            continue;
        }
        match (n.kind, n.tag.as_str()) {
            (Kind::Element, "For") => {
                for f in rt.for_frames(id, frame) {
                    walk(rt, &kids, &f);
                }
            }
            // Each cell of a `Column` draws its children with the row in scope.
            (Kind::Element, "Table") => {
                for f in rt.row_frames(id, frame) {
                    for &col in &kids {
                        let cells = rt.doc().node(col).map(|c| c.children.clone());
                        walk(rt, &cells.unwrap_or_default(), &f);
                    }
                }
            }
            (Kind::Element, "Timer") => rt.timer(id, frame),
            _ => walk(rt, &kids, frame),
        }
    }
}

fn frame(rt: &Runtime) {
    rt.tick();
    if let Some(root) = rt.doc().root {
        walk(rt, &[root], &Frame::root());
    }
}

fn put(rt: &Runtime, field: &str, v: Value) {
    rt.set(&["local".into(), field.into()], v).expect("set");
}

fn log(rt: &Runtime) -> Vec<String> {
    rt.get(&["local".into(), "log".into()])
        .as_list()
        .unwrap_or_default()
        .iter()
        .map(Value::to_text)
        .collect()
}

fn texts(items: &[&str]) -> Value {
    Value::list(items.iter().map(|s| Value::str(*s)).collect())
}

const SHOWN: &str = r#"<View local={{ show: true, log: [] }}>
  <If when={local.show}><Timer every={2} onTick={append(local.log, event)} /></If>
</View>"#;

#[test]
fn a_timer_hidden_between_frames_does_not_run_in_the_next_one() {
    let (host, rt) = start(SHOWN);
    frame(&rt);
    host.advance(1.0);
    frame(&rt);
    put(&rt, "show", Value::Bool(false));
    host.advance(1.5);
    frame(&rt);
    assert!(log(&rt).is_empty());
    assert_eq!(rt.timers(), 0);
    // Shown again, it starts afresh: a whole period later, counting from 1.
    put(&rt, "show", Value::Bool(true));
    frame(&rt);
    host.advance(2.0);
    frame(&rt);
    assert_eq!(log(&rt), ["1"]);
}

#[test]
fn an_else_hidden_between_frames_does_not_run_in_the_next_one() {
    let (host, rt) = start(
        r#"<View local={{ a: false, log: [] }}>
  <If when={local.a}><Timer every={1} onTick={append(local.log, "if")} /></If>
  <Else><Timer every={1} onTick={append(local.log, "else")} /></Else>
</View>"#,
    );
    frame(&rt);
    put(&rt, "a", Value::Bool(true));
    host.advance(1.0);
    frame(&rt);
    assert!(log(&rt).is_empty());
    host.advance(1.0);
    frame(&rt);
    assert_eq!(log(&rt), ["if"]);
}

#[test]
fn a_row_taken_out_between_frames_does_not_run_and_the_others_keep_their_phase() {
    let (host, rt) = start(
        r#"<View local={{ rows: ["a", "b", "c"], log: [] }}>
  <For each={local.rows} as="r" key={r}><Timer every={2} onTick={append(local.log, r)} /></For>
</View>"#,
    );
    frame(&rt);
    host.advance(1.0);
    frame(&rt);
    put(&rt, "rows", texts(&["a", "c"]));
    host.advance(1.0);
    frame(&rt);
    assert_eq!(log(&rt), ["a", "c"]);
    assert_eq!(rt.timers(), 2);
}

#[test]
fn a_row_that_changed_runs_with_its_item_as_it_is_now() {
    let (host, rt) = start(
        r#"<View local={{ rows: [{ id: 1, name: "old" }], log: [] }}>
  <For each={local.rows} as="r" key={r.id}><Timer every={1} onTick={append(local.log, r.name)} /></For>
</View>"#,
    );
    frame(&rt);
    let row = Value::map(
        [("id", Value::Num(1.0)), ("name", Value::str("new"))]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    );
    put(&rt, "rows", Value::list(vec![row]));
    host.advance(1.0);
    frame(&rt);
    assert_eq!(log(&rt), ["new"]);
}

#[test]
fn timers_due_in_one_frame_run_in_document_order() {
    let (host, rt) = start(
        r#"<View local={{ log: [] }}><For each={range(0, 5)} as="i"><Timer every={1} repeat={false} onTick={append(local.log, i)} /></For></View>"#,
    );
    frame(&rt);
    host.advance(1.0);
    frame(&rt);
    assert_eq!(log(&rt), ["0", "1", "2", "3", "4"]);
}

#[test]
fn keyed_rows_run_in_the_order_of_the_list_as_it_is_now() {
    let src = r#"<View local={{ rows: ["e", "b", "d", "a", "c"], log: [] }}>
  <For each={local.rows} as="r" key={r}>
    <Timer every={1} onTick={append(local.log, r + "1")} />
    <Timer every={1} onTick={append(local.log, r + "2")} />
  </For>
  <Timer every={1} onTick={append(local.log, "end")} />
</View>"#;
    let (host, rt) = start(src);
    frame(&rt);
    host.advance(1.0);
    frame(&rt);
    let first = [
        "e1", "e2", "b1", "b2", "d1", "d2", "a1", "a2", "c1", "c2", "end",
    ];
    assert_eq!(log(&rt), first);
    put(&rt, "rows", texts(&["c", "a", "e"]));
    put(&rt, "log", Value::list(vec![]));
    host.advance(1.0);
    frame(&rt);
    assert_eq!(log(&rt), ["c1", "c2", "a1", "a2", "e1", "e2", "end"]);
}

#[test]
fn a_timer_hidden_by_one_that_ran_before_it_in_the_frame_does_not_run() {
    let (host, rt) = start(
        r#"<View local={{ show: true, log: [] }}>
  <Timer every={1} onTick={append(local.log, "first"); set(local.show, false)} />
  <If when={local.show}><Timer every={1} onTick={append(local.log, "second")} /></If>
</View>"#,
    );
    frame(&rt);
    host.advance(1.0);
    frame(&rt);
    assert_eq!(log(&rt), ["first"]);
    assert_eq!(rt.timers(), 1);
}

#[test]
fn timers_in_table_cells_run_in_row_order_and_stop_with_their_row() {
    let (host, rt) = start(
        r#"<View local={{ rows: [{ id: "x" }, { id: "y" }, { id: "z" }], log: [] }}>
  <Table rows={local.rows} key={row.id}>
    <Column key="id" label="Id"><Timer every={1} onTick={append(local.log, row.id)} /></Column>
  </Table>
</View>"#,
    );
    frame(&rt);
    assert_eq!(rt.timers(), 3);
    host.advance(1.0);
    frame(&rt);
    assert_eq!(log(&rt), ["x", "y", "z"]);
    let row = |id: &str| Value::map([("id".to_string(), Value::str(id))].into_iter().collect());
    put(&rt, "rows", Value::list(vec![row("z"), row("x")]));
    put(&rt, "log", Value::list(vec![]));
    host.advance(1.0);
    frame(&rt);
    assert_eq!(log(&rt), ["z", "x"]);
    assert_eq!(rt.timers(), 2);
}

/// A small generator, so the run is the same every time.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
}

#[test]
fn shown_and_hidden_at_random_the_timer_runs_as_a_model_says() {
    let (host, rt) = start(
        r#"<View local={{ show: true, log: [] }}><If when={local.show}><Timer every={1} onTick={append(local.log, event)} /></If></View>"#,
    );
    let mut g = Lcg(9);
    let (mut now, mut due, mut count) = (T0, None::<f64>, 0u32);
    let mut want = Vec::new();
    for _ in 0..300 {
        let show = !g.next().is_multiple_of(5);
        put(&rt, "show", Value::Bool(show));
        frame(&rt);
        match due {
            _ if !show => due = None,
            Some(d) if d <= now => {
                count += 1;
                want.push(count.to_string());
                due = Some(now + 1.0);
            }
            Some(_) => {}
            None => {
                count = 0;
                due = Some(now + 1.0);
            }
        }
        host.advance(0.25);
        now += 0.25;
    }
    assert_eq!(log(&rt), want);
}
