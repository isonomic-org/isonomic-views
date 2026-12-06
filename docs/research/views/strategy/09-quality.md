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

## V-112 Security posture

- Keep a short threat table in `SECURITY.md` terms: what a hostile view can try (flood
  notices, requests, timers, questions; trick a reader into confirming; exfiltrate through
  `open` targets or `query` arguments; hang the frame) and which limit or host rule stops
  each. The floods are the open items: strategy V-005 and group 6.
