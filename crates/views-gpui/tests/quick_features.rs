// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! In a hidden window: read-only numbers and pickers, the empty state a table, a list, a
//! loop and a chart draw by themselves, a callout with blocks, actions and a close button, a
//! removable badge, a loading button and a trailing icon, and a button busy while the call
//! its press started waits.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{ElementId, Role};

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>\n{body}\n</View>")
}

/// The accessible names of the elements of `role` the last frame drew, sorted.
fn named(s: &mut Shown, role: Role) -> Vec<String> {
    let mut out: Vec<String> =
        s.cx.update_window(s.h, |_, window, _| {
            ui::base::test_support::snapshots(window)
                .into_iter()
                .filter(|e| e.role() == Some(role))
                .filter_map(|e| e.label().map(str::to_string))
                .collect()
        })
        .expect("window");
    out.sort();
    out
}

/// The element ID of part `part` of the `nth` `tag` node, as the pane names it.
fn part(s: &mut Shown, tag: &str, nth: usize, part: &str) -> ElementId {
    let ElementId::Name(name) = s.eid(tag, nth) else {
        panic!("a named element");
    };
    let rest = name.strip_prefix('v').expect("a node's element");
    ElementId::Name(format!("{part}{rest}").into())
}

fn click(s: &mut Shown, eid: ElementId) {
    s.window(move |window, cx| window.click(eid, cx));
}

/// Given read-only pickers and a read-only number, when drawn, then each shows its value as
/// text in a field the reader can reach, and typing or pressing changes nothing.
fn read_only_pickers_show_their_value_and_change_nothing() {
    let mut s = Shown::of(view(
        "c: \"b\", tags: [\"a\", \"c\"], d: \"2026-05-04\", t: \"09:30\", n: 42",
        r#"<Select label="Plan" bind={local.c} options={[{label: "Alpha", value: "a"}, {label: "Beta", value: "b"}]} readOnly />
<Combobox label="Tags" bind={local.tags} multiple options={["a", "b", "c"]} readOnly />
<DatePicker label="Day" bind={local.d} readOnly />
<TimePicker label="At" bind={local.t} readOnly />
<NumberInput label="Seats" bind={local.n} prefix="No. " readOnly />"#,
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(s.shown("Select", 0), "Beta");
    assert_eq!(s.shown("Combobox", 0), "a, c");
    assert_eq!(s.shown("DatePicker", 0), "2026-05-04");
    assert_eq!(s.shown("TimePicker", 0), "09:30");
    assert_eq!(s.snap("Select", 0).role(), Some(Role::ComboBox));
    assert_eq!(s.snap("Select", 0).label(), Some("Plan"));
    s.press("Select", 0);
    assert_eq!(s.local("c"), Value::str("b"));
    s.focus("NumberInput", 0);
    s.type_text("7");
    s.key("up");
    assert_eq!(s.local("n"), Value::Num(42.0));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

/// Given a table, a list, a loop and a chart with no data, when drawn, then each shows the
/// empty state, a status named by what it says.
fn data_views_with_nothing_draw_the_empty_state() {
    let mut s = Shown::of(view(
        "rows: [], q: \"zz\"",
        r#"<Table rows={local.rows}><Column key="name" label="Name" /></Table>
<Table rows={[{name: "Ada"}]} filter={local.q}><Column key="name" label="Name" /></Table>
<List items={[]} empty="Nothing yet" />
<For each={local.rows} empty="No tasks"><Text>{item}</Text></For>
<Chart type="bar" data={[]} x="m" y="v" />"#,
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(
        named(&mut s, Role::Status),
        [
            "No data",
            "No rows match.",
            "No rows.",
            "No tasks",
            "Nothing yet"
        ]
    );
    // Rows that come in take the empty state's place.
    s.set("local.rows", Value::list(vec![Value::str("one")]));
    assert_eq!(
        named(&mut s, Role::Status),
        ["No data", "No rows match.", "Nothing yet"]
    );
}

/// Given a callout with blocks, an action and a close button, when the action and then the
/// close button are pressed, then the action runs and the callout goes, with its state false.
fn a_callout_holds_blocks_and_actions_and_can_be_dismissed() {
    let mut s = Shown::of(view(
        "tip: true, n: 0, gone: 0",
        r#"<Callout tone="info" title="Tip" bind={local.tip} onDismiss={set(local.gone, 1)}>
  <Text>First block</Text>
  <Callout tone="warning">Nested <Strong>inline</Strong> text.</Callout>
  <Button onClick={set(local.n, 1)}>Do it</Button>
</Callout>
<Callout tone="danger">Payment failed.</Callout>"#,
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(s.shown("Callout", 1), "Nested inline text.");
    assert_eq!(s.snap("Callout", 0).role(), Some(Role::Note));
    assert_eq!(s.snap("Callout", 2).role(), Some(Role::Alert));
    s.press("Button", 0);
    assert_eq!(s.local("n"), Value::Num(1.0));
    let close = part(&mut s, "Callout", 0, "dismiss");
    click(&mut s, close);
    assert_eq!(s.local("tip"), Value::Bool(false));
    assert_eq!(s.local("gone"), Value::Num(1.0));
    assert!(!s.is_drawn("Callout", 0));
    assert!(!s.is_drawn("Text", 0));
}

/// Given a removable outlined badge with a dot and one with an icon, when the close button
/// is pressed, then onRemove runs with the badge's text.
fn a_removable_badge_runs_on_remove_with_its_text() {
    let mut s = Shown::of(view(
        "log: []",
        r#"<Row><Badge tone="success" variant="outline" dot onRemove={append(local.log, event)}>Paid</Badge>
<Badge icon="star">Starred</Badge></Row>"#,
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    assert_eq!(s.shown("Badge", 0), "Paid");
    let remove = part(&mut s, "Badge", 0, "remove");
    click(&mut s, remove);
    assert_eq!(s.local("log"), list(&["Paid"]));
}

/// Given a loading button and one with a trailing icon, when pressed, then the loading one
/// does nothing and the other runs its actions.
fn a_loading_button_takes_no_press() {
    let mut s = Shown::of(view(
        "n: 0, busy: true",
        r#"<Button loading={local.busy} onClick={increment(local.n)}>Save</Button>
<Button trailingIcon="chevron-right" onClick={increment(local.n, 10)}>Next</Button>"#,
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    s.press("Button", 0);
    assert_eq!(s.local("n"), Value::Num(0.0));
    s.press("Button", 1);
    assert_eq!(s.local("n"), Value::Num(10.0));
    s.set("local.busy", Value::Bool(false));
    s.press("Button", 0);
    assert_eq!(s.local("n"), Value::Num(11.0));
}

/// Given a button whose call the host answers later, when pressed twice, then it is busy and
/// the second press starts nothing; once answered, onSuccess runs and it takes presses.
fn a_button_waits_for_its_call() {
    let host = FixtureHost::default()
        .with_result("save", Value::Null)
        .with_later("save");
    let mut s = Shown::with(
        view(
            "n: 0, done: 0",
            r#"<Button onClick={increment(local.n); call("save")} onSuccess={increment(local.done)}>Save</Button>"#,
        ),
        host,
    );
    s.press("Button", 0);
    s.press("Button", 0);
    assert_eq!(s.local("n"), Value::Num(1.0));
    let waiting = s.read(|p, _| p.runtime().waiting());
    let [(ticket, _)] = waiting.as_slice() else {
        panic!("{waiting:?}");
    };
    let ticket = *ticket;
    s.update(|p, cx| p.settle(ticket, Ok(Value::Null), cx));
    s.frames();
    assert_eq!(s.local("done"), Value::Num(1.0));
    s.press("Button", 0);
    assert_eq!(s.local("n"), Value::Num(2.0));
}

fn main() {
    runner::run(
        "quick_features",
        &[
            (
                "read_only_pickers_show_their_value_and_change_nothing",
                read_only_pickers_show_their_value_and_change_nothing,
            ),
            (
                "data_views_with_nothing_draw_the_empty_state",
                data_views_with_nothing_draw_the_empty_state,
            ),
            (
                "a_callout_holds_blocks_and_actions_and_can_be_dismissed",
                a_callout_holds_blocks_and_actions_and_can_be_dismissed,
            ),
            (
                "a_removable_badge_runs_on_remove_with_its_text",
                a_removable_badge_runs_on_remove_with_its_text,
            ),
            (
                "a_loading_button_takes_no_press",
                a_loading_button_takes_no_press,
            ),
            ("a_button_waits_for_its_call", a_button_waits_for_its_call),
        ],
    );
}
