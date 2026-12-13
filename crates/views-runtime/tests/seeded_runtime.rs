// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Seeded rules for the runtime (see `seeded/mod.rs` for the seed, the replay and the
//! iteration count):
//!
//! - **patches**: a view whose opening tag stays put while its body streams in random
//!   chunks, takes random cuts, inserts and copies, find-and-replace edits and cuts back to a
//!   prefix; a runtime that took every patch equals a fresh load of the final source: the
//!   map, the diagnostics, `local` and `shared`, and every bound value.
//! - **form**: random input on a form (typing any text, picking, clearing, wrong kinds of
//!   value, submit, reset) never panics; a submit goes through exactly when no field stops
//!   it and hands over the fields' values; a reset puts back every field's starting value,
//!   forgets the stop and runs `onReset` once.
//! - **synced**: copies of a `SyncedStore` that make writes while hearing some of the
//!   others', then hear every write in random orders, batches and repeats, hold the same
//!   value and the same writes as a copy that heard them all in stamp order.

mod seeded;

use std::rc::Rc;

use seeded::{Rng, chunks, corpus, floor, mutate, rule};
use views_ir::{Artifact, Doc, Edit, Limits, Patch};
use views_runtime::{
    FixtureHost, Frame, Host, MemoryStore, Runtime, SharedStore, SyncedStore, Value, Write,
};

const FILE: &str = "seeded_runtime";

fn host() -> Rc<dyn Host> {
    Rc::new(FixtureHost::default().with_data("sales", Value::Num(3.0)))
}

/// Every bound value of every node outside loops, in document order (IDs differ between
/// a map that lived through changes and a fresh one).
fn values(rt: &Runtime) -> Vec<(String, String, Value)> {
    let doc = rt.doc();
    let mut out = vec![];
    for id in doc.preorder() {
        let n = &doc.nodes[&id];
        // `data` answers are kept for the viewer's life once asked, so a formula that reads
        // the whole `data` scope sees the names asked before; its value is left out.
        for (prop, src) in n.bindings.iter().filter(|(p, _)| !p.starts_with("on")) {
            let v = rt.eval(id, prop, &Frame::root());
            if !src.contains("data") {
                out.push((n.tag.clone(), prop.clone(), v));
            }
        }
    }
    out
}

/// The diagnostics, each with its node's place in document order in place of its ID, in a
/// fixed order (the runtime lists them by node ID, which differs between the two maps).
fn diagnostics(rt: &Runtime) -> Vec<String> {
    let order = rt.doc().preorder();
    rt.diagnostics()
        .into_iter()
        .map(|mut d| {
            let place = d.node.take().map(|id| order.iter().position(|o| *o == id));
            format!("{place:?} {d:?}")
        })
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// One random change to the body of `cur` (the part after `head` bytes).
/// The patches it made, as the artifact reports them.
fn change(
    art: &mut Artifact,
    rng: &mut Rng,
    head: usize,
    body: &str,
    fed: &mut usize,
) -> Vec<Patch> {
    let cur = art.source().to_string();
    match rng.below(5) {
        0 | 1 => {
            if *fed >= body.len() {
                return vec![];
            }
            let chunk = chunks(&body[*fed..], rng)[0];
            *fed += chunk.len();
            art.append(chunk)
        }
        2 => {
            let (h, b) = cur.split_at(head);
            art.replace_source(format!("{h}{}", mutate(b, rng)))
        }
        3 if cur.len() > head + 4 => {
            let i = floor(&cur, head + rng.below(cur.len() - head));
            let mut j = (i + 3 + rng.below(12)).min(cur.len());
            while !cur.is_char_boundary(j) {
                j += 1;
            }
            let find = cur[i..j].to_string();
            let with = format!("{find}{}", rng.pick(seeded::SNIPPETS));
            // An edit that does not match once changes nothing, as for a host.
            art.apply_edits(&[Edit::new(find, with)])
                .unwrap_or_default()
        }
        _ => {
            let keep = floor(&cur, head + rng.below(cur.len() - head + 1));
            art.replace_source(cur[..keep].to_string())
        }
    }
}

/// Seeds that once failed (see `formula_gone.rs`): a formula's error left behind when a cut
/// took the formula away, one not reported again when the same text came back, and two
/// left behind when a node's formula, new or the same, was held back as not yet finished.
const PATCH_SEEDS: &[u64] = &[
    0x0c4f_33c9_a4bf_2a55,
    0xbfa7_2df7_1fcb_216e,
    0xb5df_b9d3_d07f_c0bd,
    0x6351_30f1_2da0_cc2f,
];

#[test]
fn patches() {
    let limits = Limits::default();
    let views: Vec<(usize, String)> = corpus()
        .into_iter()
        .filter_map(|(_, src)| {
            let doc = Doc::parse(&src, &limits);
            let root = doc.root_node()?;
            let first = doc.node(*root.children.first()?)?;
            Some((first.span.start, src))
        })
        .collect();
    rule(FILE, "patches", PATCH_SEEDS, 30, |rng| {
        let (head, src) = rng.pick(&views).clone();
        let (h, body) = src.split_at(head);
        let mut art = Artifact::create(h, limits);
        let store = MemoryStore::handle();
        let mut a = Runtime::new(art.doc().clone(), host(), store, limits);
        let mut fed = 0;
        for step in 0..rng.range(5, 60) {
            let p = change(&mut art, rng, head, body, &mut fed);
            a.apply(art.doc(), &p);
            if rng.one_in(8) || step == 0 {
                compare(&a, &art, &limits, step);
            }
        }
        compare(&a, &art, &limits, usize::MAX);
    });
}

/// The runtime that took the patches against a fresh load of the artifact's source.
fn compare(a: &Runtime, art: &Artifact, limits: &Limits, step: usize) {
    let src = art.source();
    let b = Runtime::new(
        Doc::parse(src, limits),
        host(),
        MemoryStore::handle(),
        *limits,
    );
    let at = format!("step {step}; source:\n{src}");
    assert_eq!(a.doc(), art.doc(), "map, {at}");
    assert_eq!(values(a), values(&b), "values, {at}");
    assert_eq!(a.local(), b.local(), "local, {at}");
    assert_eq!(a.shared(), b.shared(), "shared, {at}");
    // A denied data name stays on the view after the last read of it goes (runtime.md:
    // until the host reloads its data), so a fresh load that never read it lacks it.
    // An `expr-eval` error is that of the last evaluation of the formula in any row, so it
    // follows what was read and drawn before (here, formulas meant for a row read at the
    // root); it is left out.
    let fresh = diagnostics(&b);
    let mut kept = diagnostics(a);
    kept.retain(|d| !d.contains("host-denied") || fresh.contains(d));
    let no_eval = |l: Vec<String>| -> Vec<String> {
        l.into_iter()
            .filter(|d| !d.contains("\"expr-eval\""))
            .collect()
    };
    assert_eq!(no_eval(kept), no_eval(fresh), "diagnostics, {at}");
    assert_eq!(a.fallbacks(), 0, "the patches did not fit, {at}");
}

const FORM: &str = r#"<View version="0.1" local={{ name: "Ada", email: "", seats: 2, plan: "basic", agree: false, tags: ["a"], day: null, sent: 0, resets: 0, last: null }} shared={{ note: "hi" }}>
<Form resetShared onSubmit={set(local.sent, local.sent + 1); set(local.last, event)} onReset={set(local.resets, local.resets + 1)}>
  <TextField label="Name" bind={local.name} required minLength={2} maxLength={20} />
  <TextField label="Email" type="email" bind={local.email} />
  <NumberInput label="Seats" bind={local.seats} min={1} max={10} />
  <Select label="Plan" bind={local.plan} options={["basic", "pro"]} required />
  <Checkbox label="Agree" bind={local.agree} required />
  <TagInput label="Tags" bind={local.tags} />
  <DatePicker label="Day" bind={local.day} min="2026-01-01" />
  <TextArea label="Note" bind={shared.note} maxLength={40} />
</Form>
</View>"#;

/// The bound fields and their starting values.
const FIELDS: &[&str] = &[
    "local.name",
    "local.email",
    "local.seats",
    "local.plan",
    "local.agree",
    "local.tags",
    "local.day",
    "shared.note",
];

fn path(p: &str) -> Vec<String> {
    p.split('.').map(str::to_string).collect()
}

/// A value a reader's input could leave in a field, of any kind.
fn input(rng: &mut Rng) -> Value {
    const TEXT: &[&str] = &[
        "",
        " ",
        "Ada",
        "a@b.co",
        "not an address",
        "2027-03-14",
        "2025-12-31",
        "pro",
        "basic",
        "élan 名前",
        "\n\t",
        "{local.x}",
    ];
    match rng.below(9) {
        0 => Value::Null,
        1 => Value::Bool(rng.one_in(2)),
        2 => Value::Num(rng.range(0, 14) as f64 - 2.0),
        3 => Value::Num(f64::NAN),
        4 => Value::str("x".repeat(rng.range(0, 300))),
        5 => Value::list(
            (0..rng.below(4))
                .map(|_| Value::str(*rng.pick(TEXT)))
                .collect(),
        ),
        _ => Value::str(*rng.pick(TEXT)),
    }
}

#[test]
fn form() {
    let limits = Limits::default();
    rule(FILE, "form", &[], 200, |rng| {
        let doc = Doc::parse(FORM, &limits);
        let rt = Runtime::new(doc, host(), MemoryStore::handle(), limits);
        let root = Frame::root();
        let form = rt
            .doc()
            .preorder()
            .into_iter()
            .find(|id| rt.doc().nodes[id].tag == "Form")
            .expect("a form");
        let start: Vec<Value> = FIELDS.iter().map(|p| rt.get(&path(p))).collect();
        let mut log = vec![];
        for _ in 0..rng.range(1, 40) {
            match rng.below(6) {
                0 => {
                    let sent = rt.get(&path("local.sent"));
                    let clear = rt.form_problems(form, &root).is_empty();
                    let want = rt.form_values(form, &root);
                    rt.submit(form, &root);
                    log.push("submit");
                    let now = rt.get(&path("local.sent"));
                    let went = now != sent;
                    assert_eq!(went, clear, "a submit goes through iff no field stops it");
                    assert_eq!(rt.form_stopped(form, &root), !clear, "{log:?}");
                    if went {
                        let last = rt.get(&path("local.last"));
                        assert_eq!(format!("{last:?}"), format!("{want:?}"), "{log:?}");
                    }
                }
                1 => {
                    let resets = rt.get(&path("local.resets"));
                    rt.reset(form, &root);
                    log.push("reset");
                    let now: Vec<Value> = FIELDS.iter().map(|p| rt.get(&path(p))).collect();
                    assert_eq!(now, start, "a reset puts back the starting values: {log:?}");
                    assert!(!rt.form_stopped(form, &root), "{log:?}");
                    let one = Value::Num(resets.as_num().unwrap_or(0.0) + 1.0);
                    assert_eq!(rt.get(&path("local.resets")), one, "{log:?}");
                }
                2 => {
                    let p = *rng.pick(FIELDS);
                    let _ = rt.set(&path(p), Value::Null);
                    log.push("clear");
                }
                _ => {
                    let p = *rng.pick(FIELDS);
                    let _ = rt.set(&path(p), input(rng));
                    log.push("type");
                }
            }
            // Reading every field's problem and line must not fail either.
            for (id, f) in rt.form_fields(form, &root) {
                let _ = rt.field_line(id, &f);
            }
            let _ = rt.form_note(form, &root);
        }
    });
}

/// A write at a random path of a small set, from copy `store`.
fn write(store: &mut SyncedStore, rng: &mut Rng) {
    const PATHS: &[&str] = &["a", "a.x", "a.y", "a.x.deep", "b", "b.0", "c"];
    let p = path(rng.pick(PATHS));
    match rng.below(6) {
        0 => {
            let mut start = Value::empty_map();
            for k in ["a", "c", "d"] {
                if rng.one_in(2) {
                    start = start.with_path(&[k.to_string()], Value::Num(rng.below(9) as f64));
                }
            }
            store.init(&start);
        }
        1 => store.set(&p, Value::empty_map()),
        2 => store.set(&p, Value::list(vec![Value::Num(1.0), Value::Null])),
        _ => store.set(&p, Value::Num(rng.below(100) as f64)),
    }
}

#[test]
fn synced() {
    rule(FILE, "synced", &[], 200, |rng| {
        let n = rng.range(2, 4);
        let mut copies: Vec<SyncedStore> = (0..n).map(|i| SyncedStore::new(i as u64 + 1)).collect();
        let mut sent: Vec<Write> = vec![];
        // Writes, each copy hearing a random part of what was sent so far.
        for _ in 0..rng.range(1, 30) {
            let i = rng.below(n);
            if rng.one_in(3) && !sent.is_empty() {
                let k = rng.below(sent.len());
                let heard: Vec<Write> = (0..=k).map(|_| rng.pick(&sent).clone()).collect();
                copies[i].receive(heard);
            }
            write(&mut copies[i], rng);
            sent.extend(copies[i].take_outgoing());
        }
        // Then every copy hears everything, shuffled, repeated, in batches.
        for c in copies.iter_mut() {
            let mut all = sent.clone();
            all.extend((0..rng.below(sent.len() + 1)).map(|_| rng.pick(&sent).clone()));
            rng.shuffle(&mut all);
            while !all.is_empty() {
                let take = rng.range(1, all.len());
                c.receive(all.drain(..take).collect::<Vec<_>>());
            }
        }
        let mut ordered = sent.clone();
        ordered.sort_by_key(|w| w.stamp);
        let mut reference = SyncedStore::new(99);
        reference.receive(ordered);
        for (i, c) in copies.iter().enumerate() {
            assert_eq!(c.get(), reference.get(), "copy {i} differs in value");
            assert_eq!(c.writes(), reference.writes(), "copy {i} differs in writes");
        }
    });
}
