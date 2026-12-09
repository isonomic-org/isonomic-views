// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Inside `For`, a control bound to the item writes the stored row it shows: through nested
//! loops, after a reorder, and in a keyed list after rows above it were added, removed or
//! moved since the frame was taken.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime, SharedHandle, Value};

fn rt_on(src: &str, store: SharedHandle) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        store,
        Limits::default(),
    )
}

fn rt(src: &str) -> Runtime {
    rt_on(src, MemoryStore::handle())
}

fn find(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(nth)
        .unwrap()
}

fn p(s: &str) -> Vec<String> {
    s.split('.').map(String::from).collect()
}

fn row(id: &str, done: bool) -> Value {
    Value::empty_map()
        .with_path(&["id"], Value::str(id))
        .with_path(&["done"], Value::Bool(done))
}

fn rows(of: &[(&str, bool)]) -> Value {
    Value::list(of.iter().map(|(i, d)| row(i, *d)).collect())
}

const NESTED: &str = r#"<View local={{ groups: [{rows: [{done: false}, {done: false}]}, {rows: [{done: false}, {done: false}]}] }}>
  <For each={local.groups} as="g">
    <For each={g.rows} as="r">
      <Checkbox bind={r.done} />
    </For>
  </For>
</View>"#;

#[test]
fn a_bind_in_a_nested_loop_writes_the_row_of_both_indices() {
    let rt = rt(NESTED);
    let outer = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    let inner = rt.for_frames(find(&rt, "For", 1), &outer[1]);
    let cb = find(&rt, "Checkbox", 0);
    rt.write_bind(cb, &inner[0], Value::Bool(true)).unwrap();
    for (g, r, want) in [(0, 0, false), (0, 1, false), (1, 0, true), (1, 1, false)] {
        let path = format!("local.groups.{g}.rows.{r}.done");
        assert_eq!(rt.get(&p(&path)), Value::Bool(want), "{path}");
    }
    let outer = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    let inner = rt.for_frames(find(&rt, "For", 1), &outer[1]);
    assert_eq!(rt.eval(cb, "bind", &inner[0]), Value::Bool(true));
}

const KEYED: &str = r#"<View shared={{ rows: [{id: "a", done: false}, {id: "b", done: false}, {id: "c", done: false}] }}>
  <For each={shared.rows} as="row" key={row.id}>
    <Checkbox bind={row.done} label={row.id} />
  </For>
</View>"#;

#[test]
fn after_a_reorder_fresh_frames_write_the_row_now_shown() {
    let rt = rt(KEYED);
    let cb = find(&rt, "Checkbox", 0);
    rt.set(
        &p("shared.rows"),
        rows(&[("c", false), ("b", false), ("a", false)]),
    )
    .unwrap();
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    assert_eq!(rt.eval(cb, "label", &frames[0]), Value::str("c"));
    rt.write_bind(cb, &frames[0], Value::Bool(true)).unwrap();
    assert_eq!(
        rt.get(&p("shared.rows")),
        rows(&[("c", true), ("b", false), ("a", false)])
    );
}

#[test]
fn a_tick_lands_on_its_row_after_another_viewer_removes_one_above() {
    let store = MemoryStore::handle();
    let reader = rt_on(KEYED, store.clone());
    let other = rt_on(KEYED, store);
    let cb = find(&reader, "Checkbox", 0);
    let shown = reader.for_frames(find(&reader, "For", 0), &Frame::root());
    assert_eq!(reader.eval(cb, "label", &shown[1]), Value::str("b"));
    other
        .set(&p("shared.rows"), rows(&[("b", false), ("c", false)]))
        .unwrap();
    reader.sync();
    reader.write_bind(cb, &shown[1], Value::Bool(true)).unwrap();
    assert_eq!(
        reader.get(&p("shared.rows")),
        rows(&[("b", true), ("c", false)])
    );
}

#[test]
fn typing_in_a_row_follows_it_while_the_list_is_sorted_under_it() {
    let src = r#"<View local={{ rows: [{id: 1, name: "a"}, {id: 2, name: "b"}, {id: 3, name: "c"}] }}>
  <For each={local.rows} as="row" key={row.id}><TextField bind={row.name} /></For>
</View>"#;
    let rt = rt(src);
    let field = find(&rt, "TextField", 0);
    let shown = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    rt.write_bind(field, &shown[2], Value::str("c1")).unwrap();
    // Another part of the view moves the row being edited to the top.
    let moved = Value::list(vec![
        rt.get(&p("local.rows.2")),
        rt.get(&p("local.rows.0")),
        rt.get(&p("local.rows.1")),
    ]);
    rt.set(&p("local.rows"), moved).unwrap();
    rt.write_bind(field, &shown[2], Value::str("c12")).unwrap();
    assert_eq!(rt.get(&p("local.rows.0.name")), Value::str("c12"));
    assert_eq!(rt.get(&p("local.rows.1.name")), Value::str("a"));
    assert_eq!(rt.get(&p("local.rows.2.name")), Value::str("b"));
}

#[test]
fn a_write_to_a_row_that_is_gone_is_refused_and_changes_nothing() {
    let rt = rt(KEYED);
    let cb = find(&rt, "Checkbox", 0);
    let shown = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    rt.set(&p("shared.rows"), rows(&[("a", false), ("c", false)]))
        .unwrap();
    let before = rt.shared();
    let err = rt.write_bind(cb, &shown[1], Value::Bool(true)).unwrap_err();
    assert!(err.contains("no longer in the list"), "{err}");
    assert_eq!(rt.shared(), before);
}

#[test]
fn a_key_given_twice_finds_the_same_one_of_the_rows_again() {
    let rt = rt(KEYED);
    let cb = find(&rt, "Checkbox", 0);
    rt.set(
        &p("shared.rows"),
        rows(&[("x", false), ("a", false), ("a", false)]),
    )
    .unwrap();
    let shown = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    rt.set(&p("shared.rows"), rows(&[("a", false), ("a", false)]))
        .unwrap();
    rt.write_bind(cb, &shown[2], Value::Bool(true)).unwrap();
    assert_eq!(
        rt.get(&p("shared.rows")),
        rows(&[("a", false), ("a", true)])
    );
}

#[test]
fn an_action_on_a_row_follows_its_key_too() {
    let src = r#"<View local={{ rows: [{id: "a", n: 0}, {id: "b", n: 0}] }}>
  <For each={local.rows} as="row" key={row.id}><Button onClick={set(row.n, 5)}>x</Button></For>
</View>"#;
    let rt = rt(src);
    let shown = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    let b = rt.get(&p("local.rows.1"));
    rt.set(&p("local.rows"), Value::list(vec![b])).unwrap();
    rt.dispatch(find(&rt, "Button", 0), "onClick", &shown[1], Value::Null);
    assert_eq!(rt.get(&p("local.rows.0.n")), Value::Num(5.0));
    assert_eq!(
        rt.get(&p("local.rows")).as_list().map(<[Value]>::len),
        Some(1)
    );
}

#[test]
fn nested_keyed_loops_follow_both_keys() {
    let src = r#"<View local={{ gs: [{id: "g1", rows: [{id: "r1", on: false}, {id: "r2", on: false}]}, {id: "g2", rows: [{id: "r3", on: false}]}] }}>
  <For each={local.gs} as="g" key={g.id}>
    <For each={g.rows} as="r" key={r.id}><Switch bind={r.on} /></For>
  </For>
</View>"#;
    let rt = rt(src);
    let outer = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    let inner = rt.for_frames(find(&rt, "For", 1), &outer[0]);
    // Both lists change: group g2 moves first, and r1 is removed from g1.
    let g1 = rt.get(&p("local.gs.0"));
    let g1 = g1.with_path(&["rows"], Value::list(vec![g1.at_path(&["rows", "1"])]));
    let g2 = rt.get(&p("local.gs.1"));
    rt.set(&p("local.gs"), Value::list(vec![g2, g1])).unwrap();
    rt.write_bind(find(&rt, "Switch", 0), &inner[1], Value::Bool(true))
        .unwrap();
    assert_eq!(rt.get(&p("local.gs.1.rows.0.id")), Value::str("r2"));
    assert_eq!(rt.get(&p("local.gs.1.rows.0.on")), Value::Bool(true));
    assert_eq!(rt.get(&p("local.gs.0.rows.0.on")), Value::Bool(false));
}

#[test]
fn an_item_named_like_a_scope_writes_the_item_it_reads() {
    let rt = rt(r#"<View shared={{ rows: [{done: false}] }}>
  <For each={shared.rows} as="local"><Checkbox bind={local.done} /></For>
</View>"#);
    let cb = find(&rt, "Checkbox", 0);
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    assert_eq!(rt.eval(cb, "bind", &frames[0]), Value::Bool(false));
    rt.write_bind(cb, &frames[0], Value::Bool(true)).unwrap();
    assert_eq!(
        rt.get(&p("local.done")),
        Value::Null,
        "the scope is untouched"
    );
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    assert_eq!(rt.eval(cb, "bind", &frames[0]), Value::Bool(true));
}

#[test]
fn an_item_of_a_computed_list_and_the_index_cannot_be_written() {
    let rt = rt(r#"<View local={{ rows: [{done: false}, {done: true}] }}>
  <For each={filter(local.rows, r => !r.done)} as="row" index="i">
    <Checkbox bind={row.done} />
    <Slider bind={i} />
  </For>
</View>"#);
    let frames = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    assert_eq!(frames.len(), 1);
    let start = rt.local();
    assert!(
        rt.write_bind(find(&rt, "Checkbox", 0), &frames[0], Value::Bool(true))
            .is_err()
    );
    assert!(
        rt.write_bind(find(&rt, "Slider", 0), &frames[0], Value::Num(4.0))
            .is_err()
    );
    assert_eq!(rt.local(), start);
}

/// A small deterministic generator, so the property test needs no extra crate.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

#[test]
fn random_ticks_through_stale_frames_change_only_their_row() {
    // Frames are taken once; the list is shuffled and shrunk between ticks.
    let mut g = Lcg(5);
    for round in 0..20 {
        let n = 2 + g.next(10) as usize;
        let body: Vec<String> = (0..n)
            .map(|i| format!("{{id: {i}, done: false}}"))
            .collect();
        let src = format!(
            r#"<View local={{{{ rows: [{}] }}}}><For each={{local.rows}} as="row" key={{row.id}}><Checkbox bind={{row.done}} /></For></View>"#,
            body.join(", ")
        );
        let rt = rt(&src);
        let cb = find(&rt, "Checkbox", 0);
        let shown = rt.for_frames(find(&rt, "For", 0), &Frame::root());
        let mut model: Vec<(usize, bool)> = (0..n).map(|i| (i, false)).collect();
        for _ in 0..10 {
            if model.len() > 1 && g.next(3) == 0 {
                model.remove(g.next(model.len() as u64) as usize);
            }
            let k = g.next(model.len() as u64) as usize;
            let j = g.next(model.len() as u64) as usize;
            model.swap(k, j);
            let list: Vec<Value> = model
                .iter()
                .map(|(id, d)| {
                    Value::empty_map()
                        .with_path(&["id"], Value::Num(*id as f64))
                        .with_path(&["done"], Value::Bool(*d))
                })
                .collect();
            rt.set(&p("local.rows"), Value::list(list)).unwrap();
            let at = g.next(model.len() as u64) as usize;
            let id = model[at].0;
            model[at].1 = !model[at].1;
            rt.write_bind(cb, &shown[id], Value::Bool(model[at].1))
                .unwrap();
            for (pos, (id, d)) in model.iter().enumerate() {
                let r = rt.get(&p(&format!("local.rows.{pos}")));
                assert_eq!(r.field("id"), Value::Num(*id as f64), "round {round}");
                assert_eq!(r.field("done"), Value::Bool(*d), "round {round}, row {id}");
            }
        }
    }
}

#[test]
fn a_bind_to_a_whole_scope_is_refused() {
    let rt = rt(r#"<View local={{ n: 1 }} shared={{ s: 1 }}>
  <Switch bind={local} /><Switch bind={shared} />
</View>"#);
    let (local, shared) = (rt.local(), rt.shared());
    for nth in 0..2 {
        let err = rt
            .write_bind(find(&rt, "Switch", nth), &Frame::root(), Value::Bool(true))
            .unwrap_err();
        assert!(err.contains("whole scope"), "{err}");
    }
    assert_eq!((rt.local(), rt.shared()), (local, shared));
}

#[test]
fn a_write_through_a_row_whose_loop_left_the_document_is_refused() {
    let mut rt = rt(KEYED);
    let cb = find(&rt, "Checkbox", 0);
    let shown = rt.for_frames(find(&rt, "For", 0), &Frame::root());
    rt.set(&p("shared.rows"), rows(&[("b", false), ("c", false)]))
        .unwrap();
    // The loop is unwrapped, so its node is gone.
    let (next, _) = rt.doc().reparse(
        &KEYED
            .replace(r#"<For each={shared.rows} as="row" key={row.id}>"#, "")
            .replace("</For>", ""),
        &Limits::default(),
    );
    rt.set_doc(next);
    let before = rt.shared();
    let got = rt.write_bind(cb, &shown[0], Value::Bool(true));
    // Whether or not the checkbox kept its node, nothing panics and nothing is written.
    assert!(got.is_err());
    assert_eq!(rt.shared(), before);
}
