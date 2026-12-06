# Strategy: quality (V-091 to V-100)

References: [../references/09-quality.md](../references/09-quality.md). Tests:
[../qa/09-quality.md](../qa/09-quality.md).

## Order

1. Guards that cost little: raw-value scan, contrast test, baselines (V-091, V-092, V-114).
2. Accessibility (V-094), step 7 of `docs/parity.md`: keyboard first, then the tree.
3. Performance: measure, then virtualize (V-097).
4. Direction, zoom, reduced motion (V-095); export (V-096).

## V-091 Tokens only

- **Enforce rule 6 in code**: an xtask check (`cargo xtask tokens`) that scans
  `crates/views-gpui/src` except `style.rs` for colour constructors, pixel and duration
  literals above a tiny allow-list (0 and 1), and for the theme's and icon set's names
  (rule 5). Scan `corpus/` for bracketed values and hex colours too. Run it in CI beside
  `deps`.
- **Tone and palette by expression**: an unknown word at run time falls back to neutral and
  leaves a diagnostic on the node; never passes text through to a colour parser.
- **Prefixes**: `hover:`, `focus:`, `dark:` stay rejected (states and themes are the
  library's job); `sm:`, `md:`, `lg:` arrive with V-057.

## V-092 Light and dark

- **Contrast test** (R-09-05): a unit test in `style.rs`'s module computing the contrast of
  every text token on every surface token it is used on, in both themes, against 4.5 to 1
  (3 to 1 for large text and non-text marks), with the exceptions listed by name. The pairs
  are finite because views can only use tokens.
- **Theme switch while open**: dialogs, menus, popovers and toasts re-read tokens each
  draw; add one UI test that switches the theme with each open.
- Chart series colours: check each `chart-N` against the surface, and neighbours against
  each other for distinguishability (not only contrast).

## V-093 Cursors and states

- Library requests: register rating stars and the date picker's field for lookup so
  `tests/cursors.rs` covers them.
- Extend the test to focus-visible (ring after Tab, no ring after a click) per control.
- New components in this sweep (`Column` headers, reorder handles, split dividers, legend
  entries) each add a row to the cursor test when they land: hand, grab, resize.

## V-094 Accessibility

Three layers, in this order, because each is useful alone.

1. **Keyboard**. Every control reachable by Tab in document order and operable by the
   pattern in R-09-08. Known gaps: `Rating` keys (library), links in sentences (strategy
   V-018), "show more" links, tooltips on focus (strategy V-060), table rows (V-070). The
   QA table lists every control with its keys; a control ships only with its row green.
2. **Focus management**. Focus is keyed by `(node ID, instance)` and survives streaming and
   edits (rule 2 makes this possible); it is trapped in dialogs and returned on close
   (strategy group 6); when the focused node is removed, focus moves to the next focusable
   node in document order, not to nothing.
3. **The tree**. Build `AccessNode { id, role, name, description, value, state, children }`
   in views-runtime from the node map, the catalog's roles, `Runtime::text` and the bound
   values. It is headless, serializable and testable as a text snapshot (R-09-27). The
   renderer hands it to the framework's accessibility layer (R-09-10) through the library
   (R-09-11); where a library control already exposes itself, the view's node only supplies
   the name and description. Names: `label`, else text content, else `alt`, else `title`;
   a control with none gets a validator warning.
4. **Live regions**: `notify` announces (assertive for danger); a field's `error` appearing
   announces once; a streaming view is marked busy and announces "updated" at most every
   few seconds of host time, not per chunk.
5. **Validator rules** (R-09-13), as warnings: `icon-button-without-label`,
   `field-without-label`, `heading-skip`, `link-without-text`, `image` alt that repeats the
   asset name.
- **Until the framework exposes a tree on every platform**, layers 1 and 2 and the headless
  tree with its snapshot tests still ship; FEATURES.md row 94 stays partial with the limit
  named.

## V-095 Right to left, zoom, reduced motion

- `Host::settings()` (deny by default: left to right, scale 1, motion on) gives
  `{ direction, scale, reduced_motion }`; the library already carries direction and
  reduced motion (R-09-16).
- **Direction**: rows reverse; `start` and `end` in `align`, `justify`, `Menu align`,
  `Popover align` and `place-*` are logical; `text-left` and `text-right` stay physical and
  gain `text-start`, `text-end`; icons whose name ends in `-left` or `-right` and that mean
  "back" or "forward" mirror (a fixed list in the catalog); sliders and progress fill from
  the start; arrow keys in rows follow the visual direction.
- **Zoom**: the framework's rem size; every size token is in rem already or must become so
  (check `style.rs`); breakpoints (V-057) compare in rem so a zoomed narrow pane goes to
  the narrow layout.
- **Reduced motion**: no shimmer, no spin beyond a static mark, no transitions (V-087), no
  chart animation; one flag read in `style.rs`.

## V-096 Export

- `ViewPane::export(ExportOptions { format: Png | Pdf, scale, theme, width })` renders the
  whole content at a given width offscreen (the headless path, without the hidden window
  where the framework allows), with motion off, the caret and focus ring hidden, overlays
  closed and scroll areas expanded to their content (R-09-20). PDF paginates at block
  boundaries; text stays text where the framework's PDF path allows, else images per page.
  The host asks for it; a view can ask through `print()` (strategy V-086), which is a host
  request and denied by default.

## V-097 Performance

- **Measure first** (PROGRESS item 5): add a `views-report --gpu` run on a real machine and
  record parse, evaluate, build and paint separately for the 2,000-node view, a slider drag
  and a 200-chunks-a-second stream.
- **Then, in order of expected gain**:
  1. Virtualize long `For` loops in scroll areas (strategy V-080; R-09-22, R-09-23).
  2. Retained subtrees (R-09-24, R-09-25): cache the built element of a node whose subtree
     had no patch and no invalidated binding since the last frame. The reactive cache
     already knows which nodes are dirty; the reconciler needs a per-node "clean" bit.
  3. Coalesce streaming: build at most one frame per display refresh however many chunks
     arrive (the pane already redraws per frame; assert that `append` alone does no
     building).
- **Budgets as tests**: `cargo xtask report --check` fails when parse per KB, evaluate per
  binding or build per node regress by more than a set factor on the CI machine, using
  counts (nodes built, bindings evaluated), not wall time, so the check is stable.

## V-098 to V-100 Test estate

- **Hermetic** stays a rule; the fuzz targets (strategy V-001) live outside the workspace.
- **Baselines** (V-114): keep reviewed PNGs out of the repository (size) and store hashes
  plus a perceptual tolerance (R-09-29) in a `baselines.toml`, in the format the library's
  QA harness uses (R-09-30); CI uploads diffs for failures. A person still looks at every
  changed shot (the workflow rule), but unchanged shots no longer need eyes.
- **Corpus per feature**: every catalog component and every state named in the QA files
  (disabled, error, open, empty, loading) appears in at least one corpus view; a test maps
  catalog components to corpus files and fails on a component with none.
- **Streaming replays**: `cargo xtask screenshots --stream N` captures each corpus view at
  N evenly spaced prefixes, so half-written states are reviewed like finished ones.
- **Text snapshots**: an `AccessNode` dump per corpus view checked in as text (small,
  diffable, theme-independent) once layer 3 of V-094 exists.

## V-099 Headless crates

- **Keep**: rules 3 and 4 exactly as they are; this entry only makes the check as strong
  as the rule.
- **Direction** (R-09-32): replace the one list with a list per crate. views-expr may
  name none of the other four; views-markup none; views-ir may name views-markup;
  views-runtime and views-catalog as their manifests say today. Rule 4 then fails in CI,
  not in review.
- **Patterns by syntax, cheaply**: keep the text search but normalise first (strip
  comments and strings, join `use std::{...}` groups), and add `std::thread`,
  `Instant::now`, `SystemTime`, `include_bytes!` and `include_str!` outside `src/icons`.
  Search `tests/` too, for the clock and network patterns only (rule 8).
- **A test for the test**: a unit test in `xtask` feeds the checker a fake graph with a
  forbidden edge and a file with a grouped import, and expects both to fail.
- Nothing to change in the crates themselves.

## V-113 CI hygiene

- **Say what is checked**: rule 10 names three things; the scan checks one. Either the
  rule or the check should move. Proposal: the workflow keeps its hashed-name scan, and
  this repository adds `cargo xtask tidy` (R-09-39) with rules it owns:
  1. account numbers, storage addresses, keys and home-directory paths, from a small rule
     table (R-09-40), over every tracked text file;
  2. the framework's and the component library's names outside `crates/ui` and the
     manifest (rule 5), and theme reads outside `style.rs`;
  3. raw colour, size and duration literals in `views-gpui/src` outside `style.rs` (rule
     6; the scan of strategy V-091);
  4. the size limit for every tracked text file, not six extensions.
- **Third-party names in research** are a decision for the owner (open on the pull
  request of batch 1); a path policy (R-09-41) can express either answer.
- **Pull request text and branch names** are outside any repository check; the workflow
  rule stays a review item.
- Run `tidy` in the existing `xtask:` input (`deps tidy screenshots`); no workflow change
  beyond that one word, so the shared file stays the same in every repository.

## V-114 Visual regression

- As in "V-098 to V-100 Test estate": hashes and a tolerance in `baselines.toml`, in the
  library's format (R-09-30), pictures outside the repository.
- **Compare** with a threshold per pixel and a count of pixels allowed to fail (R-09-42),
  discounting anti-aliased edges (R-09-43). Start strict on the CI machine only (one
  renderer, one font set); a laptop run reports differences without failing.
- **Fixed inputs**: screenshots already use the fixture host; pin its clock to one
  instant so views with `now()` are stable, and fail the run when a font is missing
  rather than falling back.
- **Flow**: CI renders, compares, and uploads three folders (changed with before, after
  and difference; new; removed). A person looks at those and approves by updating the
  entry, with their name and the date, as the library's file does. An unchanged shot
  needs no eyes; the workflow rule "look at every screenshot you ship" then means every
  changed or new one, which should be written into `CLAUDE.md` when this lands.
- **Storage**: approved pictures on a branch that is never merged, or in the media
  store, keyed by the hash in `baselines.toml` (R-09-44).

## V-112 Security posture

- **Write it down**: a "What a view cannot do" section in `SECURITY.md` (the six lines of
  the inventory), followed by the table below, each row with the test that holds
  it. A report can then say which line broke.
- **Host duties**, in `docs/artifact-contract.md`: show the real target before agreeing
  to `open`; show which view asks in every question; rate-limit per view; never let view
  text style itself as host interface.

| A hostile view tries | Stopped by | Open |
| --- | --- | --- |
| Run code or load a location | no such component, action or prop; `url-not-allowed` | none |
| Act without the reader (`call`, `open` from `onLoad` or a `Timer`) | the standing of the list | none |
| Flood notices, questions or requests | the host may refuse each | no engine limit: strategy V-005, V-010, V-065 |
| Win a confirmation with misleading text | the host draws the question | host duty above |
| Send data out in `query` arguments or an `open` target | the host sees every name and argument | no rule for what a host should show |
| Hang the frame or grow without bound | node, depth, list, step and render limits | `local` state has no size limit |
| Costly pictures | 8 MB per asset, decoding off the frame | no limit on decoded pixels (strategy V-028) |
