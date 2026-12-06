# References: media and drawing (V-028 to V-033)

Paths checked against each repository's default branch on 6 December 2026; `isonomic-ui`
paths are in the sibling checkout at `UI_REF`.

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-03-01 | V-028 | zed-industries/zed | `crates/gpui/src/elements/img.rs` | The framework's image element: sources, off-frame decoding, a loading and a fallback element, object fit, animated frames. |
| R-03-02 | V-028 | radix-ui/primitives | `packages/react/aspect-ratio/src/aspect-ratio.tsx`, `packages/react/avatar/src/avatar.tsx` | A ratio box that holds its space before the picture arrives, and an image with a loading status and a delayed fallback. |
| R-03-03 | V-028 | linebender/resvg | `crates/usvg/src/parser/converter.rs`, `crates/usvg/src/parser/options.rs` | SVG reduced to a safe static subset before drawing: no script, external references resolved only through a callback. The policy an SVG asset needs. |
| R-03-04 | V-028 | isonomic-ui | `crates/component/src/image_grid.rs`, `crates/component/src/aspect_ratio.rs` | The library's ratio box and image grid, for a gallery and for V-058. |
| R-03-05 | V-029 | isonomic-ui | `crates/component/src/icon.rs` | The one place icon names resolve; `style::icon` maps a catalog name to it. |
| R-03-06 | V-029 | shadcn-ui/ui | `apps/v4/registry/new-york-v4/ui/button.tsx` | Icons inside buttons sized and spaced by the container, not by the icon. |
| R-03-07 | V-030 | isonomic-ui | `crates/component/src/avatar/avatar.rs`, `crates/component/src/avatar/avatar_group.rs` | The library has an avatar group with an overflow count: V-105 is a mapping, not a new widget. |
| R-03-08 | V-031 | microsoft/AdaptiveCards | `schemas/src/AdaptiveCard.json` | Host-defined elements with `fallback` and `requires`: how a document names content only some hosts can draw. |
| R-03-09 | V-031 | mdx-js/mdx | `packages/mdx/lib/core.js` | Components provided by the embedding application by name, the web form of a slot. |
| R-03-10 | V-032 | d3/d3-shape | `src/line.js`, `src/arc.js`, `src/curve/monotone.js` | Generators that turn data into path geometry: lines with curve types, arcs for gauges and donuts. The functions a `Drawing` vocabulary should offer instead of raw path text. |
| R-03-11 | V-032 | airbnb/visx | `packages/visx-shape/src/shapes/LinePath.tsx`, `packages/visx-scale/src/index.ts` | Shapes as components with data and accessor props plus scales: a declarative drawing surface bound to data, close to the wanted `Drawing`. |
| R-03-12 | V-032 | isonomic-ui | `crates/base/src/plot/shape/line.rs`, `crates/base/src/plot/shape/arc.rs`, `crates/base/src/plot/scale.rs` | The library's own shapes and scales, already token-coloured: the base for `Drawing`. |
| R-03-13 | V-032 | tldraw/tldraw | `packages/editor/src/lib/primitives/geometry/Geometry2d.ts` | Hit testing of strokes and filled shapes with a tolerance, needed once shapes take pointer events. |
| R-03-14 | V-032 | plotters-rs/plotters | `plotters/src/element/basic_shapes.rs`, `plotters/src/coord/ranged1d/mod.rs` | A Rust drawing vocabulary (elements in a coordinate system mapped to a backend). |
| R-03-15 | V-033 | mermaid-js/mermaid | `packages/diagram-flowchart/src/render`, `packages/core/src/layout` | From a node and edge list to a layered layout and a drawing, with labels and subgraphs. |
| R-03-16 | V-033 | dagrejs/dagre | `lib/layout.ts`, `lib/rank/network-simplex.ts`, `lib/order/index.ts` | The layered layout itself: ranking, ordering to cut crossings, coordinates. Small enough to port the phases needed. |
| R-03-17 | V-033 | xyflow/xyflow | `packages/system/src/xypanzoom/XYPanZoom.ts`, `packages/react/src/components/Edges/BezierEdge.tsx` | Nodes as ordinary components, edges as paths, pan and zoom, selection and keyboard movement. |
| R-03-18 | V-033 | kieler/elkjs | `README.md` | Layout options for layered graphs with ports and orthogonal edges, as a contrast to R-03-16 in quality and weight. |
| R-03-19 | V-033 | zed-industries/zed | `crates/markdown/src/mermaid.rs` | Diagrams rendered natively inside Markdown in the framework. |
| R-03-20 | V-033 | isonomic-ui | `crates/extra/src/flow_builder.rs`, `crates/extra/src/agent_network_graph.rs` | The library's node-and-edge surfaces; check whether one can be driven by data before writing a new one. |
| R-03-21 | V-106 | isonomic-ui | `crates/base/src/hover_card.rs`, `crates/component/src/dialog/dialog.rs` | Parts for an image zoom: a dialog sized to the picture. |
| R-03-22 | V-104 | microsoft/AdaptiveCards | `source/nodejs/adaptivecards/src/card-elements.ts`, `source/nodejs/adaptivecards/src/host-config.ts` | A media element in a declarative card: the card names sources and a poster, the host configuration decides whether it may play in place. The split of "what" from "may it". |
| R-03-23 | V-104 | flutter/flutter | `packages/flutter/lib/src/widgets/platform_view.dart` | A host-drawn native view inside a widget tree: who sizes it, how pointer and focus are handed over, what is shown before it is ready. |
| R-03-24 | V-104 | zed-industries/zed | `crates/gpui/src/elements/surface.rs` | The framework's element for pixels supplied from outside (a video frame): what a host player would draw into. |
| R-03-25 | V-105 | mui/material-ui | `packages/mui-material/src/AvatarGroup/AvatarGroup.js` | A limit, a total that may be larger than the children given, a rendered surplus, and overlap by a spacing step. |
| R-03-26 | V-105 | ant-design/ant-design | `components/avatar/AvatarGroup.tsx` | The surplus count opens a popup that lists the hidden people. |
| R-03-27 | V-106 | react-component/image | `src/Preview/index.tsx`, `src/hooks/useImageTransform.ts` | A preview layer with zoom, pan and keyboard, and a group that steps through neighbouring pictures. |
| R-03-28 | V-106 | rpearce/react-medium-image-zoom | `src/controlled.tsx` | Zoom that grows from the picture's own place inside a modal dialog and never past the picture's real size; closes on Escape, a press or a scroll. |

## Reading notes

- **Hold the space** (R-03-02): every reference reserves the picture's box from a ratio
  before bytes arrive. `Image ratio` and `height` do this; an image with neither jumps when
  it decodes, which the validator could warn about.
- **SVG is a document format, not a picture** (R-03-03): it must go through a reducing
  parser with external access off before it is drawn. Check what the framework's image
  element does with `<image href>` and fonts inside an SVG (QA case Q-028-09).
- **Drawing vocabularies** (R-03-10, R-03-11, R-03-12): none of them asks an author for
  path text. Generators with data and accessors are both safer (no raw numbers) and easier
  for a model to write correctly.
- **Layout while streaming** is not solved by any reference: all re-run the layout. A layered
  layout that keeps ranks of placed nodes and only orders new ones is the gap to design.
- **Embedded media is a host decision everywhere** (R-03-22 to R-03-24): the declarative
  document says what it wants and gives a fallback; whether it plays is a host setting.
  `Slot` already has that split. What the references add is a typed request (kind, poster,
  ratio) so the fallback is useful.
- **A group is a limit plus a count** (R-03-25, R-03-26): the count is given a total, so
  it is right even when the list itself was cut at a limit.
- **Zoom is a dialog** (R-03-27, R-03-28): both references open a modal layer, keep focus
  in it and return focus to the picture.
