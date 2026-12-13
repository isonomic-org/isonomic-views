// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keyed loop instances. Component state is keyed by
//! `(node ID, loop instance)`; these tests pin how the instance of a `For` row is formed when
//! the list is derived (sorted or filtered) and its order changes.

use std::collections::BTreeMap;
use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{DenyAll, Frame, Inst, MemoryStore, Runtime, Value};

fn runtime(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn find(rt: &Runtime, tag: &str) -> NodeId {
    rt.doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == tag)
        .unwrap()
}

fn p(s: &str) -> Vec<String> {
    s.split('.').map(String::from).collect()
}

fn row(id: &str, rank: f64) -> Value {
    Value::map(BTreeMap::from([
        ("id".to_string(), Value::str(id)),
        ("rank".to_string(), Value::Num(rank)),
    ]))
}

/// The instance of each row by the row's `id`, in the order the rows are shown.
fn instances(rt: &Runtime) -> Vec<(String, Inst)> {
    let each = find(rt, "For");
    let field = find(rt, "TextField");
    rt.for_frames(each, &Frame::root())
        .into_iter()
        .map(|f| (rt.eval(field, "label", &f).to_text(), f.inst))
        .collect()
}

const KEYED: &str = r#"<View local={{ rows: [] }}>
  <For each={sortBy(local.rows, r => r.rank)} as="r" key={r.id}>
    <TextField label={r.id} />
  </For>
</View>"#;

const UNKEYED: &str = r#"<View local={{ rows: [] }}>
  <For each={sortBy(local.rows, r => r.rank)} as="r">
    <TextField label={r.id} />
  </For>
</View>"#;

/// Given a `For` with `key={r.id}` over `sortBy(local.rows, r => r.rank)`, when
/// the ranks change so the rows show in reverse order, then each row keeps the instance it
/// had (the state of its text field goes with it).
#[test]
fn a_keyed_row_of_a_sorted_list_keeps_its_instance_when_the_order_flips() {
    let rt = runtime(KEYED);
    rt.set(
        &p("local.rows"),
        Value::list(vec![row("a", 1.0), row("b", 2.0), row("c", 3.0)]),
    )
    .unwrap();
    let before: BTreeMap<String, Inst> = instances(&rt).into_iter().collect();
    rt.set(
        &p("local.rows"),
        Value::list(vec![row("a", 3.0), row("b", 2.0), row("c", 1.0)]),
    )
    .unwrap();
    let shown = instances(&rt);
    let order: Vec<&str> = shown.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(order, vec!["c", "b", "a"]);
    for (k, inst) in shown {
        assert_eq!(before[&k], inst, "row {k}");
    }
}

/// Given the same list without `key`, when the order flips, then the instance
/// stays with the position, not the row: the first shown row has the instance the old first
/// row had (the behaviour the `unkeyed-list` hint warns about).
#[test]
fn an_unkeyed_row_of_a_sorted_list_takes_the_instance_of_its_position() {
    let rt = runtime(UNKEYED);
    rt.set(
        &p("local.rows"),
        Value::list(vec![row("a", 1.0), row("b", 2.0), row("c", 3.0)]),
    )
    .unwrap();
    let before = instances(&rt);
    rt.set(
        &p("local.rows"),
        Value::list(vec![row("a", 3.0), row("b", 2.0), row("c", 1.0)]),
    )
    .unwrap();
    let after = instances(&rt);
    assert_eq!(after[0].0, "c");
    assert_eq!(after[0].1, before[0].1);
    assert_ne!(after[0].1, before[2].1);
}

/// Given a keyed `For` over `filter(local.rows, r => r.rank > local.min)`, when
/// the filter hides the first row, then the rows still shown keep their instances.
#[test]
fn a_keyed_row_of_a_filtered_list_keeps_its_instance_when_rows_before_it_hide() {
    let src = r#"<View local={{ rows: [], min: 0 }}>
  <For each={filter(local.rows, r => r.rank > local.min)} as="r" key={r.id}>
    <TextField label={r.id} />
  </For>
</View>"#;
    let rt = runtime(src);
    rt.set(
        &p("local.rows"),
        Value::list(vec![row("a", 1.0), row("b", 2.0), row("c", 3.0)]),
    )
    .unwrap();
    let before: BTreeMap<String, Inst> = instances(&rt).into_iter().collect();
    rt.set(&p("local.min"), Value::Num(1.0)).unwrap();
    let after = instances(&rt);
    assert_eq!(after.len(), 2);
    for (k, inst) in after {
        assert_eq!(before[&k], inst, "row {k}");
    }
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// Given twelve keyed rows, when their ranks are shuffled 100 times, then the
/// instance of each row never changes and no two rows share an instance.
#[test]
fn keyed_instances_survive_random_reorders_and_stay_distinct() {
    let rt = runtime(KEYED);
    let ids: Vec<String> = (0..12).map(|i| format!("r{i}")).collect();
    let mut rng = Rng(31);
    let mut first: Option<BTreeMap<String, Inst>> = None;
    for _ in 0..100 {
        let mut ranks: Vec<usize> = (0..ids.len()).collect();
        for i in (1..ranks.len()).rev() {
            let j = rng.below(i + 1);
            ranks.swap(i, j);
        }
        let rows = ids
            .iter()
            .zip(&ranks)
            .map(|(id, r)| row(id, *r as f64))
            .collect();
        rt.set(&p("local.rows"), Value::list(rows)).unwrap();
        let now: BTreeMap<String, Inst> = instances(&rt).into_iter().collect();
        let distinct: std::collections::BTreeSet<&Inst> = now.values().collect();
        assert_eq!(distinct.len(), ids.len());
        match &first {
            None => first = Some(now),
            Some(f) => assert_eq!(f, &now),
        }
    }
}

/// Given a keyed row inside a keyed row (rows of groups), when the groups swap
/// places, then each inner row keeps its two-level instance, so a keyed child's state
/// survives a reorder of its keyed parent.
#[test]
fn nested_keyed_rows_keep_their_instances_when_the_outer_list_reorders() {
    let src = r#"<View local={{ groups: [] }}>
  <For each={sortBy(local.groups, g => g.rank)} as="g" key={g.id}>
    <For each={g.items} as="it" key={it}>
      <TextField label={g.id + "/" + it} />
    </For>
  </For>
</View>"#;
    let rt = runtime(src);
    let group = |id: &str, rank: f64| {
        Value::map(BTreeMap::from([
            ("id".to_string(), Value::str(id)),
            ("rank".to_string(), Value::Num(rank)),
            (
                "items".to_string(),
                Value::list(vec![Value::str("x"), Value::str("y")]),
            ),
        ]))
    };
    let inner = |rt: &Runtime| -> BTreeMap<String, Inst> {
        let fors: Vec<NodeId> = rt
            .doc()
            .preorder()
            .into_iter()
            .filter(|id| rt.doc().nodes[id].tag == "For")
            .collect();
        let field = find(rt, "TextField");
        let mut out = BTreeMap::new();
        for g in rt.for_frames(fors[0], &Frame::root()) {
            for f in rt.for_frames(fors[1], &g) {
                out.insert(rt.eval(field, "label", &f).to_text(), f.inst);
            }
        }
        out
    };
    rt.set(
        &p("local.groups"),
        Value::list(vec![group("g1", 1.0), group("g2", 2.0)]),
    )
    .unwrap();
    let before = inner(&rt);
    assert_eq!(before.len(), 4);
    rt.set(
        &p("local.groups"),
        Value::list(vec![group("g1", 2.0), group("g2", 1.0)]),
    )
    .unwrap();
    assert_eq!(inner(&rt), before);
}
