# QA plan: media and drawing (V-028 to V-033)

Conventions: [README.md](README.md). Image bytes are granted by `FixtureHost::with_image`;
no file or network is touched.

## V-028 Images

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-028-01 | UI | Grant a PNG as `cover`; `<Image asset="cover" alt="A lighthouse" ratio="16/9">`. | The picture fills a 16 by 9 box at full width, cropped (`fit` default cover). |
| Q-028-02 | UI | `fit` contain and fill; each `ratio`; `height` each token; neither. | Letterboxed; stretched; boxes by ratio; by token; the picture's own proportions. |
| Q-028-03 | UI | `rounded` none, md, lg, full; `caption`. | Corners by token; the caption under the picture in the muted colour. |
| Q-028-04 | UI | One file each of PNG, JPEG, GIF, WebP, BMP, SVG, detected from bytes with a misleading name. | Each draws. |
| Q-028-05 | UI | A denied asset; a granted name with no bytes; bytes that are text; a truncated JPEG. | The placeholder in tokens with the alt text each time; `host-denied` or a decode diagnostic on the node; no panic. |
| Q-028-06 | UI | While decoding (hold the decode in the test). | An empty placeholder of the final box size; no alt text flash; no layout jump when the picture lands (with `ratio`). |
| Q-028-07 | U | `asset` values `https://x/y.png`, `//x/y.png`, `data:image/png;base64,AA`, `file:///a`, `/a/b.png`, `../a.png`, `a\\b.png`, `C:/a.png`. | `url-not-allowed`; the fixture host records no request. |
| Q-028-08 | U | `asset={local.name}` where the value is a URL at run time. | Refused at run time the same way. |
| Q-028-09 | UI | An SVG with a `<script>`, an `<image href="https://...">`, an external font and a `<foreignObject>`. | Nothing runs and nothing is fetched; the rest draws or the placeholder shows. Record what the framework does. |
| Q-028-10 | U | Bytes of 8 MB plus one. | Refused with a diagnostic; placeholder. |
| Q-028-11 | UI | A 50 KB PNG that decodes to 20,000 by 20,000 pixels. | Today: record memory and time. Wanted: refused by the pixel budget. |
| Q-028-12 | UI | The same asset in 500 rows of a `For`. | One host request; one decode. |
| Q-028-13 | UI | `asset={local.pic}` switching between two granted names. | The new picture shows; one request per name over any number of switches. Wanted: no placeholder flash. |
| Q-028-14 | UI | Stream `<Image asset="pho` then `to-1" alt="x" />`. | No request for `pho`; one for `photo-1`. |
| Q-028-15 | UI | An animated GIF. | Animates or shows the first frame, as documented; frames stay within budget; still under reduced motion. |
| Q-028-16 | UI | A JPEG with an orientation tag; a 1 by 4,000 pixel image; a transparent PNG in dark. | Upright or documented; no overflow; background shows through. |
| Q-028-17 | U | No `alt`; `alt=""`; alt of 500 characters with a failed asset. | `missing-prop`; accepted (decorative); the placeholder text is clipped inside the box. |
| Q-028-18 | UI | `forget_images`, then draw. | Asked again once. |
| Q-028-19 | S | `corpus/image-gallery.view` both themes. | Looked at. |

## V-029 Icons

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-029-01 | U | Every name in `icons()` has a library icon; the count matches. | The two tests in `style.rs` pass. |
| Q-029-02 | U | `name="trash-2"`, `name="Star"`, `name="chart_line"`, `name=""`. | An error with near names (`trash-can`; `star`; `chart-line`); `missing-prop` or `bad-value`. |
| Q-029-03 | UI | `name={local.i}` with a valid name, an unknown one, null. | The icon; `square`; `square` or nothing as documented. |
| Q-029-04 | UI | `size` sm, md, lg; `tone`; `color`; both `tone` and `color`. | Sizes by token; colours by token; the documented winner. |
| Q-029-05 | UI | An icon in a `Row` with text; in a `Button`; in a `MenuItem`; in a `Callout`. | Vertically centred on the text; sized by its container. |
| Q-029-06 | S | `corpus/icon-set.view` both themes. | No blank or wrong icons; looked at. |
| Q-029-07 | U | The guide. | Lists 151 common names once; says the rest are accepted. |

## V-030 Avatar

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-030-01 | UI | `name="Ada Lovelace"`. | `AL`. |
| Q-030-02 | UI | Names: `Ada`, `ada lovelace`, `Ada B. Lovelace`, a CJK name, an Arabic name, an emoji, empty, null. | Documented initials for each; no panic; no empty circle without a fallback. |
| Q-030-03 | UI | `asset` granted; denied; a URL. | The picture; the initials; `url-not-allowed`. |
| Q-030-04 | UI | `size` sm, md, lg. | By token. |
| Q-030-05 | S | `corpus/avatar-stack.view`, `team-directory.view`. | Overlap looks intended; looked at. |
| Q-030-06 | UI | `AvatarGroup max={3}` with five people. | Wanted: three and "+2". |

## V-031 Slot

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-031-01 | UI | `<Slot name="notes">` on `DenyAll`. | A muted notice; `host-denied`; the content provider is never called. |
| Q-031-02 | UI | Granted, with content. | The host's element draws in place. |
| Q-031-03 | UI | Granted, content returns None; then returns an element. | A skeleton of the slot's `height` (default sm); then the content with no jump if heights match. |
| Q-031-04 | UI | Stream the view; apply an unrelated edit. | The `SlotRequest` (node, instance, name) is the same value throughout. |
| Q-031-05 | UI | A slot in each row of a `For` over three items. | Three requests with three instances; removing row 1 leaves the other two requests unchanged (stored list). |
| Q-031-06 | UI | An `If` hides the slot, then shows it. | `slots_shown` drops it for hidden frames and lists it again; the request is equal to the first. |
| Q-031-07 | UI | Two slots with one name. | Two requests differing by node. |
| Q-031-08 | U | `name={local.n}`; `name="https://x"`; no name. | `literal-required`; `url-not-allowed`; `missing-prop`. |
| Q-031-09 | UI | A slot inside a `Dialog` and inside a `Popover`. | Drawn when the overlay is open; listed in `slots_shown` only then. |
| Q-031-10 | UI | Host content taller than `height`; host content with its own focusable control. | The slot grows to its content; Tab enters and leaves in document order. |
| Q-031-11 | UI | The host is asked once per (node, instance) across 100 frames. | One `Host::slot` call. |

## V-032 Drawing and V-033 Diagram (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-032-01 | UI | A `Drawing` with a `Rect`, `Circle`, `Line`, `Arc` and `Label` in a 100 by 60 box at pane widths 300 and 900. | Wanted: shapes scale with the element; strokes stay a token width. |
| Q-032-02 | UI | Shapes from `For` over data; the data changes. | Wanted: only changed shapes re-evaluate. |
| Q-032-03 | U | Coordinates NaN, infinite, null, text; a line of 501 points. | Wanted: the shape is skipped with one diagnostic; cut at the list limit. |
| Q-032-04 | UI | `onClick` on a 1-unit-wide line; on overlapping shapes. | Wanted: tolerant hit; the topmost shape takes it. |
| Q-032-05 | U | `color="#f00"`, `stroke="3.7"`. | Wanted: `bad-value`. |
| Q-032-06 | S | A gauge and a floor plan in both themes. | Wanted: looked at. |
| Q-033-01 | UI | Five nodes in a chain; a diamond; a cycle of three; an edge to a missing node. | Wanted: ranks top to bottom; no crossing in the diamond; the cycle drawn with one back edge; the bad edge skipped with a diagnostic. |
| Q-033-02 | U | The layout function twice on one input; with nodes in another order. | Wanted: identical output; the same output (deterministic by ID). |
| Q-033-03 | UI | Stream nodes one at a time. | Wanted: a placed node moves by at most one slot per added node. |
| Q-033-04 | UI | 201 nodes; 500 edges. | Wanted: cut at the limit with a diagnostic; layout inside the step budget. |
| Q-033-05 | UI | Drag to pan; zoom; double click. | Wanted: moves; scales about the pointer; fits. State survives an unrelated edit. |
| Q-033-06 | UI | `onNodeClick`; arrow keys from a focused node. | Wanted: `event` is the node record; focus follows edges. |

## V-104 Maps, audio, video, embeds

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-104-01 | U | `<Video src="https://x/a.mp4">`, `<Audio>`, `<Map>`, `<Iframe>`, `<Embed>`. | `unknown-component` each. Wanted: each with the hint "use `<Slot>`: the host draws media". |
| Q-104-02 | U | Search the generated guide for how to show a video or a map. | Wanted: the `Slot` entry says so with an example. Today: it names rich text only. |
| Q-104-03 | UI | `<Slot name="intro-video" label="Introduction" height="md">` on a host that denies it. | The muted notice "This content is not available here."; `host-denied`; `Host::slot` asked once; nothing fetched. Wanted: the notice names the label. |
| Q-104-04 | UI | The same on a host that grants it and draws a fixed element. | The element in place; the skeleton of `height` before it; no layout jump when it arrives. |
| Q-104-05 | U | `<Slot name="https://maps.example/x">`; `name="../a.mp4"`; `name={local.url}`. | `url-not-allowed`; `url-not-allowed`; `literal-required`. The host is never asked. |
| Q-104-06 | UI | A granted slot in each of 20 `For` rows inside a `ScrollArea`; scroll row 1 away. | 20 requests with 20 instances; `slots_shown` drops and re-lists row 1 as documented, so a host can pause what it plays. |
| Q-104-07 | UI | `kind="video" ratio="16/9" args={{ start: 30 }}`. | Wanted: the box has that ratio before and after the grant; the request carries kind and args; an unknown kind is `bad-value`. |
| Q-104-08 | UI | A slot bound to `local.position`; the host writes 42. | Wanted: bindings that read it recompute; the host can write no other path. |
| Q-104-09 | M | A view with a denied slot beside other content, both themes. | The rest of the view is whole; the notice reads as a notice, not as an error of the view. |

## V-105 Avatar group (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-105-01 | UI | `AvatarGroup` with 0, 1, 4 and 5 people at `limit={4}`. | Wanted: nothing; one; four and no count; four and "+1" (or as documented). |
| Q-105-02 | UI | `total={120}` with 6 people given. | Wanted: "+116" beside the limit's avatars. |
| Q-105-03 | UI | 500 people, 3 distinct assets. | Wanted: three `Host::image` calls; `limit` avatars built, not 500. |
| Q-105-04 | UI | An asset that fails in the middle of the row. | Wanted: initials in that place; the overlap unchanged. |
| Q-105-05 | UI | Hover and focus the count. | Wanted: a tooltip with up to ten hidden names and "and N more". |
| Q-105-06 | U | `limit={0}`, `limit={-1}`, `limit={1000}`, `people={null}`, a person with no name. | Wanted: `bad-value` or a clamp as documented; nothing; `missing-prop` at run time as a diagnostic, the rest drawn. |
| Q-105-07 | UI | Append a person while streaming; an unrelated edit. | Wanted: the row grows without the earlier avatars moving; IDs stable. |
| Q-105-08 | S | Sizes sm, md, lg in both themes. | Wanted: the ring between avatars is the surface colour; looked at. |

## V-106 Image zoom (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-106-01 | UI | Press an `Image zoom`; press Escape. | Wanted: the picture opens over the view, at most its own size; closes; focus is on the image. |
| Q-106-02 | UI | Tab to the image; Enter; Tab three times; press outside. | Wanted: a focus ring; opens; focus stays inside the layer; closes. |
| Q-106-03 | UI | A 200 by 200 picture; a 400 by 6,000 picture. | Wanted: not enlarged past 200; scrolls inside the layer. |
| Q-106-04 | UI | Press while the picture is decoding; a denied asset. | Wanted: nothing opens; the cursor is the default one. |
| Q-106-05 | UI | A zoomable image inside a `Dialog`; Escape twice. | Wanted: the zoom closes first, then the dialog. |
| Q-106-06 | UI | An edit removes the image while it is open; the asset name changes by state. | Wanted: the layer closes without a stuck scrim; the open picture follows the new asset. |
| Q-106-07 | U | `zoom` with `onClick` on a wrapping element. | Wanted: the image takes the press; the outer action does not run (or as documented). |
| Q-106-08 | S | Open in both themes (a `.drag` file presses the image). | Wanted: scrim and close button from tokens; looked at. |

## Decisions needed

- Q-104-06: whether a slot scrolled out of view stays in `slots_shown`.
- Q-105-01: whether the limit plus one shows the last avatar or "+1". Q-106-07.

- Q-028-09 (SVG policy), Q-028-15 (animation), Q-028-16 (orientation), Q-029-03,
  Q-029-04, Q-030-02 (the initials rule).
