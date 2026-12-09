// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Changes taken as patches where the runtime holds more than values: requests waiting,
//! action-list syntax errors, a formula changed in place, repeated keys and diagnostics of
//! the view as a whole. After every change the runtime that took the patches agrees with
//! one that took the whole map.

use std::rc::Rc;

use views_ir::{Artifact, Limits, NodeId};
use views_runtime::{FixtureHost, Frame, MemoryStore, Runtime, Value};

/// Two runtimes over one artifact, each with its own host, so what each host was told can
/// be compared too.
struct Pair {
    art: Artifact,
    by_patch: Runtime,
    whole: Runtime,
    hosts: [Rc<FixtureHost>; 2],
}

fn host() -> Rc<FixtureHost> {
    Rc::new(
        FixtureHost::default()
            .with_later("orders")
            .with_later("other")
            .with_data("sales", Value::Num(3.0))
            .with_time(1e6, 0),
    )
}

impl Pair {
    fn new(src: &str) -> Pair {
        let lim = Limits::default();
        let art = Artifact::create(src, lim);
        let hosts = [host(), host()];
        let rt = |h: &Rc<FixtureHost>| {
            Runtime::new(art.doc().clone(), h.clone(), MemoryStore::handle(), lim)
        };
        let (by_patch, whole) = (rt(&hosts[0]), rt(&hosts[1]));
        Pair {
            art,
            by_patch,
            whole,
            hosts,
        }
    }

    /// Do the same to both runtimes.
    fn both(&self, f: impl Fn(&Runtime)) {
        f(&self.by_patch);
        f(&self.whole);
    }

    fn check(&self, at: &str) {
        let (a, b) = (&self.by_patch, &self.whole);
        assert_eq!(a.doc(), b.doc(), "{at}: map");
        assert_eq!(a.diagnostics(), b.diagnostics(), "{at}: diagnostics");
        assert_eq!(a.waiting(), b.waiting(), "{at}: waiting");
        let cancelled = |i: usize| self.hosts[i].cancelled.borrow().clone();
        assert_eq!(cancelled(0), cancelled(1), "{at}: cancelled");
        assert_eq!(a.local(), b.local(), "{at}: local");
        assert_eq!(a.evals(), b.evals(), "{at}: evaluations");
        let values = |rt: &Runtime| {
            let mut out = vec![];
            for n in rt.doc().nodes.values() {
                for p in n.bindings.keys().filter(|p| !p.starts_with("on")) {
                    out.push(rt.eval(n.id, p, &Frame::root()));
                }
            }
            out
        };
        let (va, vb) = (values(a), values(b));
        assert_eq!(va, vb, "{at}: values");
        assert_eq!(
            a.diagnostics(),
            b.diagnostics(),
            "{at}: diagnostics after eval"
        );
        assert_eq!(a.evals(), b.evals(), "{at}: evaluations after eval");
        assert_eq!(a.fallbacks(), 0, "{at}: the patches did not fit");
    }

    /// Start from the source the pair was made with, then take each of `steps` as a whole
    /// new source, checking after each.
    fn run(mut self, steps: &[&str]) {
        self.check("start");
        for (i, s) in steps.iter().enumerate() {
            let p = self.art.replace_source(s.to_string());
            self.by_patch.apply(self.art.doc(), &p);
            self.whole.set_doc(self.art.doc().clone());
            self.check(&format!("step {i}"));
        }
    }
}

/// The `n`-th node with `tag`, in document order.
fn nth(rt: &Runtime, tag: &str, n: usize) -> NodeId {
    let d = rt.doc();
    let ids = d.preorder().into_iter().filter(|i| d.nodes[i].tag == tag);
    ids.into_iter().nth(n).expect("such a node")
}

fn press(rt: &Runtime, n: usize) {
    rt.dispatch(nth(rt, "Button", n), "onClick", &Frame::root(), Value::Null);
}

/// Given two requests waiting, when the button of one leaves, its action list is renamed and
/// everything comes back, then both runtimes stop waiting for the same requests and tell
/// their hosts the same.
#[test]
fn requests_waiting_end_alike_when_their_nodes_leave() {
    let s = r#"<View local={{ rows: [], done: 0 }}><Button onClick={query("orders", local.rows)}>L</Button><Button onClick={query("other", local.rows)}>O</Button></View>"#;
    let pair = Pair::new(s);
    pair.both(|rt| {
        press(rt, 0);
        press(rt, 1);
    });
    pair.run(&[
        &s.replace(
            r#"<Button onClick={query("orders", local.rows)}>L</Button>"#,
            "",
        ),
        &s.replace("<Button onClick", "<Button onXClick"),
        s,
    ]);
}

/// Given an action list and a formula that do not parse, when they are fixed, broken again,
/// moved into a `Stack`, dropped with the rest of the view, renamed and removed, then the
/// syntax errors come and go alike.
#[test]
fn action_syntax_errors_fixed_broken_and_removed_alike() {
    let bad = r#"<View local={{ n: 0 }}><Button onClick={set(local.n 1)}>A</Button><Text>{local.n +}</Text></View>"#;
    let good = r#"<View local={{ n: 0 }}><Button onClick={set(local.n, 1)}>A</Button><Text>{local.n}</Text></View>"#;
    let pair = Pair::new(bad);
    pair.both(|rt| press(rt, 0));
    let nested = bad
        .replace("<Button", "<Stack><Button")
        .replace("</Button>", "</Button></Stack>");
    pair.run(&[
        good,
        bad,
        &nested,
        "<View>",
        bad,
        &bad.replace("onClick", "onPress"),
        &bad.replace("<Button onClick={set(local.n 1)}>A</Button>", ""),
    ]);
}

/// Given two action lists, one broken, both pressed, when the broken one is fixed, broken,
/// removed, put back and a node is added before both, then the two runtimes agree.
#[test]
fn a_broken_list_next_to_a_working_one_alike() {
    let bad = r#"<View local={{ n: 0 }}><Button onClick={set(local.n 1)}>A</Button><Button onClick={set(local.n, 2)}>B</Button></View>"#;
    let pair = Pair::new(bad);
    pair.both(|rt| {
        press(rt, 0);
        press(rt, 1);
    });
    pair.run(&[
        &bad.replace("set(local.n 1)", "set(local.n, 1)"),
        bad,
        &bad.replace("<Button onClick={set(local.n 1)}>A</Button>", ""),
        bad,
        &bad.replace(
            "<View local={{ n: 0 }}>",
            "<View local={{ n: 0 }}><Text>t</Text>",
        ),
    ]);
}

/// Given a formula on a node that keeps its ID, when it is changed, made to read data the
/// host denies, left unfinished and put back, then its value and diagnostics follow alike.
#[test]
fn a_formula_changed_on_the_same_node_alike() {
    let s = r#"<View local={{ n: 1 }}><Text>{local.n}</Text><Text>{data.sales}</Text></View>"#;
    Pair::new(s).run(&[
        &s.replace("{local.n}", "{local.n + 1}"),
        &s.replace("{local.n}", "{data.zzz}"),
        &s.replace("{local.n}", "{local.n +"),
        s,
    ]);
}

/// Given a loop whose rows repeat a key and were drawn, when the key changes, comes back,
/// the loop moves into a `Stack`, leaves and returns, then the `duplicate-key` warning
/// follows alike.
#[test]
fn repeated_keys_follow_their_loop_alike() {
    let s = r#"<View local={{ xs: [{k: "a", v: 1}, {k: "a", v: 2}] }}><For each={local.xs} as="x" key={x.k}><Text>{x.v}</Text></For></View>"#;
    let pair = Pair::new(s);
    pair.both(|rt| {
        let (f, t) = (nth(rt, "For", 0), nth(rt, "Text", 0));
        for fr in rt.for_frames(f, &Frame::root()) {
            rt.text(t, &fr);
        }
    });
    let nested = s
        .replace("<For", "<Stack><For")
        .replace("</For>", "</For></Stack>");
    pair.run(&[
        &s.replace("key={x.k}", "key={x.v}"),
        s,
        &nested,
        "<View local={{ xs: [] }}>",
        s,
    ]);
}

/// Given a start that reads data the host denies (a diagnostic of the view as a whole),
/// when the name changes, the root goes, comes back and the source is emptied, then the
/// diagnostics stay alike.
#[test]
fn diagnostics_of_the_whole_view_stay_alike() {
    let s = r#"<View local={{ a: data.nope }}><Text>{local.a}</Text></View>"#;
    Pair::new(s).run(&[
        "<View local={{ a: data.nope2 }}><Text>x</Text></View>",
        "<Text>x</Text>",
        s,
        "",
    ]);
}
