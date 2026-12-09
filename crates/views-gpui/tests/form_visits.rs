// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Form` in a hidden window as the reader goes through it: a field changed and left says
//! what is wrong before any submit, a stopped submit puts the focus in the first wrong
//! field, a field says a rule in the view's own words, and a submit button waits for the
//! request its form's submit started.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;

fn view(local: &str, body: &str) -> String {
    format!("<View version=\"0.1\" local={{{{ {local} }}}}>{body}</View>")
}

const SIGNUP: &str = r#"<Form onSubmit={set(local.sent, local.sent + 1)}>
  <TextField bind={local.email} label="Email" type="email" required />
  <NumberInput bind={local.seats} label="Seats" min={1} max={10} />
  <TextArea bind={local.note} label="Note" maxLength={5} messages={{maxLength: "Keep it short."}} />
  <Button type="submit">Send</Button>
  <Button type="reset">Clear</Button>
</Form>"#;
const STATE: &str = "email: \"\", seats: 3, note: \"\", sent: 0";

/// Whether the text input or text area of the `nth` `tag` node has the focus.
fn focused(s: &mut Shown, tag: &str, nth: usize) -> bool {
    let (id, pane) = (s.node(tag, nth), s.pane.clone());
    s.window(move |window, cx| {
        let p = pane.read(cx);
        match (p.input(id), p.text_area(id)) {
            (Some(i), _) => ui::Focusable::focus_handle(i.read(cx), cx).is_focused(window),
            (None, Some(a)) => ui::Focusable::focus_handle(a.read(cx), cx).is_focused(window),
            _ => false,
        }
    })
}

/// The form drawn in an active window, where fields hear the focus come and go.
fn active(src: String) -> Shown {
    let mut s = Shown::of(src);
    s.window(|window, _| window.activate_window());
    s
}

/// Put the focus in the text or number input of the `nth` `tag` node through its focus
/// handle, as a press on it does, so that it hears the focus come and go.
fn enter(s: &mut Shown, tag: &str, nth: usize) {
    let (id, pane) = (s.node(tag, nth), s.pane.clone());
    s.window(move |window, cx| {
        let input = pane.read(cx).input(id).expect("input");
        ui::Focusable::focus_handle(input.read(cx), cx).focus(window, cx);
    });
}

/// Given the form, before any submit, when the reader types a wrong address and moves on,
/// then the address field says what is wrong; a field only visited says nothing, and a
/// reset takes the line away again.
fn a_rule_is_shown_when_its_field_is_left() {
    let mut s = active(view(STATE, SIGNUP));
    enter(&mut s, "TextField", 0);
    s.type_text("nope");
    assert_eq!(s.error("TextField", 0), None, "nothing while typing");
    enter(&mut s, "NumberInput", 0);
    assert_eq!(
        s.error("TextField", 0).as_deref(),
        Some("Enter an email address.")
    );
    // Visited and left unchanged: nothing yet.
    enter(&mut s, "TextField", 0);
    assert_eq!(s.error("NumberInput", 0), None);
    // The line follows the field as it is put right.
    s.write("TextField", 0, "a@b.co");
    assert_eq!(s.error("TextField", 0), None);
    s.write("TextField", 0, "nope");
    assert_eq!(
        s.error("TextField", 0).as_deref(),
        Some("Enter an email address.")
    );
    s.press_button(1);
    assert_eq!(s.error("TextField", 0), None, "a reset forgets the visit");
    // The focus stayed in the field through the reset: leaving it now says nothing.
    enter(&mut s, "NumberInput", 0);
    assert_eq!(
        s.error("TextField", 0),
        None,
        "left untouched after a reset"
    );
}

/// Given the form with the focus in the note, when it is submitted with the address empty,
/// then the focus is in the address field, the first that breaks a rule, and the note's
/// own words are its line.
fn a_stopped_submit_moves_the_focus_to_the_first_wrong_field() {
    let mut s = Shown::of(view(STATE, SIGNUP));
    s.focus("TextArea", 0);
    s.type_text("too long");
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(0.0));
    assert!(focused(&mut s, "TextField", 0), "the first wrong field");
    assert_eq!(s.error("TextArea", 0).as_deref(), Some("Keep it short."));
    // With the address right, the note is the first wrong field.
    s.write("TextField", 0, "a@b.co");
    s.press_button(0);
    assert!(focused(&mut s, "TextArea", 0));
}

/// Given a form whose `onSubmit` starts a call the host answers later, when it is
/// submitted, then the submit button is disabled and a second submit does nothing until
/// the answer comes.
fn the_submit_button_waits_for_a_pending_request() {
    let host = FixtureHost::default().with_later("save");
    let mut s = Shown::with(
        view(
            "s: \"x\", sent: 0",
            "<Form onSubmit={set(local.sent, local.sent + 1); call(\"save\", event)}><TextField bind={local.s} /><Button type=\"submit\">Save</Button></Form>",
        ),
        host,
    );
    assert_ne!(s.snap("Button", 0).disabled(), Some(true));
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(1.0));
    assert_eq!(s.snap("Button", 0).disabled(), Some(true));
    s.focus("TextField", 0);
    s.key("enter");
    assert_eq!(
        s.local("sent"),
        Value::Num(1.0),
        "Enter does not send again"
    );
    let ticket = s.read(|p, _| p.runtime().waiting()[0].0);
    s.update(|p, cx| {
        let effects = p.runtime().settle(ticket, Ok(Value::Null));
        cx.notify();
        effects
    });
    s.frames();
    assert_ne!(s.snap("Button", 0).disabled(), Some(true));
    s.press_button(0);
    assert_eq!(s.local("sent"), Value::Num(2.0));
}

fn main() {
    runner::run(
        "form_visits",
        &[
            (
                "a_rule_is_shown_when_its_field_is_left",
                a_rule_is_shown_when_its_field_is_left,
            ),
            (
                "a_stopped_submit_moves_the_focus_to_the_first_wrong_field",
                a_stopped_submit_moves_the_focus_to_the_first_wrong_field,
            ),
            (
                "the_submit_button_waits_for_a_pending_request",
                the_submit_button_waits_for_a_pending_request,
            ),
        ],
    );
}
