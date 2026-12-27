// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Diagram`: boxes joined by arrows. Nodes and edges come from `Node` and `Edge` children
//! (through `If` and `For`) and from the `nodes` and `edges` lists; the engine lays them out
//! (`views_runtime::draw`), the arrows are painted on a canvas and the nodes are real
//! elements over it, so they can be read, focused and pressed. A diagram larger than the
//! pane scrolls both ways.

use std::collections::HashMap;

use ui::{
    AnyElement, Context, Hsla, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, TestSupportExt, Window, canvas, div, px,
};
use views_ir::{Kind, NodeId};
use views_runtime::{
    Chain, Frame, Value,
    draw::{MAX_EDGES, MAX_NODES, layout_flow, layout_tree},
};

use crate::{
    ViewPane,
    diagram_paint::{Arrow, paint_arrows},
    style,
};

/// One node: its id, its text, its tone and, for a Node child, where its actions are.
pub(crate) struct Shown {
    id: String,
    label: String,
    tone: Option<String>,
    from: Option<(NodeId, Frame)>,
}

/// One edge by its ends' places in the node list.
pub(crate) struct Link {
    pub a: usize,
    pub b: usize,
    pub label: Option<String>,
    pub dashed: bool,
}

/// How a node's box is sized: the widest label, between these many spacing steps.
const MIN_W: u16 = 20;
const MAX_W: u16 = 56;
const NODE_H: u16 = 10;
/// The most a diagram shows before it scrolls down.
const MAX_H: u16 = 120;

impl ViewPane {
    pub(crate) fn diagram_el(
        &mut self,
        id: NodeId,
        frame: &Frame,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = style::tokens(cx);
        let (boxes, links, problem) = self.diagram_parts(id, frame);
        self.rt.checked_found(id, "edges", frame, problem);
        let label = self.s(id, "label", frame).unwrap_or_default();
        let kind = self.s(id, "kind", frame).unwrap_or_default();
        let right =
            self.s(id, "direction", frame).as_deref() == Some("right") && kind != "sequence";
        if boxes.is_empty() {
            self.note(id, frame, &format!("{label}: no nodes"));
            return div()
                .text_sm()
                .text_color(t.muted_foreground)
                .child("Nothing to draw")
                .into_any_element();
        }
        // Measure in the theme's font: while building, the window's text style is not yet
        // the pane's, and a narrower fallback font would cut the labels short.
        let size = style::node_text_size();
        let mut font = window.text_style().font();
        font.family = t.font_family.clone();
        let widest = (boxes.iter())
            .map(|b| {
                let run = ui::TextRun {
                    len: b.label.len(),
                    font: font.clone(),
                    color: t.foreground,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                window
                    .text_system()
                    .shape_line(SharedString::from(b.label.clone()), size, &[run], None)
                    .width()
                    .as_f32()
            })
            .fold(0.0, f32::max);
        // Both sides' padding and border, and a pixel so rounding never cuts the last letter.
        let pad = style::step(3).as_f32() * 2.0 + style::hairline().as_f32() * 3.0;
        let w = (widest + pad).clamp(style::size(MIN_W).as_f32(), style::size(MAX_W).as_f32());
        let h = style::size(NODE_H).as_f32();
        let (gap, layer_gap) = style::diagram_gaps();
        let (gap, layer_gap) = (gap.as_f32(), layer_gap.as_f32());

        let pairs: Vec<(usize, usize)> = links.iter().map(|l| (l.a, l.b)).collect();
        // Each node's top-left corner, the whole size, and the arrows.
        let (corners, total, arrows) = if kind == "sequence" {
            sequence(&boxes, &links, w, h, gap, layer_gap)
        } else {
            let tree = if kind == "tree" {
                layout_tree(boxes.len(), &pairs)
            } else {
                None
            };
            if kind == "tree" && tree.is_none() {
                let msg = ("these nodes are not a tree (a node has two parents, or there is a cycle); it is drawn as a flow".to_string(), "give each node at most one edge into it".to_string());
                self.rt.checked_found(id, "kind", frame, Some(msg));
            }
            let lay = tree.unwrap_or_else(|| layout_flow(boxes.len(), &pairs));
            let place = |(slot, layer): (f64, usize)| -> (f32, f32) {
                let across = slot as f32 * (if right { h } else { w } + gap);
                let down = layer as f32 * (if right { w } else { h } + layer_gap);
                if right {
                    (down, across)
                } else {
                    (across, down)
                }
            };
            let corners: Vec<(f32, f32)> = lay.at.iter().map(|a| place(*a)).collect();
            let arrows: Vec<Arrow> = links
                .iter()
                .map(|l| {
                    Arrow::between(
                        corners[l.a],
                        corners[l.b],
                        (w, h),
                        right,
                        l.label.clone(),
                        l.dashed,
                    )
                })
                .collect();
            // Edges back against the flow go around the boxes, so the size takes them in.
            let (mw, mh) = corners.iter().fold((0.0f32, 0.0f32), |(a, b), c| {
                (a.max(c.0 + w), b.max(c.1 + h))
            });
            let (mw, mh) = arrows.iter().fold((mw, mh), |(a, b), r| {
                let (x, y) = r.reach();
                (a.max(x), b.max(y))
            });
            (corners, (mw, mh), arrows)
        };

        // Each node says what it leads to.
        let mut leads: HashMap<usize, Vec<&str>> = HashMap::new();
        for l in &links {
            leads.entry(l.a).or_default().push(&boxes[l.b].label);
        }
        self.note(
            id,
            frame,
            &format!("{label}: {} nodes, {} edges", boxes.len(), links.len()),
        );
        let ink = (t.muted_foreground, t.foreground, t.background);
        let mut nodes = vec![];
        for (i, b) in boxes.iter().enumerate() {
            let says = match leads.get(&i) {
                Some(to) => format!("{}, leads to {}", b.label, to.join(", ")),
                None => b.label.clone(),
            };
            nodes.push(self.node_box(id, frame, i, b, says, corners[i], (w, h), &t, cx));
        }
        let lines = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| paint_arrows(&arrows, ink, bounds, window, cx),
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let plane = div()
            .relative()
            .w(px(total.0))
            .h(px(total.1))
            .child(lines)
            .children(nodes);
        div()
            .id(self.eid(id, frame))
            .test_support()
            .role(Role::List)
            .aria_label(label)
            .w_full()
            .max_h(style::size(MAX_H))
            .overflow_scroll()
            .child(plane)
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    fn node_box(
        &mut self,
        id: NodeId,
        frame: &Frame,
        i: usize,
        b: &Shown,
        says: String,
        (x, y): (f32, f32),
        (w, h): (f32, f32),
        t: &style::Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let edge: Hsla = b
            .tone
            .as_deref()
            .map(|w| style::tone(t, w))
            .unwrap_or(t.border);
        let mut e = div()
            .id(self.eid_as(&format!("dn{i}-"), id, frame))
            .test_support()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .px(style::step(3))
            .flex()
            .items_center()
            .justify_center()
            .rounded(t.radius)
            .border_1()
            .border_color(edge)
            .bg(t.background)
            .text_size(style::node_text_size())
            .role(Role::ListItem)
            .aria_label(says)
            .child(div().min_w_0().truncate().child(b.label.clone()));
        if b.label.chars().count() > 24 {
            let full = b.label.clone();
            e = e.tooltip(move |window, cx| {
                ui::component::tooltip::Tooltip::new(full.clone()).build(window, cx)
            });
        }
        let Some((node, f)) = b.from.clone().filter(|(n, _)| self.rt.has(*n, "onClick")) else {
            return e.into_any_element();
        };
        let focus = self.stop_focus(self.key(node, &f), cx).tab_stop(true);
        let fk = f.clone();
        e.role(Role::Button)
            .cursor_pointer()
            .track_focus(&focus)
            .hover(|s| s.bg(t.muted))
            .active(|s| s.bg(t.secondary))
            .focus(|s| s.border_2().border_color(t.ring))
            .on_key_down(cx.listener(move |this, ev: &KeyDownEvent, _, cx| {
                let m = ev.keystroke.modifiers;
                if !(m.control || m.alt || m.platform || m.shift)
                    && matches!(ev.keystroke.key.as_str(), "enter" | "space")
                {
                    cx.stop_propagation();
                    this.fire(node, "onClick", &fk, Value::Null, cx);
                }
            }))
            .on_click(
                cx.listener(move |this, _, _, cx| this.fire(node, "onClick", &f, Value::Null, cx)),
            )
            .into_any_element()
    }

    /// The nodes and edges, in order: the lists first, then the children. Edges naming a
    /// node that is not there are left out, and so is what is past the limits.
    fn diagram_parts(
        &mut self,
        id: NodeId,
        frame: &Frame,
    ) -> (Vec<Shown>, Vec<Link>, Option<(String, String)>) {
        let mut boxes: Vec<Shown> = vec![];
        let mut ends: Vec<(String, String, Option<String>, bool)> = vec![];
        let list = |v: Value| v.as_list().map(<[Value]>::to_vec).unwrap_or_default();
        let text = |v: Value| match v {
            Value::Null => None,
            v => Some(v.to_text()).filter(|s| !s.is_empty()),
        };
        for r in list(self.rt.eval(id, "nodes", frame)) {
            if let Some(nid) = text(r.field("id")) {
                let label = text(r.field("label")).unwrap_or_else(|| nid.clone());
                boxes.push(Shown {
                    id: nid,
                    label,
                    tone: text(r.field("tone")),
                    from: None,
                });
            }
        }
        for r in list(self.rt.eval(id, "edges", frame)) {
            if let (Some(a), Some(b)) = (text(r.field("from")), text(r.field("to"))) {
                ends.push((a, b, text(r.field("label")), r.field("dashed").truthy()));
            }
        }
        let kids = self
            .rt
            .doc()
            .node(id)
            .map(|n| n.children.clone())
            .unwrap_or_default();
        self.diagram_kids(&kids, frame, &mut boxes, &mut ends);
        let mut problem = None;
        if boxes.len() > MAX_NODES {
            boxes.truncate(MAX_NODES);
            problem = Some((
                format!("more than {MAX_NODES} nodes; the rest are left out"),
                "show fewer nodes".to_string(),
            ));
        }
        let mut seen: HashMap<String, usize> = HashMap::new();
        for (i, b) in boxes.iter().enumerate() {
            seen.entry(b.id.clone()).or_insert(i);
        }
        let mut links = vec![];
        let mut unknown = None;
        for (a, b, label, dashed) in ends.into_iter().take(MAX_EDGES) {
            match (seen.get(&a), seen.get(&b)) {
                (Some(&a), Some(&b)) => links.push(Link {
                    a,
                    b,
                    label,
                    dashed,
                }),
                _ => unknown = Some(if seen.contains_key(&a) { b } else { a }),
            }
        }
        if let Some(u) = unknown {
            problem = problem.or(Some((
                format!("no node has the id '{u}'; its edge is left out"),
                "check the edge's from and to".to_string(),
            )));
        }
        (boxes, links, problem)
    }

    fn diagram_kids(
        &mut self,
        ids: &[NodeId],
        frame: &Frame,
        boxes: &mut Vec<Shown>,
        ends: &mut Vec<(String, String, Option<String>, bool)>,
    ) {
        let mut chain = Chain::default();
        for &k in ids {
            let Some(n) = self.rt.doc().node(k) else {
                continue;
            };
            if n.kind != Kind::Element {
                continue;
            }
            let (tag, kids) = (n.tag.clone(), n.children.clone());
            if let Some(shown) = self.rt.branch(k, frame, &mut chain) {
                if shown {
                    self.diagram_kids(&kids, frame, boxes, ends);
                }
                continue;
            }
            match tag.as_str() {
                "For" => {
                    for f in self.rt.for_items(k, frame).0 {
                        self.diagram_kids(&kids, &f, boxes, ends);
                    }
                }
                "Node" => {
                    if let Some(nid) = self.s(k, "id", frame) {
                        let label = self.s(k, "label", frame).unwrap_or_else(|| nid.clone());
                        let tone = self.tone_word(k, "tone", frame);
                        boxes.push(Shown {
                            id: nid,
                            label,
                            tone,
                            from: Some((k, frame.clone())),
                        });
                    }
                }
                "Edge" => {
                    if let (Some(a), Some(b)) = (self.s(k, "from", frame), self.s(k, "to", frame)) {
                        ends.push((
                            a,
                            b,
                            self.s(k, "label", frame),
                            self.flag(k, "dashed", frame),
                        ));
                    }
                }
                _ => {}
            }
        }
    }
}

/// Where a sequence puts each box's corner, how big it is in all, and its message arrows.
type Sequence = (Vec<(f32, f32)>, (f32, f32), Vec<Arrow>);

/// A sequence: nodes side by side along the top, each edge a message one row below the last.
fn sequence(boxes: &[Shown], links: &[Link], w: f32, h: f32, gap: f32, row: f32) -> Sequence {
    let corners: Vec<(f32, f32)> = (0..boxes.len())
        .map(|i| (i as f32 * (w + gap), 0.0))
        .collect();
    let mid = |i: usize| corners[i].0 + w / 2.0;
    let bottom = h + row * (links.len() as f32 + 0.5);
    let mut arrows: Vec<Arrow> = (0..boxes.len())
        .map(|i| Arrow::lifeline(mid(i), h, bottom))
        .collect();
    for (k, l) in links.iter().enumerate() {
        let y = h + row * (k as f32 + 0.75);
        arrows.push(Arrow::message(
            mid(l.a),
            mid(l.b),
            y,
            l.label.clone(),
            l.dashed,
        ));
    }
    let width = boxes.len() as f32 * (w + gap) - gap;
    (corners, (width, bottom), arrows)
}
