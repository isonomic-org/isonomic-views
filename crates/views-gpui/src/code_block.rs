// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Code to read and copy: a `Code` component and every code block of a `Markdown` body are
//! drawn here, by one renderer, with the library's code block. Its header names the language
//! (plain text when the language is unknown or missing) and holds two buttons: one switches
//! between wrapping long lines and scrolling them sideways, the other copies the code. The
//! copy goes through the host exactly as the action `copy(text)` does
//! ([`Runtime::copy_pressed`](views_runtime::Runtime::copy_pressed)), so a host that denies the
//! clipboard keeps it unchanged. Colors come from the theme's syntax colors. Tabs are drawn as
//! spaces to the next stop of four, and copied as written. A block longer than
//! [`style::CODE_LONG`] lines is folded to its first [`style::CODE_FOLD`] lines behind a row
//! that shows the rest, and once shown it scrolls inside its own height.

use std::rc::Rc;

use ui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled, TestSupportExt, WeakEntity, Window,
    component::{
        Selectable, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
    },
    div,
    extra::code_block::CodeBlock,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// What a press of the copy button does with the code.
pub(crate) type CopyFn = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A block of code as it is asked for.
pub(crate) struct CodeSpec {
    pub code: SharedString,
    pub lang: Option<String>,
    pub numbers: bool,
    pub wrap: bool,
}

/// The tab stop a tab is drawn to.
const TAB: usize = 4;

/// The code as it is drawn: each tab becomes the spaces to the next stop.
pub(crate) fn shown(code: &str) -> String {
    if !code.contains('\t') {
        return code.to_string();
    }
    let mut out = String::with_capacity(code.len());
    let mut col = 0;
    for c in code.chars() {
        match c {
            '\t' => {
                let n = TAB - col % TAB;
                out.extend(std::iter::repeat_n(' ', n));
                col += n;
            }
            '\n' => {
                out.push(c);
                col = 0;
            }
            _ => {
                out.push(c);
                col += 1;
            }
        }
    }
    out
}

/// The name a code block is read out by: its language, then "code".
pub(crate) fn code_name(lang: Option<&str>) -> String {
    match lang.map(str::trim).filter(|l| !l.is_empty()) {
        Some(l) => format!("{l} code"),
        None => "Code".to_string(),
    }
}

/// The wrap button's spoken name, with its state.
fn wrap_words(wrap: bool) -> &'static str {
    if wrap {
        "Wrap long lines, on"
    } else {
        "Wrap long lines, off"
    }
}

/// The reader's wrap choice for one block, kept with its element.
#[derive(Default)]
struct Wrapped(Option<bool>);

/// The code as last drawn, kept with its element so a frame that changes nothing does not
/// copy or count it again: the code as given, as drawn, and its number of lines.
#[derive(Default)]
struct Drawn(SharedString, SharedString, usize);

/// A block of code, drawn the same way wherever it is: in a `Code`, or in a Markdown body.
pub(crate) fn code_block(
    eid: ElementId,
    spec: CodeSpec,
    copy: CopyFn,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let lang = (spec.lang.as_deref())
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string);
    let name = code_name(lang.as_deref());
    let drawn = window.use_keyed_state((eid.clone(), "drawn"), cx, |_, _| Drawn::default());
    if drawn.read(cx).0 != spec.code || drawn.read(cx).1.is_empty() {
        let body: SharedString = shown(&spec.code).into();
        let lines = body.lines().count();
        let code = spec.code.clone();
        drawn.update(cx, |d, _| *d = Drawn(code, body, lines));
    }
    let (body, lines) = (drawn.read(cx).1.clone(), drawn.read(cx).2);
    let choice = window.use_keyed_state((eid.clone(), "wrap"), cx, |_, _| Wrapped::default());
    let wrap = choice.read(cx).0.unwrap_or(spec.wrap);
    let mut block = CodeBlock::new((eid.clone(), "block"), body)
        .language(lang.unwrap_or_else(|| "Plain text".into()))
        .line_numbers(spec.numbers)
        .wrap(wrap)
        .copyable(false);
    if lines > style::CODE_LONG {
        block = block
            .fold_after(style::CODE_FOLD)
            .max_height(style::code_max_height());
    }
    let (copy_icon, wrap_icon) = style::code_icons();
    let code = spec.code.clone();
    let buttons = h_flex()
        .absolute()
        .top_0p5()
        .right_0p5()
        .gap_0p5()
        .child(
            Button::new((eid.clone(), "wrap-lines"))
                .ghost()
                .small()
                .icon(wrap_icon)
                .selected(wrap)
                .toggled(wrap)
                .accessibility_label(wrap_words(wrap))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    choice.update(cx, |c, cx| {
                        c.0 = Some(!wrap);
                        cx.notify();
                    });
                }),
        )
        .child(
            Button::new((eid.clone(), "copy-code"))
                .ghost()
                .small()
                .icon(copy_icon)
                .accessibility_label(format!("Copy {}", name.to_lowercase()))
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    copy(code.clone(), window, cx);
                }),
        );
    div()
        .id(eid)
        .test_support()
        .role(Role::Region)
        .aria_label(name)
        .relative()
        .w_full()
        .min_w_0()
        .child(block)
        .child(buttons)
        .into_any_element()
}

/// What the copy button of a code block in instance `frame` of node `id` does: ask the
/// runtime, which asks the host.
pub(crate) fn copier(pane: WeakEntity<ViewPane>, id: NodeId, frame: Frame) -> CopyFn {
    Rc::new(move |text, _, cx| {
        let _ = pane.update(cx, |pane, cx| {
            let effects = pane.rt.copy_pressed(id, &frame, &text);
            pane.took(effects, cx);
            cx.notify();
        });
    })
}

impl ViewPane {
    /// `<Code>`: literal code in a language, with optional line numbers and wrapping.
    pub(crate) fn code_block_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        class: Option<&str>,
        window: &mut Window,
        cx: &mut ui::Context<Self>,
    ) -> AnyElement {
        let t = self.rt.text_raw(id, frame);
        self.note(id, frame, &t);
        let spec = CodeSpec {
            code: t.into(),
            lang: self.s(id, "lang", frame),
            numbers: self.flag(id, "lineNumbers", frame),
            wrap: self.flag(id, "wrap", frame),
        };
        let copy = copier(cx.entity().downgrade(), id, frame.clone());
        let el = code_block(self.eid(id, frame), spec, copy, window, cx);
        self.classed(div().w_full().child(el), class, cx)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_are_drawn_to_the_next_stop() {
        assert_eq!(shown("a\tb"), "a   b");
        assert_eq!(shown("\tx\n  \ty"), "    x\n    y");
        assert_eq!(shown("no tabs"), "no tabs");
    }

    #[test]
    fn a_block_is_named_by_its_language() {
        assert_eq!(code_name(Some("rust")), "rust code");
        assert_eq!(code_name(Some(" ")), "Code");
        assert_eq!(code_name(None), "Code");
    }
}
