// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Inputs. Stateful components keep their state entity per node instance; bound values flow
//! in on every render and user changes flow out through `write_bind`.

use ui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, SharedString, Styled, Window,
    base::ElementExt,
    component::{
        Disableable, Sizable,
        button::{Button, ButtonVariants},
        checkbox::Checkbox,
        input::{Input, InputContentType, InputEvent, InputState, Textarea, TextareaState},
        link::Link,
        searchable_list::SearchableVec,
        select::SelectState,
        switch::Switch,
        tab::{Tab, TabBar},
    },
    div,
};
use views_expr::Value;
use views_ir::{Node, NodeId};
use views_runtime::Frame;

mod choice;
mod code;
mod color;
mod combo;
mod date;
mod day;
mod month;
mod number;
mod pick;
mod tags;
mod time;

pub(crate) use choice::{options, same_choice};
pub use combo::ComboEntity;
pub(crate) use combo::Made;
pub use month::MonthPart;
pub(crate) use time::Clock;

use crate::{
    ViewPane,
    pane::{Held, Slot},
    style,
};

impl ViewPane {
    /// A link on its own. Plain text is the library's link; text with inline tags inside
    /// is a styled paragraph that is a link from end to end.
    fn link(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let plain = self
            .rt
            .runs(id, frame)
            .iter()
            .all(|r| r.style == Default::default());
        if !plain {
            let (t, body) = self.inline(id, frame, cx);
            self.note(id, frame, &t);
            return div().child(body).into_any_element();
        }
        let t = self.rt.text(id, frame);
        self.note(id, frame, &t);
        let f = frame.clone();
        Link::new(self.eid(id, frame))
            .child(t)
            .on_click(cx.listener(move |this, _, _, cx| this.follow(id, &f, cx)))
            .into_any_element()
    }
}

/// The containers that stack their children top to bottom and stretch them across.
const COLUMNS: &[&str] = &[
    "View",
    "Col",
    "Card",
    "Tab",
    "Section",
    "Form",
    "Sticky",
    "ScrollArea",
    "Dialog",
    "Popover",
];

impl ViewPane {
    /// The ancestor that draws the node's box: its parent, past `If`, `Else` and `For`, which
    /// draw nothing of their own.
    pub(crate) fn drawn_parent(&self, id: NodeId) -> Option<(NodeId, String)> {
        let doc = self.rt.doc();
        let mut p = doc.node(id)?.parent;
        while let Some(n) = p.and_then(|p| doc.node(p)) {
            if !matches!(n.tag.as_str(), "If" | "Else" | "For") {
                return Some((n.id, n.tag.clone()));
            }
            p = n.parent;
        }
        None
    }

    /// Whether a control of natural size holds itself to the start: the container that
    /// draws it stacks its children and stretches them across, and neither its `align` nor
    /// an `items-*` class (on a `View`, `Col`, `Card`, `Form` or `Sticky`) places them.
    pub(crate) fn holds_start(&self, id: NodeId) -> bool {
        let Some((p, tag)) = self.drawn_parent(id) else {
            return false;
        };
        // Only these containers apply their class to the box that stacks the children.
        let classed = matches!(tag.as_str(), "View" | "Col" | "Card" | "Form" | "Sticky");
        let placed = (tag == "Col" && self.rt.has(p, "align"))
            || (classed
                && self
                    .class(p)
                    .is_some_and(|c| c.split_whitespace().any(|w| w.starts_with("items-"))));
        COLUMNS.contains(&tag.as_str()) && !placed
    }

    /// `el`, the control of node `id`, held to the start where [`Self::holds_start`] says.
    pub(crate) fn natural(&self, id: NodeId, el: AnyElement) -> AnyElement {
        if self.holds_start(id) {
            div().self_start().child(el).into_any_element()
        } else {
            el
        }
    }
}

pub type SelectEntity = SelectState<SearchableVec<SharedString>>;

impl ViewPane {
    pub(crate) fn widget(
        &mut self,
        n: &Node,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = n.id;
        let class = self.class(id);
        self.in_form(id, frame);
        let el = match n.tag.as_str() {
            "Button" => self.button(id, frame, cx),
            "Link" => self.link(id, frame, cx),
            "TextField" | "TextArea" => self.text_input(id, frame, n.tag == "TextArea", window, cx),
            "NumberInput" => self.number_input(id, frame, window, cx),
            "Checkbox" | "Switch" => {
                let checked = self.rt.eval(id, "bind", frame).truthy();
                let label = self.s(id, "label", frame).unwrap_or_default();
                self.note(id, frame, &format!("{label}: {checked}"));
                let f = frame.clone();
                let on = cx.listener(move |this, v: &bool, _, cx| {
                    let _ = this.rt.write_bind(id, &f, Value::Bool(*v));
                    this.fire(id, "onChange", &f, Value::Bool(*v), cx);
                });
                let disabled = self.flag(id, "disabled", frame);
                let name = self.name(id, frame);
                if n.tag == "Checkbox" {
                    let mut e = Checkbox::new(self.eid(id, frame))
                        .checked(checked)
                        .label(label)
                        .disabled(disabled)
                        .on_click(on);
                    if let Some(name) = name {
                        e = e.accessibility_label(name);
                    }
                    e.into_any_element()
                } else {
                    let mut e = Switch::new(self.eid(id, frame))
                        .checked(checked)
                        .label(label)
                        .disabled(disabled)
                        .on_click(on);
                    if let Some(name) = name {
                        e = e.accessibility_label(name);
                    }
                    e.into_any_element()
                }
            }
            "Slider" => self.slider_el(id, frame, window, cx),
            "Select" if self.flag(id, "multiple", frame) => {
                self.combo_el(id, frame, false, window, cx)
            }
            "Select" => self.select_el(id, frame, window, cx),
            "Combobox" => self.combo_el(id, frame, true, window, cx),
            "SegmentedControl" => {
                let (labels, values) = options(&self.rt.eval(id, "options", frame));
                let cur = self.rt.eval(id, "bind", frame);
                // A value that is none of the options (null too) draws no segment chosen,
                // as a required control counts it as empty.
                let sel = values.iter().position(|v| choice::same_choice(v, &cur));
                // A disabled control draws every segment dimmed and takes no press or key.
                let disabled = self.flag(id, "disabled", frame);
                let f = frame.clone();
                let mut bar = TabBar::new(self.eid(id, frame)).segmented();
                if let Some(i) = sel {
                    bar = bar.selected_index(i);
                }
                let bar = bar
                    .children(
                        labels
                            .into_iter()
                            .map(|l| Tab::new().label(l).disabled(disabled)),
                    )
                    .on_click(cx.listener(move |this, ix: &usize, _, cx| {
                        let (_, values) = options(&this.rt.eval(id, "options", &f));
                        // A press on the segment already chosen changes nothing.
                        if !this.flag(id, "disabled", &f)
                            && let Some(v) = values.get(*ix).cloned()
                            && !choice::same_choice(&v, &this.rt.eval(id, "bind", &f))
                        {
                            let _ = this.rt.write_bind(id, &f, v.clone());
                            this.fire(id, "onChange", &f, v, cx);
                        }
                    }))
                    .into_any_element();
                self.named_group(id, frame, bar)
            }
            "DatePicker" => self.date_el(id, frame, window, cx),
            "TimePicker" => self.time_el(id, frame, window, cx),
            "MonthPicker" => self.month_el(id, frame, cx),
            "TagInput" => self.tags_el(id, frame, window, cx),
            "ColorPicker" => self.color_el(id, frame, cx),
            "CodeInput" => self.code_el(id, frame, window, cx),
            "RadioGroup" => self.radio_el(id, frame, cx),
            "Rating" => self.rating_el(id, frame, cx),
            _ => return self.display(n, frame, window, cx),
        };
        let field = matches!(
            n.tag.as_str(),
            "TextField"
                | "TextArea"
                | "NumberInput"
                | "Select"
                | "Combobox"
                | "DatePicker"
                | "TimePicker"
                | "MonthPicker"
                | "TagInput"
                | "Slider"
                | "RadioGroup"
        );
        // These keep their natural width but still take a label, help or error around them.
        let framed = field
            || matches!(
                n.tag.as_str(),
                "Checkbox" | "Switch" | "SegmentedControl" | "Rating" | "ColorPicker" | "CodeInput"
            );
        let el = if framed {
            self.framed(id, frame, el, cx)
        } else {
            el
        };
        // Fields fill the width of a column and share the width of a row; buttons and toggles
        // keep their natural size.
        // A width class on a field in a row wins over its share of the row.
        let in_row = self.drawn_parent(id).is_some_and(|p| p.1 == "Row");
        let sized = class
            .as_deref()
            .is_some_and(|c| c.split_whitespace().any(|w| w.starts_with("w-")));
        let wrap = match (field, in_row) {
            (true, true) if sized => div(),
            (true, true) => div().flex_1().min_w_0(),
            (true, false) => div().w_full(),
            (false, _) if self.holds_start(id) => div().self_start(),
            (false, _) => div(),
        };
        self.classed(wrap, class.as_deref(), cx)
            .child(el)
            .into_any_element()
    }

    fn button(&mut self, id: NodeId, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let (label, styled) = self.label_text(id, frame, cx);
        self.note(id, frame, &label);
        let f = frame.clone();
        // A submit button waits, busy, for the request its form's submit started.
        let pending = self.submit_pending(id, frame);
        let mut b = Button::new(self.eid(id, frame));
        // A label with style tags is drawn as the plain label is, on one line, and is
        // named by its plain text.
        b = match styled {
            Some(el) => b
                .child(
                    div()
                        .min_w_0()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(el),
                )
                .accessibility_label(label),
            None => b.label(label),
        };
        let mut b = b
            .loading(pending)
            .disabled(pending || self.flag(id, "disabled", frame));
        b = match self.s(id, "variant", frame).as_deref() {
            Some("primary") => b.primary(),
            Some("danger") => b.danger(),
            Some("ghost") => b.ghost(),
            Some("outline") => b.outline(),
            _ => b,
        };
        b = match self.s(id, "size", frame).as_deref() {
            Some("sm") => b.small(),
            Some("lg") => b.large(),
            _ => b,
        };
        if let Some(icon) = self.s(id, "icon", frame).and_then(|n| style::icon(&n)) {
            b = b.icon(icon);
        }
        if self.rt.has(id, views_runtime::ON_HOVER) {
            b = b.on_hover(self.on_hover(id, frame, cx));
        }
        // A press acts on the text selection, if any, and keeps it.
        b.keep_text_selection("keep")
            .on_click(cx.listener(move |this, _, _, cx| this.clicked(id, &f, cx)))
            .into_any_element()
    }

    fn text_input(
        &mut self,
        id: NodeId,
        frame: &Frame,
        multi: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.key(id, frame);
        // A field holds at most the text limit, whatever the state holds.
        let held = self.rt.eval(id, "bind", frame).to_text();
        let want = views_runtime::cut_text(&held, self.rt.max_text()).to_string();
        let placeholder = self.s(id, "placeholder", frame).unwrap_or_default();
        let disabled = self.flag(id, "disabled", frame);
        self.note(id, frame, &want);
        let rows = (self.num(id, "rows", frame))
            .filter(|n| !n.is_nan())
            .unwrap_or(3.0)
            .clamp(1.0, 20.0) as usize;
        let wanted = (placeholder.clone(), rows);
        if multi {
            if !self.held.contains_key(&key) {
                self.given.insert(key.clone(), wanted.clone());
                let w = want.clone();
                let state = cx.new(|cx| {
                    TextareaState::new(window, cx)
                        .rows(rows)
                        .placeholder(placeholder.clone())
                        .default_value(w)
                });
                let f = frame.clone();
                let sub =
                    cx.subscribe_in(&state, window, move |this, st, ev: &InputEvent, _, cx| {
                        let v = Value::str(st.read(cx).value());
                        match ev {
                            InputEvent::Change => this.text_changed(id, &f, v, cx),
                            InputEvent::PressEnter {
                                secondary: true, ..
                            } => this.submit(id, &f, v, cx),
                            InputEvent::Focus => this.focused(id, &f, true, v, cx),
                            InputEvent::Blur => this.focused(id, &f, false, v, cx),
                            _ => {}
                        }
                    });
                self.held.insert(
                    key.clone(),
                    Held {
                        slot: Slot::Area(state),
                        _subs: vec![sub],
                    },
                );
            }
            let Some(Held {
                slot: Slot::Area(state),
                ..
            }) = self.held.get(&key)
            else {
                return div().into_any_element();
            };
            let state = state.clone();
            if state.read(cx).value().as_ref() != want {
                state.update(cx, |s, cx| s.set_value(want.clone(), window, cx));
            }
            if self.given.get(&key) != Some(&wanted) {
                state.update(cx, |s, cx| {
                    s.set_placeholder(placeholder.clone(), window, cx);
                    s.set_rows(rows, cx);
                });
                self.given.insert(key.clone(), wanted);
            }
            let invalid = self.invalid(id, frame);
            self.menu_inside(&state, cx);
            let mut e = Textarea::new(&state).disabled(disabled).invalid(invalid);
            if let Some(name) = self.name(id, frame) {
                e = e.accessibility_label(name);
            }
            return e.into_any_element();
        }
        if !self.held.contains_key(&key) {
            self.given.insert(key.clone(), wanted.clone());
            let w = want.clone();
            let state = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(placeholder.clone())
                    .default_value(w)
            });
            let f = frame.clone();
            let sub = cx.subscribe_in(&state, window, move |this, st, ev: &InputEvent, _, cx| {
                let v = Value::str(st.read(cx).value());
                match ev {
                    InputEvent::Change => this.text_changed(id, &f, v, cx),
                    InputEvent::PressEnter { .. } => this.submit(id, &f, v, cx),
                    InputEvent::Focus => this.focused(id, &f, true, v, cx),
                    InputEvent::Blur => this.focused(id, &f, false, v, cx),
                }
            });
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Input(state),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Input(state),
            ..
        }) = self.held.get(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        if state.read(cx).value().as_ref() != want {
            state.update(cx, |s, cx| s.set_value(want.clone(), window, cx));
        }
        if self.given.get(&key) != Some(&wanted) {
            state.update(cx, |s, cx| {
                s.set_placeholder(placeholder.clone(), window, cx)
            });
            self.given.insert(key.clone(), wanted);
        }
        let invalid = self.invalid(id, frame);
        let kind = self.s(id, "type", frame);
        self.mask(
            &key,
            &state,
            kind.as_deref() == Some("password"),
            window,
            cx,
        );
        self.menu_inside(&state, cx);
        let mut e = Input::new(&state).disabled(disabled).invalid(invalid);
        if let Some(name) = self.name(id, frame) {
            e = e.accessibility_label(name);
        }
        match kind.as_deref() {
            Some("password") => e.mask_toggle().content_type(InputContentType::Password),
            Some("email") => e.content_type(InputContentType::EmailAddress),
            Some("search") => e.search(true),
            _ => e,
        }
        .into_any_element()
    }

    /// Hide what a password field holds, and show it again when the field stops being one.
    /// Only a change of `type` moves the mask, so the reader's own show/hide button holds.
    fn mask(
        &mut self,
        key: &crate::pane::StateKey,
        state: &ui::Entity<InputState>,
        password: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if password != self.masked.contains(key) {
            state.update(cx, |s, cx| s.set_masked(password, window, cx));
            if password {
                self.masked.insert(key.clone());
            } else {
                self.masked.remove(key);
            }
        }
    }

    /// Enter in a field: store what it holds, then run `onSubmit` with it, or submit the
    /// form around a field that has none.
    fn submit(&mut self, id: NodeId, f: &Frame, v: Value, cx: &mut Context<Self>) {
        if self.flag(id, "disabled", f) {
            return;
        }
        let v = self.rt.fit_text(v).0;
        if !self.rt.has(id, "onSubmit") {
            // A field without its own submits the form it stands in.
            if self.form_of.contains_key(&self.key(id, f)) {
                self.text_changed(id, f, v, cx);
                self.submit_form(id, f, cx);
            }
            return;
        }
        self.text_changed(id, f, v.clone(), cx);
        self.fire(id, "onSubmit", f, v, cx);
    }

    fn text_changed(&mut self, id: NodeId, f: &Frame, v: Value, cx: &mut Context<Self>) {
        // What is typed or pasted past the text limit is cut; the field then shows the cut.
        // `write_bind` cuts it again and reports the cut.
        let (fit, cut) = self.rt.fit_text(v.clone());
        if cut {
            cx.notify();
        }
        if self.rt.eval(id, "bind", f) != fit {
            self.visited(id, f, true);
            let _ = self.rt.write_bind(id, f, v);
            self.fire(id, "onChange", f, fit, cx);
        }
    }
}
