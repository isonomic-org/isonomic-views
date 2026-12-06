# Features: media and drawing (V-028 to V-033)

Pictures, icons, avatars, host-drawn slots, and the two drawing components that do not exist
yet. Renderer: `views-gpui/src/{image,slot,display,style}.rs`; runtime:
`views-runtime/src/{image,slot}.rs`. Spec: `docs/spec/renderer.md` ("Pictures", "Slots",
"Tokens and icons"), `docs/spec/runtime.md` ("Images", "Slots").

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-028 | Images from host assets | done | P0 |
| V-029 | Icons: the library's whole set | done | P0 |
| V-030 | Avatar | done | P0 |
| V-031 | `Slot`: content the host draws | done | P0 |
| V-032 | `Drawing`: shapes and paths bound to data | missing | P2 |
| V-033 | `Diagram` from nodes and edges | missing | P2 |

## V-028 Images

- **What**: `Image` shows a picture the host provides by name (`asset`, literal or
  expression), with a required `alt`, `fit` (cover, contain, fill), a box from `ratio` (fixed
  list) or `height` (token), `rounded`, `caption`. The format (PNG, JPEG, GIF, WebP, BMP,
  SVG) is read from the first bytes; decoding is off the frame.
- **Policy**: a name that is a location (URL, data URL, path) is `url-not-allowed` and never
  reaches the host. One request per name; the answer is kept until `forget_images`. Over
  8 MB is refused.
- **States**: decoding (empty placeholder), shown, denied or missing or undecodable
  (placeholder in tokens with the alt text).
- **Interactions**: none today (no zoom on click).
- **Edge cases**: an asset name that changes with state (old picture until the new one
  decodes?); the same name in 500 loop rows (one request); an animated GIF (frames and the
  render budget); an SVG with script, external references or huge dimensions; a 1 by 20,000
  pixel image; a truncated JPEG; an image with an orientation tag; `ratio` and `height` both
  given; alt text longer than the box; a denied asset then granted later.
- **While streaming**: `asset="pho` must not request `pho`; the attribute is held back until
  complete (V-001).
- **Source and tests**: `views-runtime/tests/image.rs`; corpus `image-gallery.view`.
- **Gaps**: a width smaller than the container; zoom on click; reduced-motion handling of
  animated pictures; decoded-size cap (pixels, not bytes).

## V-029 Icons

- **What**: `Icon name` from 2,380 names (the library's set without brand and product marks).
  A wrong name is an error with up to four near names (`suggest_icons`). The guide lists 151
  common ones. A name outside the catalog renders as `square`.
- **Edge cases**: a name by expression (cannot be checked ahead; falls back to `square`);
  size and tone tokens; an icon inside a button, a menu item, a badge; alignment with the
  text baseline; library set changes when `UI_REF` moves (a test counts).
- **Source and tests**: `views-catalog/src/icons.rs`, `icons/*.txt`; `style.rs`.

## V-030 Avatar

- **What**: `Avatar` with a required `name` (initials are shown), an optional `asset` (same
  policy as `Image`) and a `size` (sm, md, lg).
- **Edge cases**: an empty name; a name of one character, of three words, in a script
  without capitals; an asset that fails (falls back to initials); a row of avatars
  (`avatar-stack.view` overlaps by layout; no avatar group component, no "+3" overflow).

## V-031 Slot

- **What**: `<Slot name="...">` is a place the host draws (an editor, a map, a video). The
  host is asked once (`Host::slot`); a grant yields `SlotRequest { node, inst, name }`, stable
  across streaming and unrelated edits. The pane's `SlotContent` returns an element, or None
  while it has nothing (a skeleton of the slot's `height` holds the space). A denial shows a
  muted notice. `ViewPane::slots_shown` lets the host drop state.
- **Interactions**: whatever the host's content does; focus moves in and out of it.
- **Edge cases**: a slot inside `For` (one request per instance); a slot hidden by `If` and
  shown again (host state kept or dropped: host's choice through `slots_shown`); the same
  name twice; a slot inside a `Dialog` or a `Popover`; host content taller than `height`;
  a name that looks like a URL (refused); tab order into and out of the slot.
- **Source and tests**: `slot.rs` in both crates; fixtures grant `notes`.
- **Gaps**: no props passed to the slot beyond the name; no events back from the slot into
  view state.

## V-032 Drawing (missing)

- **Wanted**: a vector surface with a coordinate box, holding shapes (`Rect`, `Circle`,
  `Line`, `Path`, `Text`) whose geometry and tone are props bound to data, repeatable with
  `For`. Tokens for stroke widths and colours; no raw values. Pointer events per shape
  (V-082). Use: gauges, floor plans, simple custom charts, annotated figures.
- **Edge cases to design for**: a path with 100,000 points (limit); NaN coordinates; text
  measuring; hit testing on thin strokes; scaling with the pane; dark mode.

## V-033 Diagram (missing)

- **Wanted**: `Diagram` from `nodes` and `edges` data with automatic layout (layered for
  flows and trees, sequence as a second kind), node content as view children, pan and zoom,
  selection, `onNodeClick`.
- **Edge cases to design for**: cycles; 500 nodes; an edge to a missing node; layout while
  streaming (nodes arriving must not reshuffle those already placed more than needed);
  labels on edges; long labels.

## Not in the checklist

| ID | Feature | Mark | Note |
| --- | --- | --- | --- |
| V-104 | Maps, audio, video, embeds | host | by design a `Slot` (parity "What stays different") |
| V-105 | Avatar group with overflow count | missing | parity 6 |
| V-106 | Image zoom on click (lightbox) | missing | parity 2 |

### V-104 Maps, audio, video, embeds

- **What**: there is no `Map`, `Audio`, `Video` or `Embed` component, on purpose
  (`docs/parity.md`, "What stays different"). A view asks for such content with
  `<Slot name="..." label="..." height="...">` and the host draws it, or denies it and a
  muted notice takes its place (V-031). The name is a literal the host knows; a location is
  `url-not-allowed`.
- **What a model writes today**: `<Video src="...">` is `unknown-component` and draws the
  placeholder (V-107). The generated guide says a `Slot` holds "content the host draws and
  edits itself, such as rich text" and names no media, so nothing tells a model that a
  slot is the way to ask for a player or a map.
- **Edge cases**: the host has no player (denied: the notice is one fixed sentence today and
  does not use `label`); a slot that plays sound when the view opens (the host's rule, not the
  view's); two slots with one media name (two players or one?); a slot in a `For` row that
  scrolls away while playing; the view wants to know the position or that playback ended
  (no events come back); reduced motion and a moving map; export (V-096) of a view with a
  slot; the same view on a host that grants the name and one that does not.
- **Source and tests**: `views-runtime/src/slot.rs`, `views-gpui/src/slot.rs`;
  `views-catalog/src/components/input_display.rs` (`Slot`); corpus `meeting-notes.view`.
- **Gaps**: no word on media in the guide; a denial notice that does not say what was
  asked for; no values passed to a slot beyond its name; no
  events from a slot into view state; no ratio for a slot's box (only a height token).

### V-105 Avatar group

- **Wanted**: a row of overlapping avatars with a count for the ones that do not fit
  ("+3"). Today `avatar-stack.view` overlaps `Avatar`s by layout classes and cannot count.
- **Edge cases**: zero people; one; exactly the limit; the limit plus one (show the last
  avatar or "+1"?); 500 people (one request per distinct asset); a failed asset in the
  middle (initials); names with the same initials; right-to-left order (V-095); what the
  overflow count does on hover or press (a list of the hidden names?).
- **Source today**: `Avatar` in `input_display.rs`; corpus `avatar-stack.view`.

### V-106 Image zoom

- **Wanted**: a press on an `Image` marked `zoom` opens the picture large over the view;
  Escape, a press outside or a close button returns. Today an image has no interaction.
- **Edge cases**: an image smaller than the pane (no upscaling past its own size); a very
  tall image (scroll or fit); an image still decoding or denied (no zoom); zoom inside a
  `Dialog` (a second layer); several zoomable images (arrow keys to the next?); the image
  is removed by an edit while open; focus returns to the image, which must therefore be
  focusable; animated pictures; the alt text as the dialog's name.

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Picture arrives | host answers `image` | placeholder swaps to the picture with no layout jump when `ratio` or `height` is set | V-028 |
| Picture fails | denial, bad bytes | token placeholder with alt text; `host-denied` on the node | V-028, V-030 |
| Slot granted | host answers `slot` | skeleton, then host content | V-031 |
| Slot leaves | `If` turns false, node removed | host told through `slots_shown` | V-031 |
