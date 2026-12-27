# Renderer: drawings and diagrams

Part of the [renderer](renderer.md) spec. The props are in the catalog (`Drawing`, `Rect`,
`Circle`, `Line`, `Path`, `Caption`, `Group`, `Diagram`, `Node`, `Edge`); this page says how
they draw and what a reader can do with them.

## Drawing

A `Drawing` maps its `viewBox` (`"x y width height"`) onto the pane's width and keeps its
shape, centred; `height` caps how tall it gets. Its marks paint in source order, fill first and
stroke second: `Rect` (with `radius` for rounded corners), `Circle`, `Line`, `Path` and
`Caption`. A `Group` moves its marks by `x` and `y`; `If`, `Else` and `For` work inside a
drawing and a group as they do elsewhere, so every number and color can be bound to data.

Colors are words, never literal values: a palette color (`blue`, `chart-1`, …), a tone
(`accent`, `success`, …) or `none`. A literal color, or a `viewBox` that cannot be read, is a
`bad-value` error and the drawing shows "Nothing to draw".

`Path` takes path data with `M L H V C S Q T Z`, absolute and relative. An arc command, a
malformed number, or more than 4,000 segments is a `bad-value` warning; what came before the
problem is drawn. More than 10,000 marks in one drawing are cut with a warning.

The drawing is one image to assistive technology: `label` is its name and `description` its
longer text. A shape with `onClick` is also a button over the shape's bounds, in the Tab order,
with its `label` as name and tooltip, pressed with a click, Enter or Space; a shape with
`onClick` and no `label` is a `missing-prop` warning.

## Diagram

A `Diagram` takes nodes and edges from its `nodes` and `edges` lists (`{id, label}` and
`{from, to, label}`) and from `Node` and `Edge` children, also through `If` and `For`. The
engine lays them out headless (`views_runtime::draw`):

- `kind="flow"` (the default) puts nodes in layers along their edges, longest path first, and
  orders each layer to cross as few edges as it can. An edge that closes a cycle is drawn
  dashed, back up.
- `kind="tree"` does the same for a tree; nodes that are not one (a node with two parents, or a
  cycle) are a warning and drawn as a flow.
- `kind="sequence"` puts the nodes side by side with lifelines, and each edge is a message
  under the last, in order.

`direction="right"` lays flows and trees out left to right. Each node is as wide as the widest
label, between a minimum and a maximum; a longer label is cut with an ellipsis and its full
text is the tooltip. A duplicate node id is an error; an edge to an unknown id is a warning and
is not drawn. A diagram is capped at 500 nodes and 2,000 edges, with a warning past either.

The nodes are real elements over the arrows: a list to assistive technology, each node an item
named "label, leads to …". A `Node` with `onClick` is a button in the Tab order. A diagram
taller or wider than its room scrolls.
