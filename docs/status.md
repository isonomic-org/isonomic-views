# Status

What is built, newest first. Every deviation from the kickoff brief is stated here.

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

## 2026-11-14 · Playground (views-playground) and the Milestone 0 gate

Built: `cargo run -p views-playground` with the source on the left (edits re-render live), the
view on the right, diagnostics with line and column below, four corpus examples, and "Replay as
a stream", which feeds the current source in six characters every 16 ms. An offscreen test
renders the playground; its screenshot was looked at.

Gate, as measured on the build machine (Linux, release build, Mesa software renderer):
`cargo xtask report` draws a 641-node view in 11.3 ms (parse 1.2, evaluate 1.2, build 0.9,
layout and paint 8.0) against a 16.7 ms frame, and streams it at 0.88 ms per node against
1 ms. The per-node margin is thin because each chunk re-parses the whole source.

Deviations:
- No macOS CI job. CI runs on Linux; the Mac build is the same code but is not exercised in CI.
- The pull requests carry the issue briefs (Context, Acceptance criteria, Files in scope, Out
  of scope) in their descriptions instead of separate GitHub issues.

## 2026-11-14 · Corpus and xtask

Built: 49 corpus views (calculators, forms, dashboards, explainers, trackers, quizzes) that
together use every component, every chart type, all three scopes and all eight actions;
corpus tests (every view validates with no warnings; every prefix of every view parses and
complete nodes keep their IDs; patches reproduce the map; a one-line edit gives exactly one
visible patch); and `cargo xtask` with `screenshots` (every view, light and dark, offscreen),
`report` (timings), `guide` (authoring guide and JSON Schema into `target/generated/`) and
`deps` (the headless crates' dependency allow-list and a scan for network, file, process and
environment access). Every screenshot was looked at before this was opened.

Deviations:
- The corpus comes before the playground in the PR order, because the playground's examples
  are corpus files.
- Screenshots render text with the font the Linux machine has, not the font on a Mac, so
  glyphs differ slightly from what a Mac shows.
- `Cargo.lock` was not committed in Milestone 0 (it is over the 20 KB limit). It is committed
  from Milestone 1 on; see the entry above.

## 2026-11-14 · Renderer (ui, views-gpui)

Built: the `ui` crate, the only place GPUI Kit is named (pinned `=0.9.1`); `ViewPane`, a
component that takes a source whole, streamed or as edits and renders it with real kit
components; a keyed reconciler that keeps component state (input text, slider, select, date
picker, selected tab, open sections) per node ID and loop instance; mapping of tones, palette,
spacing, radii and class utilities onto the theme; a frame clock that cuts a slow frame at the
render budget; a visible placeholder for unknown tags; headless rendering for screenshots and
timings. Tests (offscreen, real components): a slider move changes the dependent Stat in the
same frame; two panes over one store share `shared` and keep their own `local`; typed text and
the slider keep their state entities across an edit elsewhere; every streamed prefix renders
and the slider keeps one ID; a slow view is cut by the time budget; an unknown tag shows a
placeholder.

Deviations:
- The slider test sets the slider's value and emits its change event, rather than simulating a
  pointer drag; the drag itself is the kit's code.
- Charts have their appear animation turned off; animation is out of scope for this milestone.
- `Kbd` key caps are drawn from theme tokens, because the kit's `Kbd` only takes keys known at
  compile time.
- The headless crates are the workspace's default members, so `cargo test` alone needs no GPU;
  CI runs the whole workspace with rendering on Mesa's software Vulkan driver.

## 2026-11-14 · Catalog, schema, guide and validator (views-catalog)

Built: catalog 0.1 with 42 components (each with typed props, events, accessibility role,
allowed children and an example); design tokens (tones, palette, spacing and size steps,
heights, icons); the class-utility subset (layout and spacing, token values only); a JSON
Schema for the tree form; a plain-text authoring guide generated from the catalog; and a
validator that checks tags, placement, children, props, literal values, classes, bindings,
actions and every name and function used, with "did you mean" hints. Diagnostics serialize
as JSON (`code`, `severity`, `message`, `span`, `node`, `hint`).

Deviations:
- Two sub-tags beyond the brief's list: `Tab` (inside `Tabs`) and `Section` (inside
  `Accordion`), so each page or section is ordinary markup with its own children.
- The icon list is the part of the component library's icon set that its default asset bundle
  embeds (64 names). Other names render as a neutral square rather than nothing.
- The generated guide and schema are produced by `cargo xtask guide` into `target/generated/`
  and are not committed; the tests check they come from the catalog.

## 2026-11-14 · State and actions (views-runtime)

Built: the three scopes (`local` per viewer; `shared` behind the `SharedStore` trait, with an
in-memory store; `data` read from the host), a reactive cache keyed by node, prop and loop
instance that records the state paths each value read, so a write drops only overlapping
entries; `For` frames that map loop variables back to stored items, so `bind={it.done}`
writes the right list item; the eight actions; and the `Host` trait, whose every method denies
unless the host grants it. Expression errors, denied requests and failed actions become
diagnostics. Tests: a slider write re-evaluates exactly one binding; two viewers share
`shared` and keep their own `local`; the default host denies data, query, call, open and
images; state survives a document update.

Deviation: `shared` changes reach other viewers when they call `sync()` (the renderer does at
the start of each frame), not by push. A collaborative store can notify later without changing
the trait.

## 2026-11-14 · Node map, IDs and patches (views-ir)

Built: lowering from markup to a flat node map; stable IDs by aligning each re-parse against
the previous map (explicit keys, then a weighted longest common subsequence over content
fingerprints, then identical subtrees out of order); patches (insert, remove, move, set_prop,
set_text, set_meta) with minimal moves; apply; hard limits on nodes, depth, source, text,
lists, expression steps and render time; `Artifact` for create (append) and update (edits that
must each match exactly once, all or nothing). Tests: every prefix of a sample keeps the IDs of
complete nodes and patches reproduce the map; a one-line edit gives one visible patch; 400
random edits round-trip through patches; each limit.

Deviation: patches carry a sixth kind, `set_meta`, for source spans and completeness. It
changes nothing on screen and `Patch::is_visible` filters it out; without it the map and the
patched map would drift apart.

## 2026-11-14 · Streaming parser (views-markup)

Built: an iterative, linear scanner that returns a tree for every input. Incomplete tag names,
attributes, expressions and closing tags at the end are held back; open tags are closed;
malformed input becomes diagnostics with byte spans; nesting is bounded at 128. Tests: every
prefix of a sample, malformed input, incomplete constructs, a 30,000-case fuzz.

Deviation: the parser knows two tags. `Markdown` and `Code` keep their line breaks, and `Code`
content is literal (no tags, no expressions), the way HTML treats `pre` and `script`. Without
it, code samples would need every brace escaped.

## 2026-11-14 · Formula language (views-expr)

Built: lexer, parser (depth-bounded, incomplete-aware errors), values, bounded evaluator with a
step budget, list, text, date, aggregate and formatting functions, lambdas as arguments,
dependency extraction, action sequences. Tests: unit, behaviour, 20,000-case deterministic
fuzz of parser and evaluator.

Deviations:
- Formatting is English-only (`1,234.50`, `$`, `Nov 14, 2026`). Locales come with the host.
- Dates have no time of day or zone in this milestone.

## 2026-11-14 · Step 0

Repo created (private, README). Connector push works. GPUI Kit 0.9.1 renders offscreen on Linux
with Mesa's software Vulkan driver; screenshots were looked at. The shared workflow repo
`isonomic-org/.github` does not exist yet and the connector cannot write workflow files.

Deviation: CI runs a self-contained `ci.yml` in this repo until the shared workflow exists.
Switching is a one-line change (see docs/PROGRESS.md).
