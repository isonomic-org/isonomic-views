// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A write re-evaluates only the bindings whose paths overlap it: inside `For` a write to
//! one row reaches that row only, and a write of the value already held reaches nothing.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, MemoryStore, Runtime, Value};

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn tags(rt: &Runtime, tag: &str) -> Vec<NodeId> {
    rt.doc()
        .preorder()
        .into_iter()
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .collect()
}

fn find(rt: &Runtime, tag: &str) -> NodeId {
    tags(rt, tag)[0]
}

fn p(s: &str) -> Vec<String> {
    s.split('.').map(String::from).collect()
}

fn rows_src(n: usize, each: &str, body: &str) -> String {
    let rows: Vec<String> = (0..n)
        .map(|i| format!("{{id: {i}, name: \"r{i}\", done: false}}"))
        .collect();
    format!(
        r#"<View local={{{{ rows: [{}], q: "" }}}}><For each={{{each}}} as="row" key={{row.id}}>{body}</For></View>"#,
        rows.join(", ")
    )
}

/// Evaluate `props` of `id` in every row; the texts read, in row order.
fn read_all(rt: &Runtime, id: NodeId, props: &[&str]) -> Vec<String> {
    let mut out = vec![];
    for f in rt.for_frames(find(rt, "For"), &Frame::root()) {
        for prop in props {
            out.push(rt.eval(id, prop, &f).to_text());
        }
    }
    out
}

#[test]
fn ticking_one_row_re_evaluates_only_that_row() {
    let rt = rt(&rows_src(
        200,
        "local.rows",
        "<Checkbox bind={row.done} label={row.name} />",
    ));
    let cb = find(&rt, "Checkbox");
    read_all(&rt, cb, &["bind", "label"]);
    let frames = rt.for_frames(find(&rt, "For"), &Frame::root());
    let before = rt.evals();
    rt.write_bind(cb, &frames[7], Value::Bool(true)).unwrap();
    let after = read_all(&rt, cb, &["bind", "label"]);
    // The list itself and row 7's checkbox; its label reads another field.
    assert_eq!(rt.evals() - before, 2);
    assert_eq!(after[14], "true");
}

#[test]
fn a_write_to_one_row_in_a_nested_loop_reaches_that_row_only() {
    let src = r#"<View local={{ gs: [{rows: [{n: 1}, {n: 2}]}, {rows: [{n: 3}, {n: 4}]}] }}>
  <For each={local.gs} as="g"><For each={g.rows} as="r"><Text>{r.n}</Text></For></For>
</View>"#;
    let rt = rt(src);
    let (outer, inner, text) = (tags(&rt, "For")[0], tags(&rt, "For")[1], find(&rt, "Text"));
    let all = |rt: &Runtime| {
        let mut out = vec![];
        for g in rt.for_frames(outer, &Frame::root()) {
            for r in rt.for_frames(inner, &g) {
                out.push(rt.text(text, &r));
            }
        }
        out
    };
    all(&rt);
    let before = rt.evals();
    rt.set(&p("local.gs.1.rows.0.n"), Value::Num(30.0)).unwrap();
    assert_eq!(all(&rt), ["1", "2", "30", "4"]);
    // The outer list, the inner list of group 1, and the one text.
    assert_eq!(rt.evals() - before, 3);
}

#[test]
fn a_new_order_still_reaches_every_reader_of_the_position() {
    let rt = rt(&rows_src(
        3,
        "local.rows",
        "<Text>{index}: {row.name}</Text>",
    ));
    let text = find(&rt, "Text");
    let all = |rt: &Runtime| {
        rt.for_frames(find(rt, "For"), &Frame::root())
            .iter()
            .map(|f| rt.text(text, f))
            .collect::<Vec<_>>()
    };
    assert_eq!(all(&rt), ["0: r0", "1: r1", "2: r2"]);
    let l = rt.get(&p("local.rows"));
    let l = l.as_list().unwrap();
    rt.set(
        &p("local.rows"),
        Value::list(vec![l[2].clone(), l[0].clone(), l[1].clone()]),
    )
    .unwrap();
    assert_eq!(all(&rt), ["0: r2", "1: r0", "2: r1"]);
    // Removing a row from the top moves every position.
    let l = rt.get(&p("local.rows"));
    rt.set(
        &p("local.rows"),
        Value::list(l.as_list().unwrap()[1..].to_vec()),
    )
    .unwrap();
    assert_eq!(all(&rt), ["0: r0", "1: r1"]);
    // A write inside a row still reaches that row.
    rt.set(&p("local.rows.0.name"), Value::str("x")).unwrap();
    assert_eq!(all(&rt), ["0: x", "1: r1"]);
}

#[test]
fn rows_of_a_computed_list_follow_every_write_to_what_it_reads() {
    let rt = rt(&rows_src(
        4,
        "filter(local.rows, r => !r.done)",
        "<Text>{row.name}</Text>",
    ));
    let text = find(&rt, "Text");
    let all = |rt: &Runtime| {
        rt.for_frames(find(rt, "For"), &Frame::root())
            .iter()
            .map(|f| rt.text(text, f))
            .collect::<Vec<_>>()
    };
    assert_eq!(all(&rt), ["r0", "r1", "r2", "r3"]);
    rt.set(&p("local.rows.1.done"), Value::Bool(true)).unwrap();
    rt.set(&p("local.rows.2.name"), Value::str("two")).unwrap();
    assert_eq!(all(&rt), ["r0", "two", "r3"]);
}

#[test]
fn a_write_re_evaluates_readers_above_and_below_its_path_only() {
    let rt = rt(r#"<View local={{ form: {email: ""}, formx: 1, b: 2 }}>
  <Text>{keys(local.form)}</Text>
  <Text>{local.form.email}</Text>
  <Text>{local.formx}</Text>
  <Text>{local.b}</Text>
</View>"#);
    let texts = tags(&rt, "Text");
    let all = |rt: &Runtime| texts.iter().for_each(|t| drop(rt.text(*t, &Frame::root())));
    all(&rt);
    let before = rt.evals();
    rt.set(&p("local.form.email"), Value::str("x")).unwrap();
    all(&rt);
    assert_eq!(rt.evals() - before, 2);
    let before = rt.evals();
    rt.set(&p("local.form"), Value::empty_map()).unwrap();
    all(&rt);
    assert_eq!(
        rt.evals() - before,
        2,
        "a write above reaches the reader below"
    );
}

#[test]
fn an_action_that_sets_an_equal_value_re_evaluates_nothing() {
    let rt = rt(r#"<View local={{ n: 3 }} shared={{ s: [1, 2] }}>
  <Text>{local.n + 1}</Text><Text>{count(shared.s)}</Text>
  <Button onClick={set(local.n, 3); set(shared.s, [1, 2])}>Same</Button>
  <Slider bind={local.n} />
</View>"#);
    let texts = tags(&rt, "Text");
    let all = |rt: &Runtime| texts.iter().for_each(|t| drop(rt.text(*t, &Frame::root())));
    all(&rt);
    let version = rt.shared();
    let before = rt.evals();
    rt.dispatch(find(&rt, "Button"), "onClick", &Frame::root(), Value::Null);
    rt.write_bind(find(&rt, "Slider"), &Frame::root(), Value::Num(3.0))
        .unwrap();
    all(&rt);
    assert_eq!(rt.evals(), before);
    assert_eq!(rt.shared(), version);
    rt.write_bind(find(&rt, "Slider"), &Frame::root(), Value::Num(4.0))
        .unwrap();
    all(&rt);
    assert_eq!(
        rt.evals() - before,
        1,
        "a new value still reaches its reader"
    );
}

#[test]
fn an_equal_shared_write_does_not_raise_the_store_version() {
    let store = MemoryStore::handle();
    let rt = Runtime::new(
        Doc::parse("<View shared={{ s: 1 }}></View>", &Limits::default()),
        Rc::new(DenyAll),
        store.clone(),
        Limits::default(),
    );
    let v = store.borrow().version();
    rt.set(&p("shared.s"), Value::Num(1.0)).unwrap();
    assert_eq!(store.borrow().version(), v);
    rt.set(&p("shared.s"), Value::Num(2.0)).unwrap();
    assert_eq!(store.borrow().version(), v + 1);
}

#[test]
fn null_written_where_nothing_was_is_stored() {
    let rt = rt("<View local={{ a: 1 }}><Text>{keys(local)}</Text></View>");
    rt.set(&p("local.b"), Value::Null).unwrap();
    assert_eq!(rt.text(find(&rt, "Text"), &Frame::root()), "a, b");
}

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
fn random_row_writes_re_evaluate_exactly_the_rows_they_change() {
    let mut g = Lcg(11);
    let rt = rt(&rows_src(
        30,
        "local.rows",
        "<Checkbox bind={row.done} label={row.name} />",
    ));
    let cb = find(&rt, "Checkbox");
    let mut model = [false; 30];
    read_all(&rt, cb, &["bind", "label"]);
    for i in 0..200 {
        let at = g.next(30) as usize;
        let v = g.next(2) == 0;
        let want = if model[at] == v { 0 } else { 2 };
        model[at] = v;
        let before = rt.evals();
        rt.set(&p(&format!("local.rows.{at}.done")), Value::Bool(v))
            .unwrap();
        let got = read_all(&rt, cb, &["bind"]);
        read_all(&rt, cb, &["label"]);
        assert_eq!(rt.evals() - before, want, "write {i} to row {at}");
        assert_eq!(got[at], v.to_string());
    }
}

const KEYED_LABELS: &str = r#"<View local={{ rows: [{id: "a", t: "A"}, {id: "b", t: "B"}] }}>
  <For each={local.rows} as="row" key={row.id}><Checkbox label={row.t} /></For>
</View>"#;

fn labels(rt: &Runtime) -> Vec<String> {
    read_all(rt, find(rt, "Checkbox"), &["label"])
}

#[test]
fn a_row_given_another_rows_key_shows_its_own_values() {
    let rt = rt(KEYED_LABELS);
    assert_eq!(labels(&rt), ["A", "B"]);
    rt.set(&p("local.rows.0.id"), Value::str("b")).unwrap();
    assert_eq!(labels(&rt), ["A", "B"]);
}

#[test]
fn keys_handed_from_row_to_row_never_show_a_value_read_elsewhere() {
    let rt = rt(KEYED_LABELS);
    assert_eq!(labels(&rt), ["A", "B"]);
    rt.set(&p("local.rows.0.id"), Value::str("x")).unwrap();
    assert_eq!(labels(&rt), ["A", "B"]);
    rt.set(&p("local.rows.1.id"), Value::str("a")).unwrap();
    assert_eq!(labels(&rt), ["A", "B"]);
}

#[test]
fn rows_swapped_one_at_a_time_show_their_own_values() {
    let rt = rt(KEYED_LABELS);
    assert_eq!(labels(&rt), ["A", "B"]);
    let (a, b) = (rt.get(&p("local.rows.0")), rt.get(&p("local.rows.1")));
    // After the first write both rows carry key b, at positions 0 and 1.
    rt.set(&p("local.rows.0"), b).unwrap();
    assert_eq!(labels(&rt), ["B", "B"]);
    rt.set(&p("local.rows.1"), a).unwrap();
    assert_eq!(labels(&rt), ["B", "A"]);
}

#[test]
fn a_row_inserted_before_and_a_sort_show_every_row_its_own_values() {
    let src = r#"<View local={{ rows: [{id: "a", t: "A"}, {id: "b", t: "B"}], asc: true }}>
  <For each={local.rows} as="row" key={row.id}><Checkbox label={row.t} /></For>
  <Button onClick={set(local.rows, sortBy(local.rows, r => r.t, local.asc)); toggle(local.asc)}>Sort</Button>
</View>"#;
    let rt = rt(src);
    assert_eq!(labels(&rt), ["A", "B"]);
    rt.dispatch(
        tags(&rt, "Button")[0],
        "onClick",
        &Frame::root(),
        Value::Null,
    );
    assert_eq!(labels(&rt), ["B", "A"]);
    // A row inserted before the others moves every position.
    let c = Value::empty_map()
        .with_path(&["id"], Value::str("c"))
        .with_path(&["t"], Value::str("C"));
    let mut l = vec![c];
    l.extend(rt.get(&p("local.rows")).as_list().unwrap().iter().cloned());
    rt.set(&p("local.rows"), Value::list(l)).unwrap();
    assert_eq!(labels(&rt), ["C", "B", "A"]);
    // A move of one row inside the list, written as one list.
    let l = rt.get(&p("local.rows"));
    let l = l.as_list().unwrap();
    let mut moved = l.to_vec();
    moved.rotate_left(1);
    rt.set(&p("local.rows"), Value::list(moved.clone()))
        .unwrap();
    let want: Vec<String> = moved.iter().map(|r| r.field("t").to_text()).collect();
    assert_eq!(labels(&rt), want);
}
