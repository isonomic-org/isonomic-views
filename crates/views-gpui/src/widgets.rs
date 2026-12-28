// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Inputs. Stateful components keep their state entity per node instance; bound values flow
//! in on every render and user changes flow out through `write_bind`.

use ui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window,
    base::ElementExt,
    component::{
        Disableable,
        button::Button,
        checkbox::Checkbox,
        link::Link,
        searchable_list::SearchableVec,
        select::SelectState,
        switch::Switch,
        tab::{Tab, TabBar},
        v_flex,
    },
    div,
};
use views_expr::Value;
use views_ir::{Node, NodeId};
use views_runtime::Frame;

mod checks;
mod choice;
mod code;
mod color;
mod combo;
mod date;
mod day;
mod file;
mod fixed;
mod month;
mod number;
mod pick;
mod slide;
mod tags;
mod text;
mod time;

pub(crate) use choice::{options, same_choice};
pub use combo::ComboEntity;
pub(crate) use combo::Made;
pub use month::MonthPart;
pub(crate) use time::Clock;

use crate::{ViewPane, style};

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
    "Field",
    "Sticky",
    "ScrollArea",
    "Dialog",
    "Sheet",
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
            tag if fixed::FIXED_TAGS.contains(&tag) && self.flag(id, "readOnly", frame) => {
                self.read_only_el(id, frame, tag, cx)
            }
            "Button" => self.button(id, frame, cx),
            "ButtonGroup" => self.button_row(id, frame, false, window, cx),
            "SplitButton" => self.button_row(id, frame, true, window, cx),
            "CheckboxGroup" => self.check_group_el(id, frame, cx),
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
                        .indeterminate(self.flag(id, "indeterminate", frame))
                        .label(label)
                        .disabled(disabled)
                        .on_click(on);
                    if let Some(name) = name {
                        e = e.accessibility_label(name);
                    }
                    if let Some(d) = self.read_only_note(id, frame) {
                        e = e.aria_description(d);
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
                let read_only = self.read_only_note(id, frame);
                let f = frame.clone();
                let mut bar = TabBar::new(self.eid(id, frame)).segmented();
                if let Some(i) = sel {
                    bar = bar.selected_index(i);
                }
                let bar = bar
                    .children(
                        labels
                            .into_iter()
                            .map(|l| Tab::new().label(l).disabled(disabled))
                            .map(|t| match read_only {
                                Some(d) => t.aria_description(d),
                                None => t,
                            }),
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
            "FileInput" => self.file_el(id, frame, cx),
            "RadioGroup" => self.radio_el(id, frame, cx),
            "Toggle" => self.toggle_el(id, frame, cx),
            "ToggleGroup" => {
                let g = self.toggle_group_el(id, frame, cx);
                self.framed(id, frame, g, cx)
            }
            "Rating" => self.rating_el(id, frame, cx),
            "Field" => {
                let kids = self.kids(id, frame, window, cx);
                let col = v_flex().gap_2().w_full().children(kids).into_any_element();
                self.named_group(id, frame, col)
            }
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
                | "CheckboxGroup"
                | "Field"
        );
        // These keep their natural width but still take a label, help or error around them.
        let framed = field
            || matches!(
                n.tag.as_str(),
                "Checkbox"
                    | "Switch"
                    | "SegmentedControl"
                    | "Rating"
                    | "ColorPicker"
                    | "CodeInput"
                    | "FileInput"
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
        // A submit button waits, busy, for the request its form's submit started; any button
        // waits for a request its own press started, and one may be told it is loading.
        let pending = self.submit_pending(id, frame)
            || self.rt.busy(id, frame)
            || self.flag(id, "loading", frame);
        let focus = self.stop_focus(self.key(id, frame), cx);
        let mut b = Button::new(self.eid(id, frame)).track_focus(&focus);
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
        let b = b
            .loading(pending)
            .disabled(pending || self.flag(id, "disabled", frame));
        let mut b = crate::buttons::looks(
            b,
            self.s(id, "variant", frame).as_deref(),
            self.s(id, "size", frame).as_deref(),
        );
        // A label names the button in place of its text: an icon-only button needs one.
        if let Some(name) = self.name(id, frame) {
            b = b.accessibility_label(name);
        }
        if let Some(icon) = self.s(id, "icon", frame).and_then(|n| style::icon(&n)) {
            b = b.icon(icon);
        }
        // The library draws its children after the label: a trailing icon goes last.
        if let Some(icon) = (self.s(id, "trailingIcon", frame)).and_then(|n| style::icon(&n)) {
            b = b.child(ui::component::Icon::new(icon));
        }
        if self.rt.has(id, views_runtime::ON_HOVER) {
            b = b.on_hover(self.on_hover(id, frame, cx));
        }
        // A press acts on the text selection, if any, and keeps it.
        b.keep_text_selection("keep")
            .on_click(cx.listener(move |this, _, _, cx| this.clicked(id, &f, cx)))
            .into_any_element()
    }
}
