// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text a reader can select and copy. Each piece of text joins the window's selection, so
//! one drag runs across paragraphs, headings, code and table cells, and copy gives the text
//! in reading order. Over a link the pointer is a hand; over other text it is a text cursor.

use std::{ops::Range, rc::Rc};

use ui::{
    AnyElement, App, Bounds, CursorStyle, Element, ElementId, FocusHandle, GlobalElementId, Hitbox,
    HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, SharedString,
    StyledText, Subscription, Window,
    base::{TextSelectionHandle, TextSelectionRegistration, TextSelectionRun},
    fill, point,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{ViewPane, style};

/// Styled text that takes part in the window's text selection.
pub(crate) struct Selectable {
    id: ElementId,
    text: SharedString,
    styled: StyledText,
    order: u64,
    color: Hsla,
    links: Vec<Range<usize>>,
    focus: Option<FocusHandle>,
    selectable: bool,
    on_cut: Option<OnCut>,
}

/// Told after each paint whether the text was cut to fit.
pub(crate) type OnCut = Rc<dyn Fn(bool, &mut App)>;

impl Selectable {
    pub fn new(id: ElementId, text: SharedString, styled: StyledText, order: u64) -> Self {
        Self {
            id,
            text,
            styled,
            order,
            color: Hsla::default(),
            links: Vec::new(),
            focus: None,
            selectable: true,
            on_cut: None,
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = color;
        self
    }

    /// What takes the focus when a drag starts in this text.
    pub fn focus(mut self, focus: Option<FocusHandle>) -> Self {
        self.focus = focus;
        self
    }

    /// Off: the text is drawn and measured but takes no part in the selection.
    pub fn selectable(mut self, on: bool) -> Self {
        self.selectable = on;
        self
    }

    pub fn on_cut(mut self, on_cut: Option<OnCut>) -> Self {
        self.on_cut = on_cut;
        self
    }

    /// The ranges that are links: the pointer is a hand over them.
    pub fn links(mut self, links: Vec<Range<usize>>) -> Self {
        self.links = links;
        self
    }
}

/// What a piece of text keeps between frames.
struct Kept {
    handle: TextSelectionHandle,
    // A drag changes the selection without a frame of its own.
    _refresh: Subscription,
}

impl IntoElement for Selectable {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Selectable {
    type RequestLayoutState = Option<TextSelectionHandle>;
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        gid: Option<&GlobalElementId>,
        iid: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let handle = gid.filter(|_| self.selectable).map(|gid| {
            window.with_element_state(gid, |kept: Option<Kept>, window| {
                let kept = kept.unwrap_or_else(|| {
                    let handle = TextSelectionHandle::new(self.text.to_string(), cx);
                    let refresh = handle.refresh_window_on_change(window, cx);
                    if let Some(focus) = self.focus.clone() {
                        handle.focus_with(move |window, cx| focus.focus(window, cx), cx);
                    }
                    Kept {
                        handle,
                        _refresh: refresh,
                    }
                });
                (kept.handle.clone(), kept)
            })
        });
        let (layout, ()) = self.styled.request_layout(gid, iid, window, cx);
        (layout, handle)
    }

    fn prepaint(
        &mut self,
        gid: Option<&GlobalElementId>,
        iid: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        handle: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        self.styled.prepaint(gid, iid, bounds, &mut (), window, cx);
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        if let Some(handle) = handle {
            let reg = TextSelectionRegistration::new(hitbox.clone(), bounds)
                .with_document_order(self.order)
                .with_text_bounds(vec![bounds])
                .with_rendered_element(handle, window, cx);
            handle.register(reg, window, cx);
        }
        hitbox
    }

    fn paint(
        &mut self,
        gid: Option<&GlobalElementId>,
        iid: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        handle: &mut Self::RequestLayoutState,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let layout = self.styled.layout().clone();
        // What was laid out, which is shorter than the text when it is cut to fit: the
        // selection and the copy speak of what is on screen.
        let laid = SharedString::from(layout.text());
        if let Some(on_cut) = &self.on_cut {
            on_cut(laid != self.text, cx);
        }
        if let Some(handle) = handle {
            handle.set_fallback_copy_text(laid.to_string(), cx);
            let run =
                TextSelectionRun::new(laid, layout.clone(), bounds).with_document_order(self.order);
            let shown = handle.update_runs(&[run], cx);
            for range in shown.ranges().iter().flatten() {
                for quad in quads(&layout, range, bounds) {
                    window.paint_quad(fill(quad, self.color));
                }
            }
        }
        let over_link = layout
            .index_for_position(window.mouse_position())
            .is_ok_and(|ix| self.links.iter().any(|l| l.contains(&ix)));
        let cursor = if over_link {
            Some(CursorStyle::PointingHand)
        } else {
            self.selectable.then_some(CursorStyle::IBeam)
        };
        if let Some(cursor) = cursor {
            window.set_cursor_style(cursor, hitbox);
        }
        self.styled
            .paint(gid, iid, bounds, &mut (), &mut (), window, cx);
    }
}

/// The boxes that cover a range of laid-out text: one for each line it touches.
fn quads(
    layout: &ui::TextLayout,
    range: &Range<usize>,
    bounds: Bounds<Pixels>,
) -> Vec<Bounds<Pixels>> {
    let (Some(start), Some(end)) = (
        layout.position_for_index(range.start),
        layout.position_for_index(range.end),
    ) else {
        return Vec::new();
    };
    let line = layout.line_height();
    if start.y == end.y {
        return vec![Bounds::from_corners(start, point(end.x, end.y + line))];
    }
    let mut out = vec![Bounds::from_corners(
        start,
        point(bounds.right(), start.y + line),
    )];
    if end.y > start.y + line {
        out.push(Bounds::from_corners(
            point(bounds.left(), start.y + line),
            point(bounds.right(), end.y),
        ));
    }
    out.push(Bounds::from_corners(
        point(bounds.left(), end.y),
        point(end.x, end.y + line),
    ));
    out
}

impl ViewPane {
    /// The next place in reading order, and the element ID for the `slot`-th text of a node.
    pub(crate) fn text_id(&mut self, id: NodeId, frame: &Frame, slot: usize) -> (ElementId, u64) {
        self.reading += 1;
        let ElementId::Name(base) = self.eid(id, frame) else {
            unreachable!("eid is a name")
        };
        (
            ElementId::Name(format!("{base}-t{slot}").into()),
            self.reading,
        )
    }

    /// Plain text of a node as an element: selectable unless the subtree opted out.
    pub(crate) fn text_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        slot: usize,
        text: impl Into<SharedString>,
        cx: &App,
    ) -> AnyElement {
        let text: SharedString = text.into();
        self.styled_el(
            id,
            frame,
            slot,
            text.clone(),
            StyledText::new(text),
            vec![],
            cx,
        )
    }

    /// Styled text of a node as an element: selectable unless the subtree opted out.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn styled_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        slot: usize,
        text: SharedString,
        styled: StyledText,
        links: Vec<Range<usize>>,
        cx: &App,
    ) -> AnyElement {
        let on_cut = self.watch_cut.take();
        if text.is_empty() || (self.no_select && on_cut.is_none() && links.is_empty()) {
            return styled.into_any_element();
        }
        let (eid, order) = self.text_id(id, frame, slot);
        Selectable::new(eid, text, styled, order)
            .color(style::tokens(cx).selection)
            .links(links)
            .focus(self.focus.clone())
            .selectable(!self.no_select)
            .on_cut(on_cut)
            .into_any_element()
    }
}
