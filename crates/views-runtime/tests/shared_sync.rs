// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared state that tells its viewers of changes, and copies of it kept in step through the
//! host: writes that cross, writes heard twice or late, and two runtimes that converge.

use std::{cell::RefCell, rc::Rc};

use views_expr::Value;
use views_ir::{Doc, Limits};
use views_runtime::{
    Change, DenyAll, Listener, MemoryStore, Runtime, SharedHandle, SharedStore, Stamp, SyncedStore,
    Write,
};

fn path(p: &str) -> Vec<String> {
    p.split('.').map(str::to_string).collect()
}

fn num(n: f64) -> Value {
    Value::Num(n)
}

/// A listener that keeps every change it hears.
fn heard() -> (Listener, Rc<RefCell<Vec<Change>>>) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    (
        Rc::new(move |c: &Change| l.borrow_mut().push(c.clone())),
        log,
    )
}

/// Hand every write each store made to every other store, until none is left.
fn pump(stores: &[Rc<RefCell<SyncedStore>>]) {
    loop {
        let mut moved = false;
        for (i, from) in stores.iter().enumerate() {
            let out = from.borrow_mut().take_outgoing();
            moved |= !out.is_empty();
            for (j, to) in stores.iter().enumerate() {
                if i != j {
                    to.borrow_mut().receive(out.clone());
                }
            }
        }
        if !moved {
            return;
        }
    }
}

/// Given a store in memory with a listener, when a path is set, the starting record fills
/// it and the listener is removed, then it hears each change with its path and version, and
/// nothing after it was removed.
#[test]
fn a_store_in_memory_tells_its_listeners() {
    let mut s = MemoryStore::new();
    let (l, log) = heard();
    let id = s.subscribe(l).expect("a store in memory tells");
    s.set(&path("count"), num(1.0));
    s.init(&Value::map(
        [("count".into(), num(0.0)), ("name".into(), Value::str("a"))].into(),
    ));
    s.init(&Value::map([("count".into(), num(0.0))].into()));
    assert_eq!(
        *log.borrow(),
        [Change::new(path("count"), 1), Change::new(vec![], 2)],
        "a starting record that adds nothing is not a change"
    );
    s.unsubscribe(id);
    s.set(&path("count"), num(2.0));
    assert_eq!(log.borrow().len(), 2);
}

/// A store that keeps the default `subscribe`: viewers poll it at each frame.
struct Quiet(MemoryStore);

impl SharedStore for Quiet {
    fn get(&self) -> Value {
        self.0.get()
    }
    fn set(&mut self, path: &[String], value: Value) {
        self.0.set(path, value)
    }
    fn init(&mut self, defaults: &Value) {
        self.0.init(defaults)
    }
    fn version(&self) -> u64 {
        self.0.version()
    }
}

/// Given a store that does not implement `subscribe`, when a runtime asks to watch it, then
/// it gets nothing back, and `sync` still picks up a change made behind its back.
#[test]
fn a_store_that_never_tells_is_still_read_each_frame() {
    let store: SharedHandle = Rc::new(RefCell::new(Quiet(MemoryStore::new())));
    let rt = runtime(
        "<View version=\"0.1\" shared={{ n: 1 }}><Text>{shared.n}</Text></View>",
        store.clone(),
    );
    let (l, _) = heard();
    assert!(rt.watch_shared(l).is_none());
    store.borrow_mut().set(&path("n"), num(5.0));
    assert!(rt.sync());
    assert_eq!(rt.get(&path("shared.n")), num(5.0));
}

fn runtime(src: &str, store: SharedHandle) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        store,
        Limits::default(),
    )
}

/// Given two copies that both set the same path before hearing each other, when each hears
/// the other's write, then both hold the write with the greater stamp: the second copy's,
/// whose replica number breaks the tie of equal counters.
#[test]
fn of_two_crossing_writes_the_greater_stamp_wins_on_both_copies() {
    let a = SyncedStore::handle(1);
    let b = SyncedStore::handle(2);
    a.borrow_mut().set(&path("title"), Value::str("from a"));
    b.borrow_mut().set(&path("title"), Value::str("from b"));
    pump(&[a.clone(), b.clone()]);
    assert_eq!(a.borrow().get(), b.borrow().get());
    assert_eq!(
        a.borrow().get().at_path(&path("title")),
        Value::str("from b")
    );
    // A copy that has heard a write stamps its next one past it, so a later edit wins.
    a.borrow_mut().set(&path("title"), Value::str("a again"));
    pump(&[a.clone(), b.clone()]);
    assert_eq!(
        b.borrow().get().at_path(&path("title")),
        Value::str("a again")
    );
}

/// Given a write under a path and a later write to the path itself, then the later one
/// replaces everything under it; a write under the path made after that sits on top of it,
/// in whichever order the writes arrive.
#[test]
fn a_write_to_a_path_replaces_older_writes_under_it() {
    let under = Write::set(path("form.name"), Value::str("Ada"), Stamp::new(1, 1));
    let whole = Write::set(
        path("form"),
        Value::map([("email".into(), Value::str("a@b.c"))].into()),
        Stamp::new(2, 2),
    );
    let after = Write::set(path("form.seats"), num(3.0), Stamp::new(3, 1));
    let orders = [
        [&under, &whole, &after],
        [&after, &whole, &under],
        [&whole, &under, &after],
        [&after, &under, &whole],
    ];
    let mut seen = Vec::new();
    for order in orders {
        let mut s = SyncedStore::new(9);
        for w in order {
            s.receive([w.clone()]);
        }
        assert_eq!(s.writes().len(), 2, "the hidden write is dropped");
        seen.push(s.get());
    }
    let want = Value::map(
        [
            ("email".into(), Value::str("a@b.c")),
            ("seats".into(), num(3.0)),
        ]
        .into(),
    );
    assert!(
        seen.iter().all(|v| v.at_path(&path("form")) == want),
        "{seen:?}"
    );
}

/// Given a store that heard some writes, when it hears them again, then nothing changes,
/// no listener hears of it and the version stays.
#[test]
fn a_write_heard_twice_changes_nothing() {
    let a = SyncedStore::handle(1);
    a.borrow_mut().set(&path("n"), num(1.0));
    let out = a.borrow_mut().take_outgoing();
    let mut b = SyncedStore::new(2);
    let (l, log) = heard();
    b.subscribe(l);
    assert!(b.receive(out.clone()));
    let v = b.version();
    assert!(!b.receive(out));
    assert_eq!(b.version(), v);
    assert_eq!(*log.borrow(), [Change::new(path("n"), v)]);
}

/// Given a value someone set, when another copy's runtime starts with a different starting
/// value for it, then the starting record only fills what is missing and never undoes it.
#[test]
fn the_starting_record_never_undoes_a_write() {
    let a = SyncedStore::handle(1);
    a.borrow_mut().set(&path("seats"), num(40.0));
    let b = SyncedStore::handle(2);
    pump(&[a.clone(), b.clone()]);
    let src = "<View version=\"0.1\" shared={{ seats: 25, price: 49 }}><Text>{shared.seats}</Text></View>";
    let rt = runtime(src, b.clone());
    rt.sync();
    pump(&[a.clone(), b.clone()]);
    for s in [&a, &b] {
        assert_eq!(s.borrow().get().at_path(&path("seats")), num(40.0));
        assert_eq!(s.borrow().get().at_path(&path("price")), num(49.0));
    }
}

/// A small fixed sequence of numbers, so the test needs no outside randomness.
struct Steps(u64);

impl Steps {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// Given three copies that each make writes to overlapping paths without hearing the
/// others, when the writes reach a fourth copy in many different orders, in batches or one
/// at a time, then the fourth copy always ends with the same value, and so do the three
/// once they hear each other.
#[test]
fn copies_that_hear_the_same_writes_in_any_order_converge() {
    let paths = ["a", "a.x", "a.y", "b", "b.x.z", "c"];
    let mut steps = Steps(7);
    let copies: Vec<_> = (1..=3).map(SyncedStore::handle).collect();
    let mut all = Vec::new();
    for round in 0..4 {
        for c in &copies {
            for _ in 0..3 {
                let p = paths[steps.next(paths.len() as u64) as usize];
                let v = num(steps.next(100) as f64);
                c.borrow_mut().set(&path(p), v);
            }
            all.extend(c.borrow_mut().take_outgoing());
        }
        // Halfway, the copies hear part of each other's writes, so later stamps move on.
        if round == 1 {
            for c in &copies {
                c.borrow_mut().receive(all.clone());
            }
        }
    }
    let mut first = None;
    for trial in 0..20 {
        let mut order = all.clone();
        for i in (1..order.len()).rev() {
            order.swap(i, steps.next(i as u64 + 1) as usize);
        }
        let mut s = SyncedStore::new(4);
        if trial % 2 == 0 {
            s.receive(order);
        } else {
            for w in order {
                s.receive([w]);
            }
        }
        let got = s.get();
        assert_eq!(
            *first.get_or_insert_with(|| got.clone()),
            got,
            "trial {trial}"
        );
    }
    for c in &copies {
        c.borrow_mut().receive(all.clone());
        assert_eq!(Some(c.borrow().get()), first);
    }
    // A copy that joins late gets the same value from the writes that still count.
    let mut late = SyncedStore::new(5);
    late.receive(copies[0].borrow().writes().to_vec());
    assert_eq!(Some(late.get()), first);
}

/// Given two runtimes of one view, each on its own copy of shared state, when both change
/// the same and different fields before hearing each other and the host carries the writes
/// across, then both read the same state, and the second runtime's listener heard of it.
#[test]
fn two_runtimes_on_linked_copies_converge_after_concurrent_edits() {
    let src = r#"<View version="0.1" shared={{ seats: 25, price: 49, note: "" }}><Text>{shared.seats}</Text></View>"#;
    let a = SyncedStore::handle(1);
    let b = SyncedStore::handle(2);
    let ra = runtime(src, a.clone());
    let rb = runtime(src, b.clone());
    let (l, log) = heard();
    rb.watch_shared(l).expect("a synced store tells");
    ra.set(&path("shared.seats"), num(30.0)).unwrap();
    ra.set(&path("shared.note"), Value::str("from a")).unwrap();
    rb.set(&path("shared.seats"), num(31.0)).unwrap();
    rb.set(&path("shared.price"), num(59.0)).unwrap();
    let before = log.borrow().len();
    pump(&[a.clone(), b.clone()]);
    assert!(log.borrow().len() > before, "b heard of a's writes");
    assert!(ra.sync() && rb.sync());
    for rt in [&ra, &rb] {
        assert_eq!(rt.get(&path("shared.note")), Value::str("from a"));
        assert_eq!(rt.get(&path("shared.price")), num(59.0));
    }
    assert_eq!(ra.get(&path("shared.seats")), rb.get(&path("shared.seats")));
    assert_eq!(ra.shared(), rb.shared());
}

/// Given a write from elsewhere whose clock is past `MAX_CLOCK`, then it is ignored, and the
/// copy's own next write still wins over what it heard before.
#[test]
fn a_write_with_a_runaway_clock_is_ignored() {
    let mut s = SyncedStore::new(1);
    let wild = Write::set(
        path("n"),
        num(9.0),
        Stamp::new(views_runtime::MAX_CLOCK + 1, 2),
    );
    assert!(!s.receive([wild]));
    s.receive([Write::set(path("n"), num(1.0), Stamp::new(5, 2))]);
    s.set(&path("n"), num(2.0));
    assert_eq!(s.get().at_path(&path("n")), num(2.0));
    assert_eq!(s.writes()[0].stamp, Stamp::new(6, 1));
}

/// Given a runtime on a store that tells, when it starts and fills the store with its
/// starting record, then it has seen that change itself: `sync` finds nothing new.
#[test]
fn a_runtime_has_seen_its_own_starting_record() {
    let rt = runtime(
        "<View version=\"0.1\" shared={{ n: 1 }}><Text>{shared.n}</Text></View>",
        SyncedStore::handle(1),
    );
    let _ = rt.get(&path("shared.n"));
    assert!(!rt.sync());
}
