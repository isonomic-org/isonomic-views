// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Form`: a `pattern` rule, a field's own words for a rule, the fields' values as the
//! submit's `event`, a form that waits for the request its submit started, and a reset of
//! fields bound to shared state.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Effect, FixtureHost, Frame, Host, MemoryStore, PATTERNS, Runtime, Value, pattern_holds,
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
    rt_with(src, Rc::new(DenyAll))
}

fn node(rt: &Runtime, tag: &str, nth: usize) -> NodeId {
    let mut ids: Vec<NodeId> = rt
        .doc()
        .nodes
        .values()
        .filter(|n| n.tag == tag)
        .map(|n| n.id)
        .collect();
    ids.sort();
    ids[nth]
}

fn local(rt: &Runtime, field: &str) -> Value {
    rt.get(&["local".into(), field.into()])
}

fn put(rt: &Runtime, field: &str, v: Value) {
    rt.set(&["local".into(), field.into()], v).expect("set");
}

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

/// The line the `nth` text field shows for the first rule it breaks, if any.
fn line(rt: &Runtime, nth: usize) -> Option<String> {
    rt.field_line(node(rt, "TextField", nth), &Frame::root())
}

#[test]
fn a_pattern_from_the_list_stops_a_submit_until_the_text_fits() {
    let rt = rt(&view(
        "s: \"12a\", sent: 0",
        "<Form onSubmit={set(local.sent, local.sent + 1)}><TextField bind={local.s} pattern=\"digits\" /></Form>",
    ));
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    rt.submit(form, &f);
    assert_eq!(local(&rt, "sent"), Value::Num(0.0));
    assert_eq!(line(&rt, 0).as_deref(), Some("Use digits only."));
    put(&rt, "s", Value::str("123"));
    rt.submit(form, &f);
    assert_eq!(local(&rt, "sent"), Value::Num(1.0));
    // An empty field that is not required breaks no pattern.
    put(&rt, "s", Value::str(""));
    assert_eq!(line(&rt, 0), None);
}

#[test]
fn each_pattern_takes_what_it_names_and_an_unknown_name_takes_anything() {
    let cases = [
        ("digits", "0042", "4 2"),
        ("letters", "Zoë", "Zoe1"),
        ("alphanumeric", "abc123", "abc-123"),
        ("slug", "my-page-2", "my--page"),
        ("phone", "+1 (555) 010-9999", "555-01"),
    ];
    for (name, good, bad) in cases {
        assert!(PATTERNS.contains(&name));
        assert!(pattern_holds(name, good), "{name} takes {good:?}");
        assert!(!pattern_holds(name, bad), "{name} refuses {bad:?}");
    }
    for bad in ["-a", "a-", "A", "a_b"] {
        assert!(!pattern_holds("slug", bad), "slug refuses {bad:?}");
    }
    assert!(pattern_holds("[0-9]+", "anything"));
    let rt = rt(&view(
        "s: \"x\"",
        "<Form><TextField bind={local.s} pattern=\"(a+)+$\" /></Form>",
    ));
    assert_eq!(line(&rt, 0), None);
}

/// Text that would make a backtracking expression slow (a long run that fails at its very
/// end) is read once like any other: each shape gives its answer.
#[test]
fn a_pattern_reads_long_text_once_to_its_end() {
    let run = "a".repeat(200_000);
    for name in PATTERNS {
        assert!(!pattern_holds(name, &format!("{run}!")), "{name}");
    }
    assert!(pattern_holds("letters", &run) && pattern_holds("slug", &run));
    assert!(!pattern_holds("phone", &"1".repeat(16)));
}

#[test]
fn a_field_says_a_rule_in_the_authors_own_words() {
    let rt = rt(&view(
        "s: \"\", n: 0",
        r#"<Form>
          <TextField bind={local.s} required minLength={3} pattern="letters"
            messages={{required: "Tell us your name.", pattern: "Letters, please.", minLength: "  "}} />
          <NumberInput bind={local.n} min={1} messages={{min: "Book at least " + 1 + " seat."}} />
        </Form>"#,
    ));
    assert_eq!(line(&rt, 0).as_deref(), Some("Tell us your name."));
    put(&rt, "s", Value::str("ab1"));
    assert_eq!(line(&rt, 0).as_deref(), Some("Letters, please."));
    // Blank words give the standard line.
    put(&rt, "s", Value::str("ab"));
    assert_eq!(line(&rt, 0).as_deref(), Some("Use at least 3 characters."));
    let seats = node(&rt, "NumberInput", 0);
    assert_eq!(
        rt.field_line(seats, &Frame::root()).as_deref(),
        Some("Book at least 1 seat.")
    );
    // The rule stays what it was: only the line changes.
    put(&rt, "s", Value::str(""));
    assert!(rt.field_missing(node(&rt, "TextField", 0), &Frame::root()));
}

#[test]
fn on_submit_gets_the_fields_values_as_one_event() {
    let body = r#"<Form onSubmit={set(local.got, event)}>
      <TextField bind={local.e} /><NumberInput bind={local.n} />
      <TextField bind={local.off} disabled />
      <For each={local.rows} as="row"><TextField bind={row.e} /></For>
    </Form>"#;
    let rt = rt(&view(
        "e: \"a@b.co\", n: 3, off: \"x\", rows: [{e: \"row\"}], got: null",
        body,
    ));
    rt.submit(node(&rt, "Form", 0), &Frame::root());
    let got = local(&rt, "got");
    assert_eq!(
        got.field("e"),
        Value::str("a@b.co"),
        "the first keeps a name"
    );
    assert_eq!(got.field("n"), Value::Num(3.0));
    assert_eq!(
        got.field("off"),
        Value::Null,
        "a disabled field is left out"
    );
    let Value::Map(m) = &got else {
        panic!("{got:?}")
    };
    assert_eq!(m.len(), 2);
}

#[test]
fn a_form_waits_for_the_request_its_submit_started() {
    let host = Rc::new(FixtureHost::default().with_later("save"));
    let rt = rt_with(
        &view(
            "s: \"x\", sent: 0, got: null",
            "<Form onSubmit={set(local.sent, local.sent + 1); set(local.got, event); call(\"save\", event)}><TextField bind={local.s} /></Form>",
        ),
        host.clone(),
    );
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert!(!rt.form_pending(form, &f));
    let effects = rt.submit(form, &f);
    let Some(Effect::Waiting { ticket, .. }) = effects.last().cloned() else {
        panic!("{effects:?}");
    };
    assert!(rt.form_pending(form, &f));
    assert!(
        rt.submit(form, &f).is_empty(),
        "no second submit while pending"
    );
    assert_eq!(local(&rt, "sent"), Value::Num(1.0));
    assert_eq!(local(&rt, "got").field("s"), Value::str("x"));
    assert_eq!(host.asked.borrow().len(), 1);
    rt.settle(ticket, Ok(Value::Null));
    assert!(!rt.form_pending(form, &f));
    rt.submit(form, &f);
    assert_eq!(local(&rt, "sent"), Value::Num(2.0));
}

#[test]
fn a_reset_puts_shared_fields_back_only_when_the_form_asks() {
    let src = |extra: &str| {
        format!(
            "<View version=\"0.1\" shared={{{{ title: \"T\" }}}} local={{{{ n: \"\" }}}}><Form{extra}><TextField bind={{shared.title}} /><TextField bind={{local.n}} /></Form></View>"
        )
    };
    let title = ["shared".to_string(), "title".to_string()];
    for (extra, after) in [("", "changed"), (" resetShared", "T")] {
        let rt = rt(&src(extra));
        rt.set(&title, Value::str("changed")).expect("set");
        put(&rt, "n", Value::str("x"));
        rt.reset(node(&rt, "Form", 0), &Frame::root());
        assert_eq!(rt.get(&title), Value::str(after), "{extra:?}");
        assert_eq!(local(&rt, "n"), Value::str(""));
    }
}
