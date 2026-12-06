# Strategy: media and drawing (V-028 to V-033)

References: [../references/03-media.md](../references/03-media.md). Tests:
[../qa/03-media.md](../qa/03-media.md).

## Order

1. Image hardening: decoded-size cap, SVG policy, asset changes (V-028).
2. Avatar group, image zoom, `Slot` props (small catalog additions).
3. `Drawing` (V-032), step 9 of `docs/parity.md`.
4. `Diagram` (V-033).

## V-028 Images

- **Decoded-size cap**: bytes are capped at 8 MB, but a small file can decode to a huge
  bitmap. Read the dimensions from the header before decoding (every supported format has
  them in its first bytes) and refuse above a pixel budget (`Limits::max_image_pixels`,
  default 16 million) with a `limit-image` diagnostic and the placeholder.
- **SVG policy** (R-03-03): find out and write down what the framework's image element does
  with scripts, external references, embedded raster images and fonts inside an SVG. The
  wanted rule: static subset only, nothing fetched, text drawn with system fonts or
  dropped. If the framework cannot guarantee it, the runtime refuses SVG unless
  `Host::image` marks the asset as trusted.
- **Animated pictures**: play only while the pane is visible; under reduced motion show the
  first frame; cap frames per second to the frame budget. A validator note in the guide:
  prefer still images.
- **Asset name changes**: keep showing the old picture until the new one has decoded when
  both have the same box (`ratio` or `height`), so a gallery switching pictures does not
  flash a placeholder.
- **Box hint**: validator warning `image-without-box` when neither `ratio` nor `height` is
  set, because the layout will jump when the picture arrives (R-03-02).
- **Width**: `class="w-N"` and `max-w-N` already exist in the subset; make `Image` honour
  them so a picture can be narrower than its container.
- **Zoom** (V-106): `zoom` on `Image` opens the picture in the library's dialog at its
  natural size, on the layer list (strategy group 6); Escape and outside press close it.
- **Retry**: a denied or failed asset is asked again only after `forget_images`; add
  `ViewPane::retry_images()` for a host that granted access after the first frame.

## V-029 Icons

- An icon name by expression that is not in the catalog draws `square` today; also leave a
  diagnostic with the nearest names, the same hint the validator gives for constants.
- When `UI_REF` moves, the counted test fails by design; add the diff of added and removed
  names to the failure message so the catalog update is mechanical.
- Icon-only buttons need a label (strategy V-094).

## V-030 Avatar

- `AvatarGroup max={4}` over the library's (R-03-07): children or `items`; overflow shows
  "+N" with a tooltip listing the names.
- Initials: first letters of the first and last word; one word gives one letter; scripts
  without case use the first character; empty names draw a neutral person icon.
- Background tone derived from a stable hash of the name over the palette tokens, so the
  same person has the same colour in every view.

## V-031 Slot

- **Props to the host**: `<Slot name="map" props={{ lat: data.lat, lon: data.lon }}>`.
  Values are evaluated by the runtime and handed over as plain data in the `SlotRequest`;
  the host decides what they mean. They are data, never markup or code.
- **Events from the host**: `ViewPane::slot_event(slot, name, value)` runs the slot's
  `onEvent` list with `{name, value}` as `event`, with reader standing only when the host
  says the reader caused it.
- **Focus**: the slot is one stop in the view's focus order; the host moves focus inside it
  and hands it back at its ends (the library's focus handle does this for its own content).
- **Overlays**: a slot inside a `Dialog` or `Popover` is built with the overlay; hosts must
  not assume a slot lives in the pane.

## V-032 Drawing

- **Vocabulary, not paths** (R-03-10, R-03-11, R-03-12):

  ```xml
  <Drawing box="0 0 100 60" height="md">
    <For each={data.rooms}>
      <Rect x={item.x} y={item.y} w={item.w} h={item.h} tone={item.free ? "success" : "neutral"}
            onClick={set(local.room, item.id)} />
    </For>
    <Line points={map(data.path, p => [p.x, p.y])} curve="smooth" stroke="2" color="chart-1" />
    <Arc cx={50} cy={50} r={20} from={0} to={local.pct * 3.6} color="accent" />
    <Label x={50} y={54} anchor="middle">{percent(local.pct / 100)}</Label>
  </Drawing>
  ```

  Shapes: `Rect`, `Circle`, `Line` (points, `curve`: straight, smooth, step), `Area`,
  `Arc`, `Label`, `Group` (translate, rotate). No raw path text.
- **Units**: geometry is numbers in the `box`'s coordinate system (data, not style), scaled
  to the element's size. Style is tokens: `stroke` from a small step list, `color` and
  `tone` from the palette, `fill` on or off with an opacity step. That keeps rule 6 while
  letting geometry be arbitrary.
- **Limits**: shapes are nodes (the 2,000 limit applies); points per line capped at the
  list limit; non-finite coordinates skip the shape with one diagnostic.
- **Interaction**: `onClick` and `hover` per shape with tolerant hit testing on thin
  strokes (R-03-13); a `Tooltip` may wrap a shape.
- **Where**: catalog entries; a pure `drawing::layout` in views-runtime turning props into
  resolved geometry (testable headless); the renderer paints it with the library's plot
  shapes (R-03-12). Charts could later be expressed in the same shapes.

## V-033 Diagram

- `<Diagram nodes={data.nodes} edges={data.edges} direction="down" kind="flow">` with an
  optional `<NodeTemplate>` child (`node` in scope) for node content; default is a labelled
  box with a tone. Edges: `{from, to, label, tone, dashed}`.
- **Layout in a headless crate** (pure, bounded, deterministic): a layered layout in four
  phases (R-03-16): break cycles, assign ranks, order within ranks, assign coordinates.
  Node sizes come from the renderer's measurement of the previous frame (a default size for
  the first), so layout takes one extra frame to settle.
- **Stability while streaming**: nodes that are already placed keep their rank and order;
  new nodes are inserted and only their neighbours shift. No reference does this (they
  re-run the layout), so it needs its own tests: the position of a placed node moves by at
  most one slot per added node.
- **Limits**: 200 nodes and 400 edges by default (`Limits`), with a diagnostic and a cut;
  step-counted phases.
- **Interaction**: pan by drag and zoom by pinch or modifier plus wheel (renderer state),
  "fit" on double click, `onNodeClick`, keyboard movement between nodes along edges.
- `kind="sequence"` and `kind="tree"` are later kinds on the same component.
- Check first whether a library surface can be driven by data (R-03-20); if so the engine
  supplies layout and bindings only.

## V-104 to V-106

- Maps, audio, video and embeds stay `Slot`s; the catalog guide should say so with an
  example so a model does not invent `<Video>`.
