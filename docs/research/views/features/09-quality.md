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
- **How the check works** (`xtask/src/main.rs`): `cargo metadata --locked`; for each of
  the five crates, the closure of normal dependencies must be inside a list of 21 names;
  then every file under the crate's `src` is searched for ten text patterns (`std::net`,
  `std::fs`, `std::process`, `std::env`, `File::open`, `Command::new` and others). CI runs
  it (`xtask: deps`).
- **Edge cases**: a grouped import (`use std::{fs, net}`) or a re-export, which the text
  search does not see; build scripts and proc macros (build dependencies are skipped);
  `include_str!`; a dependency added behind a feature; the real clock (`Instant::now`,
  `SystemTime`) and threads, which rule 8 forbids in tests but no pattern covers.
- **Gaps**: the list allows the five crates to depend on each other in any direction, so
  rule 4 (views-expr on none of them) is true today but not checked; the pattern search is
  text, not syntax; `tests/` directories are not searched.

## V-100 Corpus with screenshots

- **What**: 66 views under `corpus/` (seven with a `.drag` file: a press or drag before the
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

### V-112 Security posture

- **What**: a view is data. It has no script, no network, no locations, no raw styles and
  no authority of its own (`docs/parity.md`, "What stays different").
- **How each is held**:
  - no code: formulas are pure and total, with a step limit; actions are a fixed list;
  - no locations: an asset or slot name that looks like a location (`://`, a leading `/`,
    `./`, `../`, `data:`, `www.`, a backslash) is `url-not-allowed` and never reaches the
    host;
  - host only: `data`, `query`, `call`, `open`, images, slots, notices, questions and time
    all go through `Host`, which denies by default (rule 7);
  - standing: a list the reader did not start may not `call` or `open`;
  - bounds: 2,000 nodes, depth 32, 256 KB of source, 16 KB of text, 500 list items, a step
    limit per formula and 8 ms of render time per frame;
  - headless crates cannot reach the network, files or processes (V-099).
- **Edge cases a hostile view can try**: a `Timer` that floods notices, questions or
  requests; text that imitates the host's own interface to win a confirmation; data sent
  out through `query` arguments or an `open` target; a link whose text names one place
  and whose target another; growing `local` state without bound; a picture or SVG that
  is costly to decode; a view written to make the model's repair loop run for ever.
- **Source**: `views-runtime/src/{host,image,actions}.rs`, `views-ir/src/limits.rs`,
  `docs/spec/runtime.md`.
- **Gaps**: `SECURITY.md` says how to report a problem and nothing about what the engine
  defends against; flood limits are open (V-005, V-010, V-065); no written rule for what a
  host should show before agreeing to `open` or `call`.

### V-113 CI hygiene

- **What**: the required check "file sizes and names" (the shared workflow) fails a pull
  request when a tracked `.rs`, `.md`, `.toml`, `.yml`, `.yaml` or `.json` file is over
  20,480 bytes (rule 9), or when one older product name, matched by hash, appears in a
  tracked file or in the commit history. A second job checks every dependency's licence
  against an allow-list; `cargo xtask deps` and the screenshots run after the tests.
- **Edge cases**: other file types (a `.view` or `.txt` over the limit passes); a binary
  file; a name split across a line break or written with other letter forms; a name in a
  branch name or a pull request text, which the scan does not read.
- **Gaps, shown by this sweep's own first batch**: rule 10 as written ("no other product,
  repo or account name") is far wider than the one name the scan knows; nothing looks for
  account numbers, storage locations, keys or machine details, and one of each reached a
  pull request; rules 5 and 6 are checked by review only.

### V-114 Visual regression

- **Wanted**: a changed pixel in any corpus shot is found by a machine, so a person looks
  at what changed and not at all 132 shots every time.
- **Today**: `cargo xtask screenshots` renders every corpus view in light and dark; CI
  uploads the folder; the workflow rule is that a person looks at every one. Nothing
  compares a shot with the last approved one.
- **Edge cases**: text anti-aliasing that differs by renderer and machine; a view that
  shows the date or time; fonts missing on one machine; a change that moves everything by
  one pixel; a new corpus view (no baseline); a token change that rightly alters every
  shot; where baselines live, since rule 9 keeps files under 20 KB.

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Theme switch | host | every token re-reads; nothing else changes | V-092 |
| Point at a control | hover | right cursor, hover look | V-093 |
| Tab through | Tab, Shift+Tab | focus in document order with a visible ring | V-094 |
| Screen reader reads | platform | roles, names, values, states | V-094 |
| Zoom, direction, motion | host settings | layout follows | V-095 |
