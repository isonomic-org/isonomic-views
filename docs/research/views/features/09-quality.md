# Features: quality (V-091 to V-100)

Properties of the whole engine rather than of one component: tokens, themes, interaction
states, accessibility, international text, export, speed and the test estate. Sources:
`views-gpui/src/{style,headless}.rs`, `views-gpui/tests/cursors.rs`, `xtask/src/main.rs`,
`corpus/`. Spec: `docs/spec/renderer.md` ("Tokens and icons", "Limits", "Headless rendering"),
`docs/parity.md` section 8.

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-091 | Tokens only | done | P0 |
| V-092 | Light and dark | done | P0 |
| V-093 | Cursors, hover and pressed states | done | P0 |
| V-094 | Accessibility tree, focus order, keyboard | partial | P1 |
| V-095 | Right to left, zoom, reduced motion | missing | P2 |
| V-096 | Export as image or PDF | partial | P2 |
| V-097 | 2,000-node view at 60 frames a second | partial | P1 |
| V-098 | Hermetic tests | done | P0 |
| V-099 | Headless crates | done | P0 |
| V-100 | Corpus with screenshots | done | P0 |

## V-091 Tokens only

- **What**: a view can name tones (`neutral info success warning danger accent`), palette
  names (`blue green red yellow magenta cyan gray chart-1..5`), spacing steps, size steps,
  height words, radii and the icon list. The validator rejects everything else (`bad-class`,
  `bad-value`), bracketed arbitrary values included. In the renderer only `style.rs` reads
  the theme; `style::tokens` copies it into `Tokens`.
- **Edge cases**: `class="p-[13px]"`, `text-[#f00]`, `style="..."` (unknown prop), a tone by
  expression that yields an unknown word (falls back to neutral?), a hex colour as `color`,
  a class with a responsive or state prefix (`hover:`, `md:`) today.
- **Gaps**: no check that renderer files other than `style.rs` hold no raw numbers (rule 6
  is by review).

## V-092 Light and dark

- **What**: every corpus view is shot in both themes; colours come from tokens, so a view
  follows the host's theme with no work by the author.
- **Edge cases**: a theme switch while a dialog, a menu or a toast is open; images with
  transparent backgrounds; chart series contrast in dark; the selection colour over tone
  backgrounds; host content in a `Slot` (host's job).
- **Gaps**: no contrast check in CI (text on every surface token at 4.5 to 1); high-contrast
  theme.

## V-093 Cursors, hover and pressed states

- **What**: every pressable control shows the pointing hand, the arrow when disabled; text
  fields the text cursor; selectable text the text cursor; links the hand with hover and
  pressed looks. `tests/cursors.rs` checks each by element ID: button, link, checkbox,
  switch, segmented control, radio, tab, accordion header, menu and popover buttons, the
  "show more" link.
- **Gaps**: rating stars and the date picker's field are not registered for lookup in the
  library, so they are not checked; no focus-visible check; no check of the resize or grab
  cursors (none are used yet).

## V-094 Accessibility (partial)

- **Today**: every catalog component has a role; labels come from `label`, `alt`, `title`.
  Nothing is exposed to the platform. Keyboard works where the library's controls bring it;
  `Rating` has none; links in sentences cannot be focused.
- **Wanted**:
  - an accessibility tree built from the node map (role, name, value, state, relations)
    and handed to the platform through the framework;
  - a focus order that follows the document, a visible focus ring from tokens, focus kept
    across streaming and edits (keyed by node ID), focus trapped in dialogs and returned on
    close;
  - a keyboard pattern for every control (the table in `qa/09-quality.md`);
  - live regions for `notify`, errors and streaming content (announce politely, not every
    chunk);
  - validator rules: an `Image` without `alt` (already required), an icon-only button
    without a label, a field without a label, a heading level that skips.
- **Edge cases**: an accessible name from an expression that is null; 2,000 nodes in the
  tree; a `Slot` (the host's subtree); a view still streaming (busy state).

## V-095 Right to left, zoom, reduced motion (missing)

- **Wanted**: follow the host: layout direction mirrors rows, alignment words (`start`,
  `end`) and icons that point; text shapes in both directions on one line; zoom scales every
  token together; reduced motion turns off shimmer, spin transitions and chart animation
  (the headless shots already ask for it).
- **Edge cases**: `text-left` under right-to-left (physical, stays left); a number or a
  product name inside right-to-left text; a slider's direction; zoom at 200 percent in a
  narrow pane (meets V-057).

## V-096 Export (partial)

- **Today**: an offscreen PNG from the tools (`headless::render`, `views-shots`).
- **Wanted**: `ViewPane` export for the host: PNG at a scale, PDF with pages, the whole
  content and not only what is on screen, light theme by default, no interactive chrome.

## V-097 Performance (partial)

- **Today**: a 2,000-node view draws in 24.2 ms on the software renderer; the budget is
  8 ms of render time per frame, past which the rest of the frame is skipped with a notice.
  `cargo xtask report` prints parse, evaluate and build timings.
- **Wanted**: a measurement on a real GPU; virtualized long lists (V-111); a per-append
  parse cost bound (V-003); a retained subtree cache so an unchanged card is not rebuilt.
- **Edge cases**: a slider dragged in a 2,000-node view; 500-row `For` with a field per
  row; streaming at 200 chunks a second; a `Timer` at 0.1 s.

## V-098 Hermetic tests

- **What**: no network and no real timers in tests; the fixture host and the fixture clock
  drive everything; UI tests run on the main thread.

## V-099 Headless crates

- **What**: views-expr, views-markup, views-ir, views-runtime, views-catalog do not depend
  on the UI framework and hold no network, file or process access; `cargo xtask deps` checks
  their dependency closure against an allow-list; views-expr depends on no other crate here.

## V-100 Corpus with screenshots

- **What**: 73 views under `corpus/` (some with a `.drag` file: a press or drag before the
  shot, optionally a window height), rendered in light and dark by `cargo xtask screenshots`
  and uploaded by CI. Corpus tests validate every view.
- **Gaps**: no pixel baseline comparison (a person looks); no corpus view yet per missing
  feature; no streaming replays recorded as frames.

## Not in the checklist

| ID | Feature | Mark | Note |
| --- | --- | --- | --- |
| V-112 | Security posture: no script, no URLs, no ambient authority | done | `SECURITY.md`, parity "What stays different" |
| V-113 | File size and naming hygiene in CI | done | shared workflow |
| V-114 | Visual regression against baselines | missing | see strategy |

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Theme switch | host | every token re-reads; nothing else changes | V-092 |
| Point at a control | hover | right cursor, hover look | V-093 |
| Tab through | Tab, Shift+Tab | focus in document order with a visible ring | V-094 |
| Screen reader reads | platform | roles, names, values, states | V-094 |
| Zoom, direction, motion | host settings | layout follows | V-095 |
