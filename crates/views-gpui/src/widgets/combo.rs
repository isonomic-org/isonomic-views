// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! A `Select` that takes several values, and `Combobox`. Both are the library's dropdown
//! whose options carry a tick; the combobox has a search box above them. The bound value is
//! one value, or with `multiple` the list of chosen values in the order they were chosen.

use std::rc::Rc;
use ui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Styled, Window,
    component::{
        IndexPath,
        combobox::{Combobox, ComboboxEvent, ComboboxState},
        label::Label,
        searchable_list::{SearchableVec, SelectOption},
    },
    div,
};

use views_expr::Value;
use views_ir::NodeId;
use views_runtime::Frame;

use super::options;
use crate::{
    ViewPane,
    pane::{Held, Slot},
    style,
};

/// The options of a dropdown: each knows its place in `options`.
type Items = SearchableVec<SelectOption<usize>>;

/// The state of a `Select multiple` or a `Combobox`.
pub type ComboEntity = ComboboxState<Items>;

/// What a dropdown was built from. It is built again when one of these changes.
#[derive(Clone, PartialEq)]
pub(crate) struct Made {
    labels: Vec<String>,
    values: Vec<Value>,
    multiple: bool,
    searchable: bool,
}

impl Made {
    /// The options as the dropdown lists them.
    fn items(&self) -> Vec<SelectOption<usize>> {
        self.labels
            .iter()
            .enumerate()
            .map(|(i, l)| SelectOption::new(i, l.clone()))
            .collect()
    }
}

/// The row of a contained single choice that takes the choice away.
const CLEAR: &str = "No choice";

/// What the trigger says while nothing is chosen and the view gave no placeholder.
const NO_CHOICE: &str = "Please select";

/// Whether a stored value is this option. Text and numbers that read alike are the same,
/// as in a `Select`; nothing stored is no option.
fn same(option: &Value, stored: &Value) -> bool {
    option == stored || (!stored.is_null() && option.to_text() == stored.to_text())
}

/// The values a bound value holds: the items of a list, nothing for null, else itself.
fn held(cur: &Value) -> Vec<Value> {
    match cur {
        Value::Null => Vec::new(),
        Value::List(l) => l.to_vec(),
        one => vec![one.clone()],
    }
}

/// The places in `values` of what `cur` holds, in the order `cur` holds them.
fn chosen(values: &[Value], cur: &Value, multiple: bool) -> Vec<usize> {
    let mut out = Vec::new();
    for v in held(cur) {
        if let Some(i) = values.iter().position(|o| same(o, &v))
            && !out.contains(&i)
        {
            out.push(i);
        }
        if !multiple {
            break;
        }
    }
    out
}

/// The list to store after the reader's change: what was held keeps its order, without
/// the options that were cleared; newly ticked options follow. A held value that is not
/// among the options stays.
fn after(values: &[Value], cur: &Value, picked: &[usize]) -> Value {
    let picked: Vec<&Value> = picked.iter().filter_map(|i| values.get(*i)).collect();
    let mut out: Vec<Value> = Vec::new();
    for v in held(cur) {
        let kept = picked.iter().any(|p| same(p, &v)) || !values.iter().any(|o| same(o, &v));
        if kept && !out.contains(&v) {
            out.push(v);
        }
    }
    for p in picked {
        if !out.iter().any(|o| same(p, o)) {
            out.push(p.clone());
        }
    }
    Value::list(out)
}

impl ViewPane {
    pub(super) fn combo_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        searchable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.contained() {
            return self.contained_combo(id, frame, searchable, window, cx);
        }
        let key = self.key(id, frame);
        let (labels, values) = options(&self.rt.eval(id, "options", frame));
        let multiple = self.flag(id, "multiple", frame);
        let want = chosen(&values, &self.rt.eval(id, "bind", frame), multiple);
        self.note(
            id,
            frame,
            &want
                .iter()
                .filter_map(|i| labels.get(*i).cloned())
                .collect::<Vec<_>>()
                .join(", "),
        );
        let made = Made {
            labels,
            values,
            multiple,
            searchable,
        };
        // New options go into the dropdown that is there, so a list that is open stays
        // open; a dropdown of another kind is built again.
        let mut stale = true;
        if let Some(Held {
            slot: Slot::Combo(state, was),
            ..
        }) = self.held.get_mut(&key)
            && (was.multiple, was.searchable) == (multiple, searchable)
        {
            stale = false;
            if *was != made {
                *was = made.clone();
                let items = SearchableVec::new(made.items());
                state.update(cx, |s, cx| {
                    s.set_items(items, window, cx);
                    s.set_selected_values(&want, window, cx);
                });
            }
        }
        if stale {
            let items = made.items();
            let picked = want.iter().map(|i| IndexPath::new(*i)).collect();
            let state = cx.new(|cx| {
                ComboboxState::new(SearchableVec::new(items), picked, window, cx)
                    .multiple(multiple)
                    .searchable(searchable)
            });
            let f = frame.clone();
            let sub = cx.subscribe_in(
                &state,
                window,
                move |this, _, ev: &ComboboxEvent<Items>, _, cx| {
                    // A change is every tick; closing the list changes nothing more.
                    if let ComboboxEvent::Change(picked) = ev {
                        this.combo_changed(id, &f, picked, cx);
                    }
                },
            );
            self.held.insert(
                key.clone(),
                Held {
                    slot: Slot::Combo(state, made),
                    _subs: vec![sub],
                },
            );
        }
        let Some(Held {
            slot: Slot::Combo(state, _),
            ..
        }) = self.held.get(&key)
        else {
            return div().into_any_element();
        };
        let state = state.clone();
        // What the state holds is shown, also after a write the host refused.
        let (mut have, mut sorted) = (state.read(cx).selected_values(), want.clone());
        have.sort_unstable();
        sorted.sort_unstable();
        if have != sorted {
            state.update(cx, |s, cx| s.set_selected_values(&want, window, cx));
        }
        let mut e = Combobox::new(&state).disabled(self.flag(id, "disabled", frame));
        // Always named: without a placeholder the trigger would show nothing to press.
        e = e.placeholder(
            self.s(id, "placeholder", frame)
                .unwrap_or_else(|| NO_CHOICE.to_string()),
        );
        if let Some(label) = self.name(id, frame) {
            e = e.accessibility_label(label);
        }
        if let Some(none) = self.s(id, "empty", frame).filter(|_| searchable) {
            let muted = style::tokens(cx).muted_foreground;
            // A label, so the text is read out as well as seen.
            e = e.empty(move |_, _| {
                div()
                    .p_3()
                    .child(Label::new(none.clone()).text_sm().text_color(muted))
            });
        }
        // The library's combobox has no invalid look of its own: the ring goes around it.
        self.ringed_opener(id, frame, e.into_any_element(), cx)
    }

    /// A `Combobox` or a multiple `Select` in a contained pane: a button that opens the
    /// options in the pane's own layer, the combobox's under its search field. A multiple one
    /// stays open while options are ticked.
    fn contained_combo(
        &mut self,
        id: NodeId,
        frame: &Frame,
        searchable: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use crate::contain_parts::Row;
        let key = self.key(id, frame);
        let (labels, values) = options(&self.rt.eval(id, "options", frame));
        let multiple = self.flag(id, "multiple", frame);
        let want = chosen(&values, &self.rt.eval(id, "bind", frame), multiple);
        let shown = want
            .iter()
            .filter_map(|i| labels.get(*i).cloned())
            .collect::<Vec<_>>()
            .join(", ");
        self.note(id, frame, &shown);
        let label = if shown.is_empty() {
            self.s(id, "placeholder", frame)
                .unwrap_or_else(|| NO_CHOICE.to_string())
        } else {
            shown
        };
        let disabled = self.flag(id, "disabled", frame);
        let k = key.clone();
        let mut opener = ui::component::button::Button::new(self.eid(id, frame))
            .outline()
            .w_full()
            .label(label)
            .dropdown_caret(true)
            .on_click(cx.listener(move |this, _, w, cx| this.list_toggle(&k, w, cx)));
        opener = ui::component::Disableable::disabled(opener, disabled);
        if let Some(name) = self.name(id, frame) {
            opener = opener.accessibility_label(name);
        }
        let opener = self.ringed_opener(id, frame, opener.into_any_element(), cx);
        let el = self.anchored(key.clone(), opener);
        if disabled || self.contain.list.as_ref() != Some(&key) {
            return el;
        }
        let (f, required) = (frame.clone(), self.flag(id, "required", frame));
        let (field, query) = match searchable {
            true => {
                let (field, query) = self.list_search(&key, window, cx);
                (Some(field), query)
            }
            false => (None, String::new()),
        };
        let mut rows: Vec<Row> = Vec::new();
        // A single choice that need not be given can be taken away again; a search lists
        // options alone.
        if !multiple && !required && !want.is_empty() && query.trim().is_empty() {
            rows.push(Row {
                label: CLEAR.to_string(),
                act: Some(Rc::new(
                    move |this: &mut ViewPane, cx: &mut Context<ViewPane>| {
                        this.combo_changed(id, &f, &[], cx)
                    },
                )),
                ..Row::default()
            });
        }
        let left = labels
            .into_iter()
            .enumerate()
            .filter(|(_, l)| crate::contain_search::matches(l, &query));
        rows.extend(left.map(|(n, label)| {
            let (f, want) = (frame.clone(), want.clone());
            let on = want.contains(&n);
            Row {
                label,
                checked: on,
                stay: multiple,
                act: Some(Rc::new(
                    move |this: &mut ViewPane, cx: &mut Context<ViewPane>| {
                        let picked: Vec<usize> = if !multiple {
                            vec![n]
                        } else if on {
                            want.iter().copied().filter(|i| *i != n).collect()
                        } else {
                            want.iter().copied().chain([n]).collect()
                        };
                        this.combo_changed(id, &f, &picked, cx);
                    },
                )),
                ..Row::default()
            }
        }));
        let head = field.map(|field| {
            let none = rows
                .is_empty()
                .then(|| self.s(id, "empty", frame))
                .flatten();
            self.search_head(&field, none, cx)
        });
        self.list_popup(&key, (ui::Role::ListBox, head), rows, false, cx);
        el
    }

    /// The reader ticked or cleared an option: `picked` are the places of the ticked ones.
    fn combo_changed(&mut self, id: NodeId, f: &Frame, picked: &[usize], cx: &mut Context<Self>) {
        let (_, values) = options(&self.rt.eval(id, "options", f));
        let cur = self.rt.eval(id, "bind", f);
        let v = if self.flag(id, "multiple", f) {
            after(&values, &cur, picked)
        } else {
            picked
                .first()
                .and_then(|i| values.get(*i))
                .cloned()
                .unwrap_or_default()
        };
        if cur != v {
            let _ = self.rt.write_bind(id, f, v.clone());
            self.fire(id, "onChange", f, v, cx);
        }
        cx.notify();
    }
}
