// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What an edit of the document does to state: new starting fields are added at any depth,
//! and every value already held is kept, null included.

use std::rc::Rc;

use views_ir::{Doc, Limits};
use views_runtime::{DenyAll, FixtureHost, Host, MemoryStore, Runtime, SharedHandle, Value};

fn rt_with(src: &str, host: Rc<dyn Host>, store: SharedHandle) -> Runtime {
    Runtime::new(
        Doc::parse(src, &Limits::default()),
        host,
        store,
        Limits::default(),
    )
}

fn rt(src: &str) -> Runtime {
    rt_with(src, Rc::new(DenyAll), MemoryStore::handle())
}

fn p(s: &str) -> Vec<String> {
    s.split('.').map(String::from).collect()
}

fn edit(rt: &mut Runtime, src: &str) {
    let (next, _) = rt.doc().reparse(src, &Limits::default());
    rt.set_doc(next);
}

const EDIT: &str = r#"<View local={{ open: false, sel: "a" }} shared={{ seats: 25 }}><Stat label={local.open} /></View>"#;

#[test]
fn an_edit_adds_new_fields_and_keeps_written_ones_in_both_scopes() {
    let mut r = rt(EDIT);
    r.set(&p("local.open"), Value::Bool(true)).unwrap();
    r.set(&p("shared.seats"), Value::Num(300.0)).unwrap();
    edit(
        &mut r,
        &EDIT
            .replace("sel: \"a\"", "sel: \"a\", note: \"hi\"")
            .replace("seats: 25", "seats: 25, price: 49"),
    );
    assert_eq!(r.get(&p("local.open")), Value::Bool(true));
    assert_eq!(r.get(&p("local.note")), Value::str("hi"));
    assert_eq!(r.get(&p("shared.seats")), Value::Num(300.0));
    assert_eq!(r.get(&p("shared.price")), Value::Num(49.0));
}

#[test]
fn a_field_the_reader_set_to_null_is_not_refilled_by_an_edit() {
    let mut r = rt(EDIT);
    r.set(&p("local.sel"), Value::Null).unwrap();
    r.set(&p("shared.seats"), Value::Null).unwrap();
    edit(
        &mut r,
        &EDIT
            .replace("sel: \"a\"", "sel: \"a\", m: 2")
            .replace("seats: 25", "seats: 25, price: 49"),
    );
    assert_eq!(r.get(&p("local.m")), Value::Num(2.0));
    assert!(r.get(&p("local.sel")).is_null(), "{:?}", r.local());
    assert!(r.get(&p("shared.seats")).is_null(), "{:?}", r.shared());
}

#[test]
fn an_edit_adds_a_new_field_inside_a_record() {
    let src = r#"<View local={{ form: { name: "", more: { a: 1 } } }}></View>"#;
    let mut r = rt(src);
    r.set(&p("local.form.name"), Value::str("Ann")).unwrap();
    edit(
        &mut r,
        &src.replace("name: \"\"", "name: \"\", email: \"@\"")
            .replace("a: 1", "a: 1, b: 2"),
    );
    assert_eq!(r.get(&p("local.form.name")), Value::str("Ann"));
    assert_eq!(r.get(&p("local.form.email")), Value::str("@"));
    assert_eq!(r.get(&p("local.form.more.a")), Value::Num(1.0));
    assert_eq!(r.get(&p("local.form.more.b")), Value::Num(2.0));
}

#[test]
fn an_edit_adds_a_new_shared_field_inside_a_record() {
    let src = "<View shared={{ form: { a: 1 } }}></View>";
    let store = MemoryStore::handle();
    let mut r = rt_with(src, Rc::new(DenyAll), store.clone());
    r.set(&p("shared.form.a"), Value::Num(5.0)).unwrap();
    edit(&mut r, &src.replace("a: 1", "a: 1, b: 2"));
    assert_eq!(r.get(&p("shared.form.a")), Value::Num(5.0));
    assert_eq!(r.get(&p("shared.form.b")), Value::Num(2.0));
    // Every viewer of the store sees the new field.
    let other = rt_with(src, Rc::new(DenyAll), store);
    assert_eq!(other.get(&p("shared.form.b")), Value::Num(2.0));
}

#[test]
fn a_held_value_of_another_kind_is_kept_and_not_merged_into() {
    let src = r#"<View local={{ form: { a: 1 } }}></View>"#;
    let mut r = rt(src);
    r.set(&p("local.form"), Value::str("plain")).unwrap();
    edit(&mut r, &src.replace("a: 1", "a: 1, b: 2"));
    assert_eq!(r.get(&p("local.form")), Value::str("plain"));
}

#[test]
fn a_changed_starting_value_does_not_overwrite_what_is_held() {
    let src = r#"<View local={{ tab: "a" }}></View>"#;
    let mut r = rt(src);
    edit(&mut r, &src.replace("\"a\"", "\"b\""));
    assert_eq!(r.get(&p("local.tab")), Value::str("a"));
}

#[test]
fn a_start_that_was_null_and_still_is_takes_the_new_starting_value() {
    let src = r#"<View local={{ x: null }} shared={{ y: null }}></View>"#;
    let mut r = rt(src);
    edit(
        &mut r,
        &src.replace("x: null", "x: 3").replace("y: null", "y: 4"),
    );
    assert_eq!(r.get(&p("local.x")), Value::Num(3.0));
    assert_eq!(r.get(&p("shared.y")), Value::Num(4.0));
}

#[test]
fn a_starting_value_that_read_missing_data_fills_in_on_the_next_edit() {
    let host = FixtureHost::default()
        .with_data("sales", Value::from_json(&serde_json::json!({"total": 12})));
    let src = r#"<View local={{ total: data.sales.total }}><Stat label={local.total} /></View>"#;
    let mut r = rt_with(src, Rc::new(host), MemoryStore::handle());
    edit(&mut r, &src.replace("<Stat", "<Stat value={1}"));
    edit(&mut r, &src.replace("}}>", ", more: 1 }}>"));
    assert_eq!(r.get(&p("local.total")), Value::Num(12.0));
}

#[test]
fn a_streamed_starting_record_keeps_writes_made_while_it_arrives() {
    let full =
        r#"<View local={{ n: 1, m: 2, form: { a: 1, b: 2 } }}><Stat label={local.n} /></View>"#;
    let cuts = [
        full.find("m:").unwrap(),
        full.find("b:").unwrap(),
        full.find("<Stat").unwrap(),
        full.len(),
    ];
    let mut r = rt(&full[..cuts[0]]);
    r.set(&p("local.n"), Value::Num(7.0)).unwrap();
    for c in &cuts[1..] {
        edit(&mut r, &full[..*c]);
    }
    assert_eq!(r.get(&p("local.n")), Value::Num(7.0));
    assert_eq!(r.get(&p("local.m")), Value::Num(2.0));
    assert_eq!(r.get(&p("local.form.b")), Value::Num(2.0));
}

#[test]
fn replacing_the_source_with_itself_changes_no_state() {
    let src = r#"<View local={{ open: false, n: 1 }} shared={{ seats: 25 }}><Stat label={local.n} /></View>"#;
    let store = MemoryStore::handle();
    let mut r = rt_with(src, Rc::new(DenyAll), store.clone());
    r.set(&p("local.open"), Value::Bool(true)).unwrap();
    r.set(&p("shared.seats"), Value::Num(30.0)).unwrap();
    let (local, shared, v) = (r.local(), r.shared(), store.borrow().version());
    edit(&mut r, src);
    assert_eq!(r.local(), local);
    assert_eq!(r.shared(), shared);
    assert_eq!(store.borrow().version(), v, "no write reaches the store");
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
fn random_edits_and_writes_keep_written_values_at_any_depth() {
    // Fields live at the top and inside one record; a write may store null.
    let mut fields: Vec<(String, f64)> = vec![("f0".into(), 0.0), ("r.g0".into(), 0.0)];
    let src = |f: &[(String, f64)]| {
        let top: Vec<String> = f
            .iter()
            .filter(|(k, _)| !k.contains('.'))
            .map(|(k, v)| format!("{k}: {v}"))
            .collect();
        let inner: Vec<String> = f
            .iter()
            .filter_map(|(k, v)| k.strip_prefix("r.").map(|k| format!("{k}: {v}")))
            .collect();
        format!(
            "<View local={{{{ {}, r: {{ {} }} }}}}></View>",
            top.join(", "),
            inner.join(", ")
        )
    };
    let mut r = rt(&src(&fields));
    let mut written: Vec<(String, Value)> = vec![];
    let mut g = Lcg(5);
    for round in 1..=100 {
        match g.next(3) {
            0 => {
                let k = fields[g.next(fields.len() as u64) as usize].0.clone();
                let v = if g.next(4) == 0 {
                    Value::Null
                } else {
                    Value::Num(1000.0 + round as f64)
                };
                r.set(&p(&format!("local.{k}")), v.clone()).unwrap();
                written.retain(|(w, _)| *w != k);
                written.push((k, v));
            }
            1 => {
                fields.push((format!("f{round}"), round as f64));
                edit(&mut r, &src(&fields));
            }
            _ => {
                fields.push((format!("r.g{round}"), round as f64));
                edit(&mut r, &src(&fields));
            }
        }
        for (k, start) in &fields {
            let want = written
                .iter()
                .find(|(w, _)| w == k)
                .map_or(Value::Num(*start), |(_, v)| v.clone());
            assert_eq!(r.get(&p(&format!("local.{k}"))), want, "round {round}, {k}");
        }
    }
}
