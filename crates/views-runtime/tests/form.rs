// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Form`: what stops a submit, what a stopped form remembers, and what a reset puts back.

use std::rc::Rc;

use views_ir::{Doc, Limits, NodeId};
use views_runtime::{
    DenyAll, Frame, MAX_FORM_FIELDS, MemoryStore, Runtime, TOO_MANY_FIELDS_TEXT, Value,
};

#[test]
fn original_field_array_and_new_controls_are_supported() {
    let original: [&str; 17] = views_runtime::FORM_FIELDS;
    assert!(original.into_iter().all(views_runtime::is_form_field));
    let view = rt(r#"<View version="0.1"><Form><FileInput/><CheckboxGroup/><Text/></Form></View>"#);
    let fields = view.form_fields(node(&view, "Form", 0), &Frame::root());
    let ids: Vec<_> = fields.into_iter().map(|(id, _)| id).collect();
    assert_eq!(
        ids,
        [node(&view, "FileInput", 0), node(&view, "CheckboxGroup", 0)]
    );
}

fn rt(src: &str) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        Rc::new(DenyAll),
        MemoryStore::handle(),
        Limits::default(),
    )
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

const SRC: &str = r#"<View local={{ name: "", age: 30, plan: null, more: false, note: "", sent: 0, cleared: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)} onReset={set(local.cleared, local.cleared + 1)}>
  <TextField bind={local.name} required />
  <Card><NumberInput bind={local.age} error={local.age < 18 ? "Too young." : null} /></Card>
  <If when={local.more}><Select bind={local.plan} options={["a", "b"]} required /></If>
  <TextArea bind={local.note} required disabled />
  <Button type="submit">Send</Button>
</Form>
</View>"#;

#[test]
fn an_empty_required_field_stops_the_submit() {
    let rt = rt(SRC);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    let name = node(&rt, "TextField", 0);
    assert_eq!(rt.form_problems(form, &f), [name]);
    assert!(!rt.form_stopped(form, &f));
    assert!(rt.submit(form, &f).is_empty());
    assert!(rt.form_stopped(form, &f));
    assert!(rt.field_missing(name, &f));
    assert_eq!(local(&rt, "sent"), Value::Num(0.0));

    // Blanks do not count as a value.
    put(&rt, "name", Value::str("   "));
    assert!(rt.submit(form, &f).is_empty());
    put(&rt, "name", Value::str("Ada"));
    assert!(!rt.field_missing(name, &f));
    assert_eq!(rt.submit(form, &f).len(), 1);
    assert_eq!(local(&rt, "sent"), Value::Num(1.0));
    assert!(!rt.form_stopped(form, &f));
}

#[test]
fn an_error_stops_it_and_hidden_or_disabled_fields_do_not() {
    let rt = rt(SRC);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    put(&rt, "name", Value::str("Ada"));
    // The select is hidden, so it is no field of the form now; the text area is disabled,
    // so it stops nothing.
    assert_eq!(rt.form_fields(form, &f).len(), 3);
    assert!(rt.form_problems(form, &f).is_empty());

    put(&rt, "age", Value::Num(12.0));
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "NumberInput", 0)]);
    assert!(rt.submit(form, &f).is_empty());
    put(&rt, "age", Value::Num(40.0));

    put(&rt, "more", Value::Bool(true));
    assert_eq!(rt.form_fields(form, &f).len(), 4);
    assert_eq!(rt.form_problems(form, &f), [node(&rt, "Select", 0)]);
    put(&rt, "plan", Value::str("a"));
    assert_eq!(rt.submit(form, &f).len(), 1);
}

#[test]
fn a_reset_puts_local_fields_back_and_forgets_the_stop() {
    let rt = rt(SRC);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert!(rt.submit(form, &f).is_empty());
    put(&rt, "name", Value::str("Ada"));
    put(&rt, "age", Value::Num(12.0));
    put(&rt, "sent", Value::Num(7.0));
    assert_eq!(rt.reset(form, &f).len(), 1);
    assert_eq!(local(&rt, "name"), Value::str(""));
    assert_eq!(local(&rt, "age"), Value::Num(30.0));
    // State that no field of the form is bound to is left alone.
    assert_eq!(local(&rt, "sent"), Value::Num(7.0));
    assert_eq!(local(&rt, "cleared"), Value::Num(1.0));
    assert!(!rt.form_stopped(form, &f));
}

#[test]
fn each_row_of_a_list_is_checked_and_shared_state_is_not_reset() {
    let src = r#"<View local={{ rows: [{ n: "a" }, { n: "" }], ok: 0 }} shared={{ title: "" }}>
<Form onSubmit={set(local.ok, 1)}>
  <TextField bind={shared.title} />
  <For each={local.rows} as="row"><TextField bind={row.n} required /></For>
</Form></View>"#;
    let rt = rt(src);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    let fields = rt.form_fields(form, &f);
    assert_eq!(fields.len(), 3);
    assert!(!rt.field_missing(fields[1].0, &fields[1].1));
    assert!(rt.field_missing(fields[2].0, &fields[2].1));
    assert!(rt.submit(form, &f).is_empty());

    let row = ["local".into(), "rows".into(), "1".into(), "n".into()];
    rt.set(&row, Value::str("b")).expect("set");
    rt.set(&["shared".into(), "title".into()], Value::str("Kept"))
        .expect("set");
    assert_eq!(rt.submit(form, &f).len(), 1);
    rt.reset(form, &f);
    assert_eq!(rt.get(&row), Value::str(""));
    assert_eq!(
        rt.get(&["shared".into(), "title".into()]),
        Value::str("Kept")
    );
}

#[test]
fn two_forms_and_a_form_without_actions_keep_apart() {
    let src = r#"<View local={{ a: "", b: "x" }}>
<Form><TextField bind={local.a} required /></Form>
<Form><TextField bind={local.b} required /></Form></View>"#;
    let rt = rt(src);
    let f = Frame::root();
    let (one, two) = (node(&rt, "Form", 0), node(&rt, "Form", 1));
    assert!(rt.submit(one, &f).is_empty());
    assert!(rt.submit(two, &f).is_empty());
    assert!(rt.form_stopped(one, &f));
    assert!(!rt.form_stopped(two, &f));
    // A node that is no form has no fields and nothing to run.
    assert!(rt.form_fields(node(&rt, "TextField", 0), &f).is_empty());
}

#[test]
fn fields_in_every_tab_and_section_belong_to_the_form() {
    let rt = rt(r#"<View local={{ a: "x", b: "", c: "" }}>
<Form>
  <Tabs><Tab label="One"><TextField bind={local.a} required /></Tab>
  <Tab label="Two"><TextField bind={local.b} required /></Tab></Tabs>
  <Accordion><Section title="More"><TextArea bind={local.c} required /></Section></Accordion>
</Form>
</View>"#);
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    assert_eq!(rt.form_fields(form, &f).len(), 3);
    assert_eq!(
        rt.form_problems(form, &f),
        [node(&rt, "TextField", 1), node(&rt, "TextArea", 0)]
    );
}

#[test]
fn what_stands_in_a_dialog_a_popover_or_a_menu_is_not_the_forms() {
    let rt = rt(
        r#"<View local={{ a: "x", b: "", c: "", d: "", open: true, sent: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)}>
  <TextField bind={local.a} required />
  <Dialog bind={local.open} title="More"><TextField bind={local.b} required /></Dialog>
  <Popover label="Extra"><TextField bind={local.c} required /></Popover>
  <Dialog bind={local.open} title="Own"><Form><TextField bind={local.d} required /></Form></Dialog>
</Form>
</View>"#,
    );
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    // Only the field that stands in the form itself is checked: the open dialog's and the
    // popover's are left out, so they stop nothing.
    let fields: Vec<NodeId> = rt.form_fields(form, &f).into_iter().map(|x| x.0).collect();
    assert_eq!(fields, [node(&rt, "TextField", 0)]);
    assert_eq!(rt.submit(form, &f).len(), 1);
    assert!(!rt.form_stopped(form, &f));

    // A reset of the outer form leaves them alone too.
    put(&rt, "b", Value::str("kept"));
    put(&rt, "a", Value::str("changed"));
    rt.reset(form, &f);
    assert_eq!(local(&rt, "a"), Value::str("x"));
    assert_eq!(local(&rt, "b"), Value::str("kept"));

    // The form in the dialog is its own group.
    let inner = node(&rt, "Form", 1);
    assert_eq!(rt.form_problems(inner, &f), [node(&rt, "TextField", 3)]);
    assert!(rt.submit(inner, &f).is_empty());
    assert!(rt.form_stopped(inner, &f));
    assert!(!rt.form_stopped(form, &f));
}

#[test]
fn a_reset_leaves_rows_added_after_load_alone() {
    let rt = rt(
        r#"<View local={{ rows: [{ n: "a" }, { n: "b" }], extra: "" }}>
<Form>
  <For each={local.rows} as="row"><TextField bind={row.n} /><TextField bind={row.note} /></For>
  <TextField bind={local.undeclared} />
</Form></View>"#,
    );
    let (form, f) = (node(&rt, "Form", 0), Frame::root());
    let at = |row: &str, key: &str| -> Vec<String> {
        vec!["local".into(), "rows".into(), row.into(), key.into()]
    };
    // A third row is added, and every row is edited.
    let mut rows = match local(&rt, "rows") {
        Value::List(l) => l.to_vec(),
        other => panic!("{other:?}"),
    };
    rows.push(rows[0].clone());
    put(&rt, "rows", Value::list(rows));
    rt.set(&at("0", "n"), Value::str("edited")).expect("set");
    rt.set(&at("0", "note"), Value::str("a note")).expect("set");
    rt.set(&at("2", "n"), Value::str("new")).expect("set");
    rt.set(&at("2", "note"), Value::str("new note"))
        .expect("set");
    put(&rt, "undeclared", Value::str("typed"));
    assert_eq!(rt.form_fields(form, &f).len(), 7);

    rt.reset(form, &f);
    // Declared rows go back; a key the declared row lacks goes back to null.
    assert_eq!(rt.get(&at("0", "n")), Value::str("a"));
    assert_eq!(rt.get(&at("0", "note")), Value::Null);
    assert_eq!(rt.get(&at("1", "n")), Value::str("b"));
    // The row the view never declared keeps what it holds, and stays in the list.
    assert_eq!(rt.get(&at("2", "n")), Value::str("new"));
    assert_eq!(rt.get(&at("2", "note")), Value::str("new note"));
    // A field of plain state the view did not declare is emptied.
    assert_eq!(local(&rt, "undeclared"), Value::Null);
}

#[test]
fn a_form_with_too_many_fields_is_not_submitted_and_says_why() {
    let src = |rows: usize| {
        let list = vec![r#"{ a: "", b: "" }"#; rows].join(", ");
        format!(
            r#"<View local={{{{ rows: [{list}], sent: 0 }}}}>
<Form onSubmit={{set(local.sent, local.sent + 1)}}>
  <For each={{local.rows}} as="row"><TextField bind={{row.a}} /><TextField bind={{row.b}} /></For>
</Form></View>"#
        )
    };
    let f = Frame::root();

    // Exactly the limit goes through.
    let rt_at = rt(&src(MAX_FORM_FIELDS / 2));
    let form = node(&rt_at, "Form", 0);
    assert_eq!(rt_at.form_fields(form, &f).len(), MAX_FORM_FIELDS);
    assert_eq!(rt_at.submit(form, &f).len(), 1);
    assert_eq!(rt_at.form_note(form, &f), None);

    // One row more does not, though no field breaks a rule, and the form says why.
    let rt_over = rt(&src(MAX_FORM_FIELDS / 2 + 1));
    let form = node(&rt_over, "Form", 0);
    assert!(rt_over.form_fields(form, &f).len() > MAX_FORM_FIELDS);
    assert!(rt_over.form_problems(form, &f).is_empty());
    assert_eq!(rt_over.form_note(form, &f), None);
    assert!(rt_over.submit(form, &f).is_empty());
    assert!(rt_over.form_stopped(form, &f));
    assert_eq!(rt_over.form_note(form, &f), Some(TOO_MANY_FIELDS_TEXT));
    assert!(TOO_MANY_FIELDS_TEXT.contains("too many fields"));
    assert_eq!(local(&rt_over, "sent"), Value::Num(0.0));

    // A stop by a field gives no note; the fields speak for themselves.
    let stopped = rt(SRC);
    let form = node(&stopped, "Form", 0);
    assert!(stopped.submit(form, &f).is_empty());
    assert_eq!(stopped.form_note(form, &f), None);

    // A reset forgets the note with the stop.
    let form = node(&rt_over, "Form", 0);
    rt_over.reset(form, &f);
    assert!(!rt_over.form_stopped(form, &f));
    assert_eq!(rt_over.form_note(form, &f), None);
}

/// `form_stopped` is true for either stop, so the fields of a form with too many of them
/// show their own lines as well; only `form_note` tells the two stops apart.
#[test]
fn either_stop_counts_as_stopped_and_only_the_note_tells_them_apart() {
    let list = vec![r#"{ a: "" }"#; MAX_FORM_FIELDS].join(", ");
    let long = rt(&format!(
        r#"<View local={{{{ name: "", rows: [{list}] }}}}>
<Form>
  <TextField bind={{local.name}} required />
  <For each={{local.rows}} as="row"><TextField bind={{row.a}} /></For>
</Form></View>"#
    ));
    let f = Frame::root();
    let form = node(&long, "Form", 0);
    assert!(long.submit(form, &f).is_empty());
    assert!(long.form_stopped(form, &f));
    assert_eq!(long.form_note(form, &f), Some(TOO_MANY_FIELDS_TEXT));
    let name = long.form_fields(form, &f)[0].0;
    assert!(long.field_missing(name, &f), "the field still has its line");

    let short = rt(SRC);
    let form = node(&short, "Form", 0);
    assert!(short.submit(form, &f).is_empty());
    assert!(short.form_stopped(form, &f));
    assert_eq!(short.form_note(form, &f), None);
}

#[test]
fn a_list_of_choices_is_checked_and_reset_like_any_field() {
    let rt = rt(
        r#"<View local={{ tags: [], owners: ["ada"], city: null, sent: 0 }}>
<Form onSubmit={set(local.sent, local.sent + 1)}>
  <Select multiple bind={local.tags} options={["a", "b"]} required />
  <Combobox multiple bind={local.owners} options={["ada", "bo"]} required />
  <Combobox bind={local.city} options={["Oslo", "Rome"]} required />
</Form></View>"#,
    );
    let f = Frame::root();
    let form = node(&rt, "Form", 0);
    let (tags, owners, city) = (
        node(&rt, "Select", 0),
        node(&rt, "Combobox", 0),
        node(&rt, "Combobox", 1),
    );
    assert_eq!(rt.form_fields(form, &f).len(), 3);
    // An empty list and a null are both nothing; a list with one value is something.
    assert_eq!(rt.form_problems(form, &f), [tags, city]);
    assert!(rt.submit(form, &f).is_empty());
    assert!(rt.field_missing(tags, &f) && !rt.field_missing(owners, &f));

    put(&rt, "tags", Value::List(vec![Value::str("b")].into()));
    put(&rt, "city", Value::str("Rome"));
    put(&rt, "owners", Value::List(vec![].into()));
    assert_eq!(rt.form_problems(form, &f), [owners]);
    put(&rt, "owners", Value::List(vec![Value::str("bo")].into()));
    assert_eq!(rt.submit(form, &f).len(), 1);
    assert_eq!(local(&rt, "sent"), Value::Num(1.0));

    // A reset puts each list back to the one the view declared.
    rt.reset(form, &f);
    assert_eq!(local(&rt, "tags"), Value::List(vec![].into()));
    assert_eq!(
        local(&rt, "owners"),
        Value::List(vec![Value::str("ada")].into())
    );
    assert_eq!(local(&rt, "city"), Value::Null);
}
