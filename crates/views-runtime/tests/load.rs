// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `onLoad`: the actions a view runs by itself when it is first shown, and what they may do.

use std::rc::Rc;

use views_ir::{Doc, Limits};
use views_runtime::{Effect, FixtureHost, Frame, Host, MemoryStore, Runtime, Value};

fn rt(src: &str, host: Rc<dyn Host>) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        MemoryStore::handle(),
        Limits::default(),
    )
}

fn host() -> FixtureHost {
    FixtureHost::default()
        .with_result(
            "orders",
            Value::list(vec![Value::Num(1.0), Value::Num(2.0)]),
        )
        .with_result("save", Value::str("saved"))
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

fn refused(e: &Effect) -> bool {
    matches!(e, Effect::Host { ok: false, message: Some(m), .. } if m.contains("confirm"))
}

#[test]
fn the_actions_run_once_and_not_again_after_an_edit() {
    let src = |n: u32| {
        format!(
            r#"<View local={{{{ rows: null, n: 0 }}}} onLoad={{query("orders", local.rows); set(local.n, local.n + {n})}}><Text>Hi</Text></View>"#
        )
    };
    let mut rt = rt(&src(1), Rc::new(host()));
    assert!(!rt.loaded());
    assert_eq!(rt.load().len(), 2);
    assert!(rt.loaded());
    assert_eq!(local(&rt, "rows").as_list().map(<[Value]>::len), Some(2));
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
    assert!(rt.load().is_empty());
    rt.set_doc(Doc::parse(&src(5), &Limits::default()));
    assert!(rt.load().is_empty());
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
}

#[test]
fn nothing_runs_until_the_opening_tag_has_arrived() {
    let whole =
        r#"<View local={{ n: 0 }} onLoad={set(local.n, local.n + 1)}><Text>Hi</Text></View>"#;
    let open_ends = whole.find("><Text").expect("tag") + 1;
    let mut rt = rt("", Rc::new(host()));
    let mut ran = 0;
    for end in 0..=whole.len() {
        if !whole.is_char_boundary(end) {
            continue;
        }
        rt.set_doc(Doc::parse(&whole[..end], &Limits::default()));
        let effects = rt.load();
        if !effects.is_empty() {
            ran += 1;
            assert!(end > open_ends, "ran at {end}, before the tag ended");
            assert!(matches!(effects.as_slice(), [Effect::Set { .. }]));
        }
        if end <= open_ends {
            assert!(!rt.loaded(), "loaded at {end}");
        }
    }
    assert_eq!(ran, 1);
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
}

#[test]
fn a_view_without_the_prop_loads_and_stays_quiet() {
    let mut rt = rt(
        "<View local={{ n: 0 }}><Text>Hi</Text></View>",
        Rc::new(host()),
    );
    assert!(rt.load().is_empty());
    assert!(rt.loaded());
    let later = "<View local={{ n: 0 }} onLoad={set(local.n, 1)}><Text>Hi</Text></View>";
    rt.set_doc(Doc::parse(later, &Limits::default()));
    assert!(rt.load().is_empty());
    assert_eq!(local(&rt, "n"), Value::Num(0.0));
}

#[test]
fn a_view_may_not_call_or_open_by_itself() {
    let h = Rc::new(host());
    let rt = rt(
        r#"<View local={{ n: 0, out: null }} onLoad={open("orders:1"); set(local.n, 1); call("save", null, local.out); set(local.n, 2)}>
  <Button onClick={call("save", null, local.out); open("orders:2")}>Save</Button></View>"#,
        h.clone(),
    );
    let effects = rt.load();
    // The refused `open` lets the list go on, as a denied one does; the refused `call` ends it.
    assert_eq!(effects.len(), 3, "{effects:?}");
    assert!(refused(&effects[0]) && refused(&effects[2]), "{effects:?}");
    assert_eq!(local(&rt, "n"), Value::Num(1.0));
    assert_eq!(local(&rt, "out"), Value::Null);
    assert!(h.opened.borrow().is_empty());
    assert!(rt.diagnostics().iter().any(|d| d.code == "action"));
    // The same actions behind a press go to the host.
    let button = rt
        .doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "Button")
        .expect("button");
    let effects = rt.dispatch(button, "onClick", &Frame::root(), Value::Null);
    assert!(!effects.iter().any(refused), "{effects:?}");
    assert_eq!(local(&rt, "out"), Value::str("saved"));
    assert_eq!(h.opened.borrow().as_slice(), ["orders:2".to_string()]);
}

#[test]
fn what_follows_a_question_the_reader_agreed_to_is_theirs() {
    let src = r#"<View local={{ out: null }} onLoad={confirm("Save now?"); call("save", null, local.out)}><Text>Hi</Text></View>"#;
    let h = host();
    let rt = rt(src, Rc::new(h));
    assert!(matches!(rt.load().as_slice(), [Effect::Confirm(_)]));
    assert_eq!(local(&rt, "out"), Value::Null);
    let effects = rt.answer(true);
    assert!(!effects.iter().any(refused), "{effects:?}");
    assert_eq!(local(&rt, "out"), Value::str("saved"));
}

#[test]
fn the_rule_holds_across_an_answer_that_comes_later() {
    let src = r#"<View local={{ rows: null, out: null }} onLoad={query("orders", local.rows); call("save", null, local.out)}>
  <Button onClick={query("orders", local.rows); call("save", null, local.out)}>Again</Button></View>"#;
    let h = Rc::new(host().with_later("orders"));
    let rt = rt(src, h.clone());
    assert!(matches!(rt.load().as_slice(), [Effect::Waiting { .. }]));
    let ticket = h.asked.borrow()[0].0;
    let effects = rt.settle(ticket, Ok(Value::list(vec![Value::Num(1.0)])));
    assert!(effects.iter().any(refused), "{effects:?}");
    assert_eq!(local(&rt, "out"), Value::Null);
    // A press in between does not lend its standing to the list that loaded, nor lose its own.
    let button = rt
        .doc()
        .preorder()
        .into_iter()
        .find(|id| rt.doc().nodes[id].tag == "Button")
        .expect("button");
    rt.dispatch(button, "onClick", &Frame::root(), Value::Null);
    let ticket = h.asked.borrow()[1].0;
    let effects = rt.settle(ticket, Ok(Value::list(vec![])));
    assert!(!effects.iter().any(refused), "{effects:?}");
    assert_eq!(local(&rt, "out"), Value::str("saved"));
}
