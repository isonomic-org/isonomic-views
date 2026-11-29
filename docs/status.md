# Status

What is built, newest first. Every deviation from the kickoff brief is stated here.

## 2026-11-29 · Notify and confirm actions (#38)

Parity step 2a, the first part of overlays and feedback.

- Runtime: `notify(text, tone?)` and `confirm(text | {title, text, ok, cancel, tone})`.
  `confirm` holds the rest of the action list until `Runtime::answer`; the list keeps its loop
  variables and `event`. `Host::notify` and `Host::confirm` deny by default; a refused
  `confirm` runs nothing after it. At most 3 notifications per list, 240 characters each, one
  open question per view.
- Validator (`validate/actions.rs`): both actions, a tone constant outside the list
  (`bad-value`), an unknown field of `confirm`, and a `confirm` that nothing follows
  (warning). Every action's argument count is now checked (`bad-action`).
- Renderer (`overlay.rs`): a notification in the window's list; the question as an alert
  dialog. Enter agrees; Cancel, Escape or any other close declines.
- Screenshots can be taken after a press with the window at a fixed height
  (`<name>.drag`). New corpus views `team-members` and `profile-saved`.

Deviations from the brief in #38:
- The caps are constants in `views-runtime` (`MAX_NOTICES`, `MAX_NOTICE_CHARS`,
  `MAX_LABEL_CHARS`), not fields of `Limits`, so the stored form of `Limits` is unchanged.
- The library's alert dialog does not close on a press outside it, so that way of declining
  does not exist.
- A notification past the cap is dropped without a diagnostic.

## 2026-11-29 · Text cut to a number of lines (#36)

Parity step 1d, the last part of step 1.

- Catalog: `lines` on `Text` and `Heading` (1 to 10); `expandable`, `more` and `less` on
  `Text`; the `line-clamp-N` class (1 to 6) for any element. A constant `lines` out of range
  is a `bad-value` error; a computed one is checked when drawn and means no clamp.
- Renderer (`clamp.rs`): the text is cut with an ellipsis. An expandable text that was cut
  gets a link under it that opens and closes it; a text that fits gets none.
- New corpus view `reading-list`.

Deviations from the brief in #36:
- The framework cuts by the total width of N lines, not line by line, so the last line can
  end a little short of the edge.
- The words of the link are a control's label and are not part of a selection.
- `expandable` is on `Text` only; a clamped `Heading` cannot be opened.

## 2026-11-29 · Selecting and copying text (#34)

Parity step 1c. A reader drags across the text of a view and copies it, as on a page.

- Renderer (`select.rs`): `Selectable`, styled text that joins the window's text selection.
  `Text`, `Heading`, inline paragraphs, `Code`, `Stat`, `List`, `Card` titles and `Table` cells
  draw with it. One drag runs across blocks; copy gives the text in reading order with a
  line break between blocks. A drag gives the view the focus so the copy shortcut works.
  Text cut to fit with an ellipsis is selected and copied as it is drawn.
- Pointer: a text cursor over selectable text, a hand over a link. Links inside a sentence
  no longer use the framework's click ranges: a press and release on the same link follows
  it unless text was selected on the way. Hover and pressed looks are unchanged.
- Catalog: `select-none` and `select-text` class utilities, for a subtree.
- Screenshots: a `<name>.drag` file beside a corpus view holds a pointer drag made before
  the shot. New corpus view `selected-text`. The table moved to `table.rs`.

Deviations from the brief in #34:
- Selection is turned off with a class, as on a page, not with a `selectable` prop.
- `Markdown` was selectable on its own before and is not now. The library numbers its text
  by paint order and ours by the renderer's count, and the two cannot be mixed from outside
  the library, so copied text came out in the wrong order. A request is with the library.
- A press on a button or another control clears the selection.
- Cells of one table row are copied on separate lines, not separated by tabs.
- `Callout` text and the language label of `Code` are not selectable.

## 2026-11-29 · Images (#32)

Parity step 1b. A view can show pictures: `<Image asset="cover" alt="..." />`. The host
resolves the name; a view still cannot name a URL or a file.

- Catalog: `Image` with `asset`, `alt` (required), `fit`, `ratio`, `height`, `rounded` and
  `caption`. `Avatar`'s `asset`, which was accepted and ignored, is now drawn and may be an
  expression.
- Runtime: `Runtime::image` asks `Host::image` once per name and keeps the answer. A URL, a
  data URL or a path as a name is refused before the host is asked, also when it is computed.
  Bytes over 8 MB are refused.
- Renderer (`image.rs`): the format is read from the bytes; decoding runs off the frame. A
  placeholder with the alt text stands in for a picture that is denied, missing, not an image
  or broken.
- The screenshot and playground host carries six sample images, generated as SVG text.
  New corpus view `image-gallery`. Headless rendering waits for decoding before it captures.

Deviations from the brief in #32:
- Without `ratio` or `height` a picture is as wide as its container; a small picture is
  scaled up. A width of its own is on the gap list.
- The alt text is shown in the placeholder but not yet exposed to assistive technology; that
  comes with the accessibility step.
- TIFF and ICO are not recognised.

## 2026-11-29 · Bold, italic, code and links inside a sentence (#30)

Parity step 1a. `Text` and `Heading` now take inline tags next to text and `{expressions}`:
`Strong`, `Em`, `Underline`, `Strike`, `Mono` and `Link`. They nest, and the whole sentence
wraps as one paragraph.

- Runtime: `Runtime::runs(node, frame)` gives the content as styled runs (`Run`, `RunStyle`);
  `text()` is the same runs joined, so every caller sees the same words. Runs are merged,
  trimmed and bounded by the text limit.
- Catalog: five new components and the children policy `Inline`; `Link` takes inline
  children too. Validator: a style tag outside text is `misplaced`, another element inside
  text is `invalid-child`, and so is a `Link` inside a `Link`. Guide and schema follow.
- Renderer (`inline.rs`): one styled text element per paragraph. A link inside it shows the
  pointer cursor, is underlined at rest, darkens its underline under the pointer and fades
  while pressed, in the same steps as the library's own link. A click runs `onClick` or asks
  the host to open `to`. Text without inline tags is drawn exactly as before.
- New corpus view `inline-text`; a live test clicks through a sentence with two links.

Behaviour changes, both towards what HTML does:
- A line break next to an expression or a tag now leaves one space. `Total:⏎{x}` used to give
  `Total:40` and gives `Total: 40`. No corpus view changed its text.
- Whitespace alone between two children separates them: `{first} {last}` on two lines and
  `<Strong>a</Strong> <Em>b</Em>` keep their space.

Deviations from the brief in #30:
- `Callout` still takes plain text only: the library's alert accepts a string, not an
  element. Inline tags in `Callout`, `Badge` and table cells stay on the gap list.
- `Mono` changes the font and draws no background, because a background on a run of wrapped
  text does not sit evenly on the line.
- A link inside a sentence is reached with the pointer only; keyboard focus for it comes with
  the accessibility step. A `Link` on its own with plain text is still the library's link.
- Hover and pressed looks are not in the screenshots, which are taken without a pointer.

## 2026-11-29 · Gap list against HTML blocks

`docs/parity.md` lists, area by area, what an HTML block can do, what a view can do today and
what is missing, with what stays different on purpose and an order of work in eleven steps. No
code changes.
## 2026-11-29 · Catalog icons widened to the library's whole set (64 → 2,380)

The catalog's icon list is now the component library's icon set: 2,380 names, one per line in
`views-catalog/src/icons/*.txt` (three files, each under the size limit), read through
`icons()` and `is_icon`. `tokens::ICONS` is gone. The renderer's 64-line table is replaced by a
lookup built from the library's own list, so a catalog name is the library's file name for the
icon; hosts register the library's whole icon set (`ui::assets::AllAssets`).

- The authoring guide lists 151 common names (`COMMON_ICONS`) and says every name of the set
  is accepted, so the prompt stays short. `cargo xtask guide` also writes the whole list to
  `target/generated/icons.txt`.
- A wrong name now comes back with up to four near names: the closest spelling, then names
  that share a word (`trash-2` → `trash-can`).
- The JSON Schema holds the list once (`$defs/icon`) instead of once per icon prop.
- New corpus view `icon-set` shows the common names.
- Fixed: the playground registered no asset source, so it drew no icons at all, including the
  ones inside the library's own controls. It now registers the whole set.

Tests: every catalog name has a library icon; the library's set equals the catalog plus a
counted 334 icons left out, so a change in the library's set fails a test until the lists are
brought up to date; the list is in byte order with no repeats; hints; the schema.

Deviations: 334 library icons are left out on purpose: brand and product marks (this
repository names no other product), and two icons whose drawing does not match their name.
Embedding the whole set adds about 11 MB of SVG to a host's binary. This replaces the 92-name
branch `feat/icons`, which was never merged.
## 2026-11-29 · Licence stated in the README

The README now states the licence, GPL-3.0-or-later. LICENSE, every Cargo.toml and every
source header already said so. No code changes.

## 2026-11-29 · Slot: content the host draws (issue #23)

Built: a catalog component `Slot` (display; props `name` (literal, required, never a URL),
`height`, `label`; no children). `Host` gains `slot(name)`, denied by default; `FixtureHost`
grants names added with `with_slot`. `Runtime::slot` returns a `SlotRequest` (node ID, loop
instance, name) or records `host-denied`. In the renderer, a `SlotContent` set on the pane draws
granted slots; until it returns an element a skeleton keeps the space, and a denied slot shows a
notice. `ViewPane::slots_shown` lists the slots drawn in the last frame. New corpus view
`meeting-notes` (one granted slot, one denied).

Tests: the runtime denies by default and grants only named slots; a live test checks the host
draws only the granted slot and receives the same request after an edit elsewhere.

Deviations: the slot's `label` is not yet exposed to assistive technology, because the
renderer has no accessibility layer yet; it is kept in the node for when it does.
## 2026-11-29 · Isonomic UI moved to current main

`UI_REF` moves from `5cdf134` (14 November) to `881f9dc`. Isonomic UI now ships IBM Plex
fonts and IBM Carbon icons; the component `IconName` keeps its earlier variant names, so the
catalog's 64-name icon table in `style.rs` and the theme reads behind `Tokens` compile
unchanged, and `Cargo.lock` needs no change. fmt, clippy, every test, `xtask deps` and
`xtask screenshots` pass on Linux; all 98 screenshots were checked by eye, light and dark.
The `ci` workflow, run by hand on `main` before this change, was green on macOS as well.

Not done here: widening the catalog's icon list to the library's full Carbon set (a catalog
change, one table line per name).

## 2026-11-29 · Records the 25 and 26 November changes

These changes were made outside the build log and are recorded here after the fact.

- #13 (shared CI) merged with two more commits: the macOS job runs only when the `ci`
  workflow is started by hand (`workflow_dispatch`), to stay within the Actions budget, and
  the toolchain is pinned to 1.98 in `rust-toolchain.toml`, the version isonomic-ui is
  formatted with (`cargo fmt --all` also checks the sibling path dependency). Pull requests and
  pushes run Linux only.
- #17 merged: the UI tests that create a platform run on the main thread (entry of 15
  November below). #18 is closed.
- #20: licence GPL-3.0-or-later, copyright and SPDX lines on every Rust file, `SECURITY.md`.
- The repository and isonomic-ui are public.
- #21: `ci.yml` calls this repository's own copy of `rust-ci.yml`, because a public repository
  cannot call a workflow kept in a private one. The copy is kept identical to the SDK's.
- #22 (a third-party security review workflow) was closed unmerged.

## 2026-11-15 · CI runs the shared workflow

`.github/workflows/ci.yml` calls `isonomic-org/.github`'s `rust-ci.yml` (the master session's
#13): fmt, clippy and tests on Linux and macOS with all features, `cargo xtask deps
screenshots` on Linux with the screenshots uploaded, and the shared file-size and name checks.
This replaces the repository's own jobs and settles #10 (macOS).

Deviations:
- Isonomic UI is now a path dependency on a checkout next to the repository, at the commit in
  `UI_REF` (still `5cdf134`), instead of a git dependency. The shared workflow's `ui: true`
  checks it out there with the `UI_DEPLOY_KEY` secret, as the Desktop and Capsule repos do for
  the SDK; it has no way to fetch a private git dependency. `.github/ui-access.sh` is gone, and
  every cargo command now needs the sibling checkout (README). `Cargo.lock` only lost the
  library's git source lines.
- The shared workflow runs clippy and tests without `--locked`; `cargo xtask` still passes it.

## 2026-11-15 · UI tests run on the main thread

The two test files that create a UI platform (`views-gpui/tests/live.rs`,
`views-playground/tests/offscreen.rs`) now have their own `main` (`harness = false`) and run
their tests one after another on the main thread. macOS refuses to create the platform on the
standard harness's worker threads; this is what the shared CI's macOS job needs. `cargo test`
still runs them, and a name filter still works for `live`.

## 2026-11-15 · Streaming re-parses only what is new (Milestone 1, issue #8)

Built: `views_markup::Stream` keeps the scanner's state between chunks and scans again only
from the start of the construct the previous end of the source cut off; `parse` is a stream
fed once. In views-ir, `Artifact::append` keeps, for each open element, its node and how many
of its final children are lowered, so a step lowers only what the parser finished since the
last one, updates the open elements and the text still being written, and emits patches in
`diff` order. Complete subtrees are never revisited or re-aligned. Any change that is not text
added at the end still re-parses in full, then rebuilds the streaming state.

Tests: at every step of streaming each corpus view in random chunks (also under tight limits
that cross the node, depth, text and source limits), the map and the patches equal a full
re-parse aligned against the previous map, no node is removed or moved, and no step falls
back. A stream fed in random chunks shows the same markup tree as `parse` at every step.

Measured (`cargo xtask report`, Linux, release build, 24-byte chunks):

| View | Per streamed node | Worst chunk | Before |
| --- | --- | --- | --- |
| 641 nodes | 5.2 us (target 300) | 58 us (target 1,000) | 794 us per node, worst 2.7 ms |
| 2,000 nodes | 5.3 us | 103 us | not measured |

Deviations and notes:
- To make streaming and the full re-parse agree, the full re-parse changed in three ways.
  Only a complete old node counts as an identical subtree (an incomplete one could equal a
  later sibling and hand it its ID); ties in the alignment go to the earliest pairs; and
  children whose keys did not match by key still take part in the in-order alignment unless
  both have keys that differ. Before, a chunk that finished one element and repeated its
  content could move IDs to the wrong sibling. Edits of complete views are unaffected except
  in ties.
- Text running to the end of the source is now `complete: false` (it was always true), and
  `<!` or `<!-` at the end is held back as a possible comment instead of being reported as a
  stray `<`. The patch format is unchanged.
- One case falls back to a full re-parse: a duplicate `key` attribute that rewrites a node's
  key while its tag is still being written. `Artifact::full_reparses` counts fallbacks.
- The issue calls the report's view "the 500-node view"; it has 641 nodes.
- The 2,000-node view draws in 24.2 ms on the software renderer (layout and paint 14.7 ms),
  over the 16.7 ms frame. The issue sets no frame target for it; the 641-node view draws in
  7.4 ms.

## 2026-11-14 · Isonomic UI replaces GPUI Kit (Milestone 1, issue #12)

Built: `crates/ui` now re-exports `isonomic-ui`, pinned to commit `5cdf134` of its main
branch; no file names gpui-kit any more. Every theme read in the renderer goes through
`style::tokens` (a `Tokens` struct), and catalog icon names map to the library's `IconName` in
one table, `style::icon`, with a test that every catalog icon has an entry, so a later theme or
icon change touches only `views-gpui/src/style.rs`. `Cargo.lock` is committed, seeded from
Isonomic UI's own lockfile so shared dependencies resolve to the versions it tests, and CI
builds with `--locked`. CI fetches the private library over SSH with a read-only deploy key
(`UI_DEPLOY_KEY`), set up by `.github/ui-access.sh`. Every test passes, and all 49 corpus views
were rendered light and dark on the new library and looked at.

Notes:
- The switch needed no source changes beyond `ui`: the renamed fork keeps the kit's paths
  (`ui::component`, `ui::base`), token names and icon file names. The refactor into `Tokens`
  and the icon table is what keeps the next change to one file.
- Screenshots now use the fonts Isonomic UI bundles, so the Linux fallback-font deviation
  below no longer applies.
- The catalog still allows the same 64 icons. Isonomic UI embeds more; adding names is a
  catalog change plus one line each in the icon table.
- `Cargo.lock` is over 20 KB and is pushed with git from Omar's Mac, as agreed with the master
  session; source and doc files stay under 20 KB, and CI now checks that.

## Milestone 0 (14 November 2026)

The entries for Milestone 0, with their deviations, are in
[status-milestone-0.md](status-milestone-0.md).
