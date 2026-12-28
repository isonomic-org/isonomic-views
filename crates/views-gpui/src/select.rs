// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text a reader can select and copy. Each piece of text joins the window's selection, so
//! one drag runs across paragraphs, headings, code and table cells, and copy gives the text
//! in reading order. Over a link the pointer is a hand; over other text it is a text cursor.

use std::{ops::Range, rc::Rc};

use ui::{
    AnyElement, App, BorderStyle, Bounds, CursorStyle, Element, ElementId, FocusHandle,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId,
    Pixels, SharedString, StyledText, Subscription, Window,
    base::{TextSelectionHandle, TextSelectionRegistration, TextSelectionRun},
    fill, outline, point,
};
use views_ir::NodeId;
use views_runtime::Frame;

use crate::{
    ViewPane,
    copy::{CellAt, Painted, PaintedTexts},
    style,
};

/// Styled text that takes part in the window's text selection.
pub(crate) struct Selectable {
    id: ElementId,
    text: SharedString,
    styled: StyledText,
    color: Hsla,
    links: Vec<Range<usize>>,
    focus: Option<FocusHandle>,
    selectable: bool,
    on_cut: Option<OnCut>,
    record: Option<(PaintedTexts, Option<CellAt>)>,
    link_focus: Vec<(Range<usize>, FocusHandle)>,
    ring: (Hsla, Pixels),
    swaps: Vec<(Range<usize>, SharedString)>,
}

/// Told after each paint whether the text was cut to fit.
pub(crate) type OnCut = Rc<dyn Fn(bool, &mut App)>;

impl Selectable {
    pub fn new(id: ElementId, text: SharedString, styled: StyledText) -> Self {
        Self {
            id,
            text,
            styled,
            color: Hsla::default(),
            links: Vec::new(),
            focus: None,
            selectable: true,
            on_cut: None,
            record: None,
            link_focus: Vec::new(),
            ring: (Hsla::default(), Pixels::ZERO),
            swaps: Vec::new(),
        }
    }

    /// Ranges of the text that copy as other words: the room a formula keeps copies as the
    /// formula's words.
    pub fn swaps(mut self, swaps: Vec<(Range<usize>, SharedString)>) -> Self {
        self.swaps = swaps;
        self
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

    /// Where the text tells the pane what it painted, and the table cell it is in.
    pub fn record(mut self, to: PaintedTexts, cell: Option<CellAt>) -> Self {
        self.record = Some((to, cell));
        self
    }

    /// The focus of each link range, and the colour and width of the ring drawn around the
    /// link that has it while the keyboard moves the focus.
    pub fn link_focus(
        mut self,
        links: Vec<(Range<usize>, FocusHandle)>,
        ring: (Hsla, Pixels),
    ) -> Self {
        self.link_focus = links;
        self.ring = ring;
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
    /// Whether the text ever copied through [`swapped`]: once it has, it always does.
    swapped: bool,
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
    type RequestLayoutState = Option<(TextSelectionHandle, bool)>;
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
                let mut kept = kept.unwrap_or_else(|| {
                    let handle = TextSelectionHandle::new(self.text.to_string(), cx);
                    let refresh = handle.refresh_window_on_change(window, cx);
                    if let Some(focus) = self.focus.clone() {
                        handle.focus_with(move |window, cx| focus.focus(window, cx), cx);
                    }
                    Kept {
                        handle,
                        swapped: false,
                        _refresh: refresh,
                    }
                });
                kept.swapped |= !self.swaps.is_empty();
                ((kept.handle.clone(), kept.swapped), kept)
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
        let _ = handle;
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
        let ringed = self.paint_ring(&layout, bounds, window);
        if let Some((handle, swapped)) = handle {
            // Numbered by where it paints, like the library's own text, so a selection runs
            // through both in the order they are read.
            let reg = TextSelectionRegistration::new(hitbox.clone(), bounds)
                .in_paint_order()
                .with_text_bounds(vec![bounds])
                .with_rendered_element(handle, window, cx);
            handle.register(reg, window, cx);
            handle.set_fallback_copy_text(laid.to_string(), cx);
            let run = TextSelectionRun::new(laid.clone(), layout.clone(), bounds);
            let shown = handle.update_runs(&[run], cx);
            // Selected on its own, by select all: all of it, copied whole.
            let ranges: Vec<Range<usize>> = if handle.has_local_selection(cx) {
                handle.set_fallback_copy_text(laid.to_string(), cx);
                std::iter::once(0..laid.len()).collect()
            } else {
                shown.ranges().iter().flatten().cloned().collect()
            };
            if *swapped {
                let copied = self::swapped(&laid, &ranges, &self.swaps);
                handle.copy_with(move |_| copied.clone(), cx);
            }
            for range in &ranges {
                for quad in quads(&layout, range, bounds) {
                    window.paint_quad(fill(quad, self.color));
                }
            }
            if let Some((to, cell)) = &self.record {
                let selected = self::swapped(&laid, &ranges, &self.swaps);
                to.borrow_mut().push(Painted {
                    handle: handle.clone(),
                    text: laid.clone(),
                    cell: cell.clone(),
                    selected,
                    ring: ringed,
                });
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

impl Selectable {
    /// The focus ring around the link that has the keyboard focus, when the keyboard moved it.
    fn paint_ring(
        &self,
        layout: &ui::TextLayout,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) -> bool {
        if !window.last_input_was_keyboard() {
            return false;
        }
        let Some((range, _)) = self.link_focus.iter().find(|(_, f)| f.is_focused(window)) else {
            return false;
        };
        let (color, width) = self.ring;
        for quad in quads(layout, range, bounds) {
            window.paint_quad(
                outline(quad.dilate(width), color, BorderStyle::Solid).border_widths(width),
            );
        }
        true
    }
}

/// The selected `ranges` of `text` as they copy: where a range covers part of a swapped
/// range, that range's words are copied once in its place.
fn swapped(text: &str, ranges: &[Range<usize>], swaps: &[(Range<usize>, SharedString)]) -> String {
    let mut out = String::new();
    for r in ranges {
        let mut at = r.start;
        for (s, words) in swaps
            .iter()
            .filter(|(s, _)| s.start < r.end && s.end > r.start)
        {
            out.push_str(text.get(at..s.start.max(at)).unwrap_or_default());
            out.push_str(words);
            at = at.max(s.end);
        }
        out.push_str(text.get(at..r.end.max(at)).unwrap_or_default());
    }
    out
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
    /// The element ID for the `slot`-th text of a node.
    pub(crate) fn text_id(&mut self, id: NodeId, frame: &Frame, slot: usize) -> ElementId {
        let ElementId::Name(base) = self.eid(id, frame) else {
            unreachable!("eid is a name")
        };
        ElementId::Name(format!("{base}-t{slot}").into())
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
        let link_focus = std::mem::take(&mut self.sel.next_links);
        let swaps = std::mem::take(&mut self.sel.next_swaps);
        if text.is_empty() || (self.no_select && on_cut.is_none() && links.is_empty()) {
            return styled.into_any_element();
        }
        let eid = self.text_id(id, frame, slot);
        let theme = style::tokens(cx);
        Selectable::new(eid, text, styled)
            .color(theme.selection)
            .links(links)
            .link_focus(link_focus, (theme.ring, style::ring()))
            .record(self.sel.painted.clone(), self.sel.cell_at.clone())
            .focus(self.focus.clone())
            .selectable(!self.no_select)
            .on_cut(on_cut)
            .swaps(swaps)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swapped_range_copies_as_its_words() {
        let text = "Energy is \u{a0}\u{a0}\u{a0} here.";
        let room = 10..16;
        let swaps = vec![(room, SharedString::from("E equals m c squared"))];
        let one = |r: Range<usize>| vec![r];
        let all = 0..text.len();
        assert_eq!(
            swapped(text, &[all], &swaps),
            "Energy is E equals m c squared here."
        );
        // Part of the room selected copies the words once; text beside it as it is.
        assert_eq!(
            swapped(text, &one(7..12), &swaps),
            "is E equals m c squared"
        );
        assert_eq!(swapped(text, &one(0..6), &swaps), "Energy");
        assert_eq!(swapped(text, &one(0..6), &[]), "Energy");
    }
}
