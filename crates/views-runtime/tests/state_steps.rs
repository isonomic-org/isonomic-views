// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Random numbers from the host's seed, the `saved` scope, undo and redo, watchers, and the
//! focus and scroll actions.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Effect, FixtureHost, Frame, Host, MAX_SAVED_BYTES, MAX_UNDO, MemoryStore, Runtime,
    Value,
};

fn rt_with(src: &str, host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn rt(src: &str) -> Runtime {
    rt_with(src, Rc::new(FixtureHost::default()))
}

fn nth(rt: &Runtime, tag: &str, n: usize) -> NodeId {
    (rt.doc().preorder().into_iter())
        .filter(|id| rt.doc().nodes[id].tag == tag)
        .nth(n)
        .unwrap()
}

fn press(rt: &Runtime, n: usize) -> Vec<Effect> {
    rt.dispatch(nth(rt, "Button", n), "onClick", &Frame::root(), Value::Null)
}

fn local(rt: &Runtime, path: &str) -> Value {
    rt.local().field(path)
}

fn num(v: Value) -> f64 {
    v.as_num().unwrap_or(f64::NAN)
}

// Random numbers

const DICE: &str = r#"<View local={{ roll: 0, deck: [1, 2, 3, 4, 5] }}>
  <Button onClick={set(local.roll, randomInt(1, 6))}>Roll</Button>
  <Button onClick={set(local.deck, shuffle(local.deck))}>Shuffle</Button>
  <Text>{random()}</Text>
</View>"#;

fn rolls(seed: u64) -> Vec<f64> {
    let rt = rt_with(DICE, Rc::new(FixtureHost::default().with_seed(seed)));
    (0..20)
        .map(|_| {
            press(&rt, 0);
            num(local(&rt, "roll"))
        })
        .collect()
}

#[test]
fn one_seed_gives_one_sequence() {
    let a = rolls(7);
    assert_eq!(a, rolls(7));
    assert_ne!(a, rolls(8));
    assert!(
        a.iter()
            .all(|r| (1.0..=6.0).contains(r) && r.fract() == 0.0)
    );
    // Twenty rolls of a fair die show more than one face.
    assert!(a.iter().any(|r| *r != a[0]));
}

#[test]
fn shuffle_keeps_the_items() {
    let rt = rt(DICE);
    press(&rt, 1);
    let Value::List(l) = local(&rt, "deck") else {
        panic!()
    };
    let mut got: Vec<f64> = l.iter().map(|v| num(v.clone())).collect();
    got.sort_by(f64::total_cmp);
    assert_eq!(got, vec![1.0, 2.0, 3.0, 4.0, 5.0]);
}

#[test]
fn a_shown_draw_is_an_error_not_a_flicker() {
    let rt = rt(DICE);
    let text = nth(&rt, "Text", 0);
    let shown = rt.eval(text, "children", &Frame::root());
    assert!(shown.is_null() || shown.as_num().is_none());
    // Drawing in a formula is reported, and stays the same frame after frame.
    let _ = rt.doc().nodes[&text]
        .children
        .iter()
        .map(|c| rt.eval(*c, "value", &Frame::root()));
    for c in rt.doc().nodes[&text].children.clone() {
        let a = rt.eval(c, "value", &Frame::root());
        assert_eq!(a, rt.eval(c, "value", &Frame::root()));
    }
    assert!(
        rt.diagnostics()
            .iter()
            .any(|d| d.message.contains("only works in an action"))
    );
}

#[test]
fn a_host_without_a_seed_draws_nothing() {
    let rt = rt_with(DICE, Rc::new(DenyAll));
    let out = press(&rt, 0);
    assert!(matches!(&out[..], [Effect::Error(m)] if m.contains("only works in an action")));
    assert_eq!(num(local(&rt, "roll")), 0.0);
}

// The saved scope

const NOTES: &str = r#"<View saved={{ theme: "light", count: 0 }}>
  <Button onClick={set(saved.count, saved.count + 1)}>More</Button>
  <Button onClick={reset(saved.count)}>Reset</Button>
  <Button onClick={set(saved.blob, local.big)}>Big</Button>
</View>"#;

#[test]
fn saved_starts_from_what_the_host_kept() {
    let host = Rc::new(
        FixtureHost::default()
            .with_time(1000.0, 0)
            .keeping(Value::from_json(&serde_json::json!({"count": 5}))),
    );
    let rt = rt_with(NOTES, host.clone());
    assert!(rt.keeps_saved());
    // What was kept wins; a field it lacks takes the view's start.
    assert_eq!(num(rt.saved().field("count")), 5.0);
    assert_eq!(rt.saved().field("theme"), Value::str("light"));
    press(&rt, 0);
    press(&rt, 0);
    assert_eq!(num(rt.saved().field("count")), 7.0);
    // Held until a second of the host's clock went by, then sent once.
    rt.tick();
    assert_eq!(host.saves.get(), 0);
    host.advance(1.0);
    rt.tick();
    assert_eq!(host.saves.get(), 1);
    let kept = host.kept.borrow().clone().unwrap();
    assert_eq!(num(kept.field("count")), 7.0);
    rt.tick();
    assert_eq!(host.saves.get(), 1);
    press(&rt, 1);
    assert_eq!(num(rt.saved().field("count")), 0.0);
    assert_eq!(rt.save_now(), Ok(()));
    assert_eq!(host.saves.get(), 2);
}

#[test]
fn a_refusing_host_makes_saved_like_local() {
    let rt = rt_with(NOTES, Rc::new(DenyAll));
    assert!(!rt.keeps_saved());
    press(&rt, 0);
    assert_eq!(num(rt.saved().field("count")), 1.0);
    rt.tick();
    assert_eq!(rt.save_now(), Ok(()));
}

/// A host that keeps `saved` but refuses the first save.
#[derive(Default)]
struct Flaky {
    tries: std::cell::Cell<u32>,
    kept: std::cell::RefCell<Option<Value>>,
}

impl Host for Flaky {
    fn saved(&self) -> Result<Value, views_runtime::HostError> {
        Ok(Value::empty_map())
    }

    fn save(&self, value: &Value) -> Result<(), views_runtime::HostError> {
        self.tries.set(self.tries.get() + 1);
        if self.tries.get() == 1 {
            return Err(views_runtime::HostError::Denied("busy".into()));
        }
        *self.kept.borrow_mut() = Some(value.clone());
        Ok(())
    }
}

#[test]
fn a_save_the_host_refused_is_tried_again() {
    let host = Rc::new(Flaky::default());
    let rt = rt_with(NOTES, host.clone());
    assert!(rt.keeps_saved());
    press(&rt, 0);
    assert!(rt.save_now().is_err());
    assert!(host.kept.borrow().is_none());
    assert_eq!(rt.save_now(), Ok(()));
    let kept = host.kept.borrow().clone().unwrap();
    assert_eq!(num(kept.field("count")), 1.0);
    // Nothing is left to save after that.
    assert_eq!(rt.save_now(), Ok(()));
    assert_eq!(host.tries.get(), 2);
}

#[test]
fn saved_is_capped() {
    let src = NOTES.replace(
        "<View saved",
        "<View local={{ big: map(range(400), i => repeat(\"x\", 200)) }} saved",
    );
    let host = Rc::new(FixtureHost::default().keeping(Value::empty_map()));
    let rt = rt_with(&src, host);
    let out = press(&rt, 2);
    assert!(
        matches!(&out[..], [Effect::Error(m)] if m.contains(&MAX_SAVED_BYTES.to_string())),
        "{out:?}"
    );
    assert!(rt.saved().field("blob").is_null());
}

#[test]
fn an_edit_adds_saved_fields_and_keeps_the_readers() {
    let host = Rc::new(FixtureHost::default().keeping(Value::empty_map()));
    let mut rt = rt_with(NOTES, host);
    press(&rt, 0);
    let next = NOTES.replace("count: 0 }", "count: 0, size: 12 }");
    rt.set_doc(rt.doc().reparse(&next, &Limits::default()).0);
    assert_eq!(num(rt.saved().field("count")), 1.0);
    assert_eq!(num(rt.saved().field("size")), 12.0);
}

// Undo and redo

const STEPS: &str = r#"<View local={{ n: 0, list: [] }}>
  <Button onClick={set(local.n, local.n + 1); append(local.list, local.n)}>Add</Button>
  <Button onClick={undo()}>Undo</Button>
  <Button onClick={redo()}>Redo</Button>
  <Button onClick={call("save"); set(local.n, 100)}>Save</Button>
  <Button onClick={set(shared.s, 1)}>Share</Button>
</View>"#;

#[test]
fn undo_takes_back_one_press_whole() {
    let rt = rt(STEPS);
    press(&rt, 0);
    press(&rt, 0);
    assert_eq!(num(local(&rt, "n")), 2.0);
    let out = press(&rt, 1);
    assert!(
        matches!(&out[..], [Effect::Undone { back: true, scopes }] if scopes == &["local"]),
        "{out:?}"
    );
    assert_eq!(num(local(&rt, "n")), 1.0);
    assert_eq!(local(&rt, "list").as_list().unwrap().len(), 1);
    press(&rt, 2);
    assert_eq!(num(local(&rt, "n")), 2.0);
    // Nothing more to redo; undo twice reaches the start.
    assert!(matches!(&press(&rt, 2)[..], [Effect::Undone { scopes, .. }] if scopes.is_empty()));
    rt.undo();
    rt.undo();
    assert_eq!(num(local(&rt, "n")), 0.0);
    assert_eq!(rt.can_undo(), (false, true));
}

#[test]
fn a_new_press_drops_what_could_be_redone() {
    let rt = rt(STEPS);
    press(&rt, 0);
    rt.undo();
    press(&rt, 0);
    assert_eq!(rt.can_undo(), (true, false));
}

#[test]
fn a_host_request_is_a_boundary() {
    let rt = rt_with(
        STEPS,
        Rc::new(FixtureHost::default().with_result("save", Value::Null)),
    );
    press(&rt, 0);
    press(&rt, 3);
    assert_eq!(num(local(&rt, "n")), 100.0);
    assert_eq!(rt.can_undo(), (false, false));
    assert!(rt.undo().is_empty());
    assert_eq!(num(local(&rt, "n")), 100.0);
}

#[test]
fn shared_state_is_not_undone() {
    let rt = rt(STEPS);
    press(&rt, 4);
    assert_eq!(rt.can_undo(), (false, false));
    rt.undo();
    assert_eq!(num(rt.shared().field("s")), 1.0);
}

#[test]
fn history_is_capped() {
    let rt = rt(STEPS);
    for _ in 0..MAX_UNDO + 20 {
        press(&rt, 0);
    }
    let mut n = 0;
    while !rt.undo().is_empty() {
        n += 1;
    }
    assert_eq!(n, MAX_UNDO);
    assert_eq!(num(local(&rt, "n")), 20.0);
}

#[test]
fn undo_after_an_edit_keeps_new_fields() {
    let mut rt = rt(STEPS);
    press(&rt, 0);
    let next = STEPS.replace("list: [] }", "list: [], mode: \"a\" }");
    rt.set_doc(rt.doc().reparse(&next, &Limits::default()).0);
    rt.undo();
    assert_eq!(num(local(&rt, "n")), 0.0);
    assert_eq!(local(&rt, "mode"), Value::str("a"));
}

// Watchers

const WATCHED: &str = r#"<View local={{ q: "", searches: 0, last: "" }}>
  <Watch value={local.q} onChange={set(local.searches, local.searches + 1); set(local.last, event)} />
  <Button onClick={set(local.q, "a")}>A</Button>
  <Button onClick={set(local.q, "b")}>B</Button>
</View>"#;

#[test]
fn a_watcher_runs_once_per_change() {
    let rt = rt(WATCHED);
    // The first look only notes the value.
    assert!(rt.tick().is_empty());
    press(&rt, 0);
    assert_eq!(num(local(&rt, "searches")), 1.0);
    assert_eq!(local(&rt, "last"), Value::str("a"));
    // The same value again, and a frame later, runs nothing.
    press(&rt, 0);
    rt.tick();
    assert_eq!(num(local(&rt, "searches")), 1.0);
    press(&rt, 1);
    assert_eq!(num(local(&rt, "searches")), 2.0);
}

#[test]
fn a_watcher_hears_changes_made_elsewhere() {
    let rt = rt(WATCHED);
    rt.tick();
    rt.set(&["local".into(), "q".into()], Value::str("z"))
        .unwrap();
    rt.tick();
    assert_eq!(local(&rt, "last"), Value::str("z"));
}

#[test]
fn watchers_that_chase_each_other_stop() {
    let src = r#"<View local={{ a: 0, b: 0 }}>
  <Watch value={local.a} onChange={set(local.b, local.b + 1)} />
  <Watch value={local.b} onChange={set(local.a, local.a + 1)} />
  <Button onClick={set(local.a, 1)}>Go</Button>
</View>"#;
    let rt = rt(src);
    rt.tick();
    press(&rt, 0);
    assert!(rt.diagnostics().iter().any(|d| d.code == "watch-loop"));
    assert!(num(local(&rt, "a")) < 20.0);
}

#[test]
fn a_watcher_that_sets_what_it_watches_settles() {
    let src = r#"<View local={{ n: 0 }}>
  <Watch value={local.n} onChange={set(local.n, min(local.n, 3))} />
  <Button onClick={set(local.n, 9)}>Go</Button>
</View>"#;
    let rt = rt(src);
    rt.tick();
    press(&rt, 0);
    assert_eq!(num(local(&rt, "n")), 3.0);
    assert!(!rt.diagnostics().iter().any(|d| d.code == "watch-loop"));
}

#[test]
fn a_hidden_or_streaming_watcher_runs_nothing() {
    let src = r#"<View local={{ on: false, q: 0, runs: 0 }}>
  <If when={local.on}><Watch value={local.q} onChange={set(local.runs, local.runs + 1)} /></If>
  <Button onClick={set(local.q, local.q + 1)}>Go</Button>
</View>"#;
    let rt = rt(src);
    rt.tick();
    press(&rt, 0);
    assert_eq!(num(local(&rt, "runs")), 0.0);
    // Every prefix of a watcher's source runs nothing on its first look.
    for cut in (0..WATCHED.len()).filter(|i| WATCHED.is_char_boundary(*i)) {
        let part = self::rt(&WATCHED[..cut]);
        assert!(part.tick().is_empty(), "at {cut}");
    }
}

#[test]
fn an_edited_formula_is_looked_at_afresh() {
    let mut rt = rt(WATCHED);
    rt.tick();
    let next = WATCHED.replace("value={local.q}", "value={local.searches}");
    rt.set_doc(rt.doc().reparse(&next, &Limits::default()).0);
    rt.tick();
    assert_eq!(num(local(&rt, "searches")), 0.0);
}

// Focus and scroll

const AIMED: &str = r#"<View onLoad={focus("name")}>
  <TextField key="name" label="Name" bind={local.name} />
  <Button onClick={focus("name")}>Edit</Button>
  <Button onClick={scrollTo("end")}>Down</Button>
  <Button onClick={focus("nowhere")}>Lost</Button>
  <Text key="end">The end</Text>
</View>"#;

#[test]
fn focus_and_scroll_name_their_element() {
    let rt = rt(AIMED);
    let field = nth(&rt, "TextField", 0);
    let text = nth(&rt, "Text", 0);
    assert!(
        matches!(&press(&rt, 0)[..], [Effect::Focus { key, node }] if key == "name" && *node == field)
    );
    assert!(matches!(&press(&rt, 1)[..], [Effect::Scroll { node, .. }] if *node == text));
    assert_eq!(rt.keyed("end"), Some(text));
}

#[test]
fn a_missing_key_warns() {
    let rt = rt(AIMED);
    assert!(matches!(&press(&rt, 2)[..], [Effect::Error(m)] if m.contains("nowhere")));
    assert!(rt.diagnostics().iter().any(|d| d.code == "action"));
}

#[test]
fn the_view_cannot_take_the_focus_by_itself() {
    let rt = rt(AIMED);
    let out = rt.load();
    assert!(
        matches!(&out[..], [Effect::Error(m)] if m.contains("reader")),
        "{out:?}"
    );
}
