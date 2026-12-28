// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawn content: `Drawing` and its shapes, `Diagram` with its nodes and edges, and `Math`.

use super::layout_text::{HEIGHT, SIZE3, TONE, p};
use crate::{Category as C, Children, Component, Prop, Type::*};

/// The tags a `Drawing` or a `Group` holds.
pub const MARKS: &[&str] = &["Rect", "Circle", "Line", "Path", "Caption", "Group"];

const MARK_CHILDREN: Children = Children::Only(&[
    "Rect", "Circle", "Line", "Path", "Caption", "Group", "If", "Else", "For",
]);

const FILL: Prop = p(
    "fill",
    Text,
    "Fill: a palette color (chart-1, blue..) or a tone (accent, danger..); none for no fill.",
);
const STROKE: Prop = p(
    "stroke",
    Text,
    "Outline color: a palette color or a tone; none for no outline.",
);
const STROKE_WIDTH: Prop = p(
    "strokeWidth",
    Number,
    "Outline width in pixels, whatever the drawing's scale (default 1.5).",
);
const TIP: Prop = p(
    "label",
    Text,
    "Shown under the pointer and read out; needed on a shape with onClick.",
);
const CLICK: Prop = p(
    "onClick",
    Action,
    "Actions to run when the shape is pressed; the shape can then take the focus.",
);
const fn n(name: &'static str, doc: &'static str) -> Prop {
    p(name, Number, doc)
}

pub const DRAWING: Component = Component {
    tag: "Drawing",
    category: C::Display,
    role: "img",
    children: MARK_CHILDREN,
    parent: None,
    doc: "Shapes, paths and text in the drawing's own units, scaled to fit the width. Any \
          prop of a shape can be an expression, so a drawing follows data; a For draws a \
          shape per item.",
    props: &[
        p(
            "viewBox",
            Text,
            "The area drawn, in the drawing's units: \"min-x min-y width height\".",
        )
        .required(),
        p(
            "label",
            Text,
            "What the drawing shows, read out as its name.",
        )
        .required(),
        p(
            "description",
            Text,
            "A longer description, read out after the name.",
        ),
        p(
            "height",
            HEIGHT,
            "Height token; without one the drawing keeps the shape of its view box.",
        ),
    ],
    example: "<Drawing viewBox=\"0 0 100 40\" label=\"Two boxes\"><Rect x={5} y={5} width={40} \
              height={30} fill=\"chart-1\" /><Circle cx={75} cy={20} r={15} fill=\"accent\" \
              /></Drawing>",
};

pub const RECT: Component = Component {
    tag: "Rect",
    category: C::Display,
    role: "none",
    children: Children::None,
    parent: None,
    doc: "A rectangle in a Drawing.",
    props: &[
        n("x", "Left edge."),
        n("y", "Top edge."),
        n("width", "Width.").required(),
        n("height", "Height.").required(),
        n("radius", "Corner radius, in the drawing's units."),
        FILL,
        STROKE,
        STROKE_WIDTH,
        TIP,
        CLICK,
    ],
    example: "<Rect x={0} y={0} width={20} height={10} fill=\"chart-2\" />",
};

pub const CIRCLE: Component = Component {
    tag: "Circle",
    category: C::Display,
    role: "none",
    children: Children::None,
    parent: None,
    doc: "A circle in a Drawing.",
    props: &[
        n("cx", "Centre, across."),
        n("cy", "Centre, down."),
        n("r", "Radius.").required(),
        FILL,
        STROKE,
        STROKE_WIDTH,
        TIP,
        CLICK,
    ],
    example: "<Circle cx={10} cy={10} r={5} fill=\"accent\" />",
};

pub const LINE: Component = Component {
    tag: "Line",
    category: C::Display,
    role: "none",
    children: Children::None,
    parent: None,
    doc: "A straight line in a Drawing.",
    props: &[
        n("x1", "Start, across."),
        n("y1", "Start, down."),
        n("x2", "End, across."),
        n("y2", "End, down."),
        STROKE,
        STROKE_WIDTH,
        p("dashed", Bool, "Draw the line dashed."),
        TIP,
    ],
    example: "<Line x1={0} y1={0} x2={100} y2={0} stroke=\"gray\" dashed />",
};

pub const PATH: Component = Component {
    tag: "Path",
    category: C::Display,
    role: "none",
    children: Children::None,
    parent: None,
    doc: "A path in a Drawing, from path data with M, L, H, V, C, S, Q, T and Z (upper case \
          absolute, lower case relative). Arcs are not drawn.",
    props: &[
        p("d", Text, "Path data, like \"M 0 0 L 10 10 Z\".").required(),
        FILL,
        STROKE,
        STROKE_WIDTH,
        TIP,
        CLICK,
    ],
    example: "<Path d=\"M 0 40 L 50 0 L 100 40 Z\" fill=\"chart-3\" />",
};

pub const CAPTION: Component = Component {
    tag: "Caption",
    category: C::Display,
    role: "none",
    children: Children::Text,
    parent: None,
    doc: "Text in a Drawing, at a point. It keeps its text size whatever the drawing's scale, \
          so it stays readable.",
    props: &[
        n("x", "Where the text sits, across."),
        n("y", "Where the text's baseline sits, down."),
        p("text", Text, "The text, in place of children."),
        p(
            "anchor",
            Enum(&["start", "middle", "end"]),
            "Which end of the text is at x (default start).",
        ),
        p("size", SIZE3, "Text size (default sm)."),
        p(
            "color",
            Text,
            "A palette color or a tone (default the text color).",
        ),
    ],
    example: "<Caption x={50} y={20} anchor=\"middle\">Peak</Caption>",
};

pub const GROUP: Component = Component {
    tag: "Group",
    category: C::Display,
    role: "none",
    children: MARK_CHILDREN,
    parent: None,
    doc: "Shapes moved together in a Drawing: its x and y are added to theirs.",
    props: &[
        n("x", "Moves the shapes across."),
        n("y", "Moves the shapes down."),
    ],
    example: "<Group x={10} y={5}><Rect width={5} height={5} /></Group>",
};

pub const DIAGRAM: Component = Component {
    tag: "Diagram",
    category: C::Display,
    role: "group",
    children: Children::Only(&["Node", "Edge", "If", "Else", "For"]),
    parent: None,
    doc: "Boxes joined by arrows, laid out by the engine: the same input always gives the \
          same picture. A flow puts each node below what leads to it; a tree puts each parent \
          over its children; a sequence puts the nodes side by side with each edge a message \
          below the last. Nodes and edges come from Node and Edge children or from the nodes \
          and edges lists. A diagram larger than the pane scrolls.",
    props: &[
        p(
            "kind",
            Enum(&["flow", "tree", "sequence"]),
            "Kind of diagram (default flow).",
        ),
        p(
            "direction",
            Enum(&["down", "right"]),
            "Which way a flow or a tree runs (default down).",
        ),
        p(
            "nodes",
            List,
            "Records {id, label, tone}, besides any Node children.",
        ),
        p(
            "edges",
            List,
            "Records {from, to, label}, besides any Edge children.",
        ),
        p(
            "label",
            Text,
            "What the diagram shows, read out as its name.",
        )
        .required(),
    ],
    example: "<Diagram label=\"Sign-up\"><Node id=\"a\" label=\"Form\" /><Node id=\"b\" \
              label=\"Check\" /><Edge from=\"a\" to=\"b\" /></Diagram>",
};

pub const NODE: Component = Component {
    tag: "Node",
    category: C::Display,
    role: "listitem",
    children: Children::None,
    parent: None,
    doc: "A box in a Diagram.",
    props: &[
        p("id", Text, "What edges name it by; unique in the diagram.").required(),
        p("label", Text, "Its text (default its id)."),
        TONE,
        p(
            "onClick",
            Action,
            "Actions to run when the node is pressed.",
        ),
    ],
    example: "<Node id=\"pay\" label=\"Payment\" tone=\"accent\" />",
};

pub const EDGE: Component = Component {
    tag: "Edge",
    category: C::Display,
    role: "none",
    children: Children::None,
    parent: None,
    doc: "An arrow in a Diagram from one node to another; in a sequence, a message.",
    props: &[
        p("from", Text, "The id of the node it starts at.").required(),
        p("to", Text, "The id of the node it points to.").required(),
        p("label", Text, "Text on the arrow."),
        p("dashed", Bool, "Draw the arrow dashed, as for a reply."),
    ],
    example: "<Edge from=\"a\" to=\"b\" label=\"next\" />",
};

pub const MATH: Component = Component {
    tag: "Math",
    category: C::Text,
    role: "math",
    children: Children::None,
    parent: None,
    doc: "A formula typeset from a subset of TeX: letters, numbers and operators, ^ and _, \
          \\frac, \\sqrt, \\left( and \\right), \\text, \\mathbf, accents such as \\hat and \
          \\vec, Greek letters, relations, arrows, large operators such as \\sum and \\int, \
          functions such as \\sin, and spaces. A command outside it is drawn as written with \
          a warning. Write the TeX in a string, with the backslashes as they are. Inside a \
          Text (or another sentence) it sits in the line at the text's size.",
    props: &[
        p("tex", Text, "The formula, like \"x^2 + \\frac{1}{2}\".").required(),
        p(
            "display",
            Bool,
            "Set it on its own line, larger and centred, with limits below sums.",
        ),
        p(
            "label",
            Text,
            "Words read out in place of the formula's own.",
        ),
    ],
    example: "<Math tex=\"E = mc^2\" />",
};
