# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Inline tags in more places

- Added: `Callout` takes text, `{expressions}` and the six inline tags as one paragraph, drawn
  as `Text` draws it (links through the host, the link tokens over the tone's colour). Its
  title and text join the window's selection in their place, the title on its own line;
  `select-none` on the callout leaves both out. Role `note`; the callout reports its plain
  text.
- Added: a `List` with children draws them as each item's text, in place of the record's
  `title`, with `item` and `index` in scope (`Runtime::list_frames`); a link in an item runs its
  actions with that item. A table `Column` of text and inline tags is one paragraph per cell,
  on the row's frame; a value holding markup is shown as written.
- Added: `Title` (only in a `Card`) and `Label` (only in a `Stat`) take the place of the plain
  `title` and `label` props, with inline tags (`Label` without `Link`). One each; with one the
  prop is `ignored-prop` (new code); a `Stat` needs one of the two.
- Added: `Badge` and `Button` take the style tags (`Children::Styled`, `STYLE_TAGS`,
  `$defs/styled`); a `Link` inside, also inside a style tag, is `invalid-child`. Their labels
  are styled text that is not selectable; a styled button is named by its plain text.
- Fixed: a followed link marks only the table row of its own loop instance, and the next
  press anywhere clears the mark, so a link followed outside a row never swallows a later
  row click at the same point.
- Changed: `Children` is `#[non_exhaustive]`.
- Fixed: with two paragraphs holding links on a view, a press on the first one's link was let
  go by the second paragraph's release-outside handler, so the link was never followed; each
  paragraph now lets go only of its own link. A table row ignores the release that followed a link
  in one of its cells, so the link does not also click the row (stopping the event there would
  leave the window's own press handling half done).
- Deviations: the library's alert takes its message only as a string or a markdown text view,
  so the engine draws the callout itself in the alert's layout and tone colours
  (`style::callout_colors`; the icon sits 2 px lower than the alert's 5 px, from the spacing
  scale). The library's tag does not shrink, so a long badge keeps its width and is not cut
  with an ellipsis (as before). List items take their template from the List's own children,
  as a `Column` does, instead of a separate item tag. A `Title` is drawn in the card's header
  with no heading role of its own, as the `title` prop was. To make room in the schema, the
  props every element accepts are written once (`$defs/class`, `$defs/key`, referred to by
  `$ref` from each component) and the `key` description is shorter: 245,055 bytes of the
  262,144-byte budget.
- Tests: `crates/views-catalog/tests/inline_places.rs` (each place validates; a `Link` in a
  badge, button or label is `invalid-child` once; other elements stay `invalid-child`; a
  column mixing components and inline tags; `Title` and `Label` rules; `item` scope; every
  prefix of the new corpus view is checked without a panic; catalog, schema and guide agree),
  `crates/views-runtime/tests/list_items.rs` (frames per item, runs from the template not the
  value, the List's ID while streaming), `crates/views-gpui/tests/inline_places.rs` (selection
  order and text of each place, `select-none`, links followed in a callout, a list item and a
  table cell without a row click, two linked paragraphs, badge and button labels, the new
  corpus view `rich-labels` streamed 7 characters at a time). Tests that compare window
  pictures do not run on this machine (the renderer stops with an illegal instruction); they
  run in CI. The existing callout picture tests in `overlay_props.rs` are among them.

## 2026-12-09 · The runtime takes a change as patches

- Changed: after a streamed chunk, a replaced source or an edit, the view pane no longer
  copies the whole node map into the runtime. `Runtime::apply(next, patches)` copies only the
  nodes the patches name (with the parents whose child lists change and everything under a
  removed node), drops the parsed formulas, cached values, diagnostics and repeated-key
  warnings of removed nodes only, re-checks the action lists of the nodes it copied and asks
  the host only for the data names those nodes read. `Runtime::set_doc` stays the full path
  and gives the same result. The work is that of the patches, plus copying the child list of
  each parent they touch (a row added to a list of 700 copies that list once) and the map's
  list of diagnostics.
- Changed: the runtime keeps its parsed formulas and cached values per node, so the entries
  of a removed node go without a sweep over the others.
- Added: `Runtime::doc_work` (hidden; for tests) counts the nodes and table entries document
  updates looked at. One row streamed into a view of over 2,000 nodes costs `apply` 10 and
  `set_doc` about 3,500.
- Left as before: the artifact still keeps its own map, so the runtime's map is a second copy
  that `apply` keeps in step (one clone per touched node, not one per change); merging the
  root's starting records still compares them in full when the root's start is evaluated, and
  requests still waiting are checked one by one. Patches that do not lead to the new map are
  caught only when the maps then differ in size; the whole map is taken then and
  `Runtime::fallbacks` (hidden; for tests) counts it. Builds with debug assertions also
  check that the maps are equal, so wrong patches that keep the size fail in tests.
- Tests: `crates/views-runtime/tests/patches.rs` (every corpus view streamed one character
  at a time and every line removed, swapped and put back, plus one edit: map, diagnostics,
  state, data, every value and the number of evaluations equal those of `set_doc`; a starting
  field added by patches is merged; one streamed row and one removed row of a view of over
  2,000 nodes stay within a few units of work per patch while `set_doc` passes 2,000;
  patches that do not fit fall back to the whole map; no fallback while streaming or
  editing); `crates/views-runtime/tests/patch_scenarios.rs` (requests waiting when their
  node leaves, action-list syntax errors fixed, broken and removed, a formula changed on the
  same node, repeated keys, a denied data name on the view as a whole);
  `crates/views-runtime/tests/patch_random.rs` (60 mixed changes per corpus view and seed
  under tight limits). The existing stability and state tests pass unchanged.

## 2026-12-09 · 1.0.0-rc.5

- Every crate is at 1.0.0-rc.5; `CHANGELOG.md` has its section, with a Breaking entry for
  the failed `Effect::Host` of an answer at once that cannot be stored. The sections for
  1.0.0-rc.4 and 1.0.0-rc.3 moved to `docs/changelog-1.0.0-rc.4.md`.
  `docs/integration.md` pins the tag `v1.0.0-rc.5`.

## 2026-12-09 · Forms: a pattern rule, own words, values as the event, pending submit, shared reset, lines on leave, focus on the first wrong field

- `pattern` on a `TextField` or a `TextArea`: `digits`, `letters`, `alphanumeric`, `slug` or
  `phone`, each a single pass over the text (`views_runtime::pattern_holds`); any other
  name is a `bad-value` in the validator and asks for nothing at run time. Deviation: a
  fixed list only; there is no pattern language.
- `messages` on every field that takes `error`: the author's words for a rule, keyed by the
  prop that sets it (`{required: "Tell us your name."}`); blank words give the standard
  line. `Runtime::field_line` gives the line; the pane shows it.
- `onSubmit` of a `Form` gets the fields' values as `event` (`Runtime::form_values`): each
  value under the last part of its bind path; disabled fields are left out. Deviation: when
  two fields end in the same name (fields of `For` rows among them) the first keeps it;
  there is no `name` prop and no list of rows.
- While a request started by a form's `onSubmit` waits (`Runtime::form_pending`), the form
  takes no submit and its submit buttons are drawn busy and disabled. A request never
  answered keeps it pending until a cancel, the host timeout, a newer request of the name
  or the form leaving the view ends it (`crates/views-runtime/tests/form_pending.rs`).
- `resetShared` on a `Form`: a reset also puts fields bound to shared state back to what
  the view declared. Without it shared state is left alone, as before.
- A text field, text area or number field the reader changed and then left shows its
  broken rule before any submit; a field only visited shows nothing; a reset forgets the
  visits, also of the field that has the focus. Deviation: other controls show theirs
  only after a stopped submit.
- A stopped submit puts the focus in the first field that stops it
  (`Runtime::form_first_problem`). Deviation: only a text field, a text area or a number
  field takes it; other controls leave the focus where it was, and nothing scrolls it
  into view or opens the tab around it.
- Tests: `crates/views-runtime/tests/form_submit.rs`,
  `crates/views-gpui/tests/form_visits.rs`, a pattern case in
  `crates/views-catalog/tests/field_props.rs`.

## 2026-12-09 · A cut frame keeps its rows' state and says where it was cut; only `ui` names the library

- Fixed: a frame cut by its budget dropped the state of the loop rows it skipped (in a list
  of 30 text fields, 7 kept theirs), so text typed in a row past the cut was lost. A cut
  frame now keeps the state of the rows it skipped, and drops only that of rows a list it
  reached no longer holds, so a view cut on every frame does not hold the state of rows that
  left; a whole frame drops the state of every row not drawn, as before. Picture and value
  warnings of skipped rows follow the same rule.
- Added: a cut frame gives the writer a `limit` warning on the first node not drawn,
  "drawing took longer than 50 ms, so this node and the rest of the view are hidden" (or
  "the view built more than 10,000 elements, …"), with a hint to draw less at once. It goes
  with the next whole frame.
- Deviation: the time limit stays the 50 ms guard of `Limits::max_render_us`, with the count
  of elements as the budget that cuts the same on every machine; a host that wants 8 ms sets
  `max_render_us: 8_000`, as the tests do.
- Added: `cargo xtask deps` fails when a package other than `ui` names the component library
  or the framework, in code (a crate path, `use`, `extern crate`) or as a dependency in a
  `Cargo.toml`, anywhere in the workspace: sources, tests, examples and the tools. The names
  are read from the dependencies of `crates/ui/Cargo.toml` and what they depend on directly
  in `Cargo.lock`, so the check names no package itself.
- Changed: the frame budget, its clock and its notice moved from `pane.rs` and `render.rs`
  into `crates/views-gpui/src/budget.rs`.
- Tests: `crates/views-gpui/tests/budget_cut.rs` (on a clock the test moves: the drawn texts
  are a prefix, the notice and the warning on the first text not drawn; the next frame whole;
  a fast frame not cut; a cut by the count; 30 rows keep their field state and typed text
  through a cut; on a view cut every frame, rows that leave the list take their state); `xtask/src/names_tests.rs` (paths, aliases, `extern crate`, grouped `use`
  and manifests found; comments, strings and longer names left alone; names read from a
  manifest and lock file; general crates such as `serde` never forbidden; the repository
  passes).

## 2026-12-09 · Crossed bounds told while drawn; a disabled `SegmentedControl`; charts whole at once

- Added: a `NumberInput` or `Slider` whose `min` and `max` are computed and cross, like
  `min={local.lo} max={local.hi}` with `lo` above `hi`, now gives a `bad-value` warning on the
  node, "max: min 10 is above max 1", while the control is drawn: one per loop row, gone once
  the bounds are in order again or the control is hidden. Constant bounds stay the validator's
  warning, told once. The control still swaps the bounds meanwhile, and takes input between
  them; nothing fails.
- Fixed: `SegmentedControl disabled` was drawn and taken as enabled. Every segment is now
  drawn disabled, and presses and keys change nothing and run no `onChange`; the cursor over
  it is the arrow. The focus timer example keeps its length fixed while it runs.
- Charts drawn by the library keep their appear animation off; tests now hold it: a chart
  asks for no next frame after its first, and its first frame is the same picture with motion
  reduced or not.
- Tests: `crates/views-gpui/tests/crossed_bounds.rs` (writing and stepping between crossed
  bounds, the warning once for constants, the warning for computed bounds coming and going);
  `crates/views-gpui/tests/field_limits.rs` (a disabled `SegmentedControl` beside an enabled
  one); `crates/views-gpui/tests/cursors.rs` (the arrow over its segments);
  `crates/views-gpui/tests/chart.rs` (no frame asked for; the first frame the same picture
  with motion reduced or not, a case that captures the window and runs in CI).

## 2026-12-09 · Comments between expressions add no space; moved cards keep their IDs

- Fixed: a comment directly between two expressions or two inline tags read as a space
  (`{1}<!-- c -->{2}` read `1 2`). A comment right after an element or an expression (no
  whitespace between) now joins that node's span, as a comment inside text joins the text,
  so the gap the runtime reads as a space is whitespace only. `{1}<!-- c -->{2}` reads `12`;
  `{1}<!-- c --> {2}` still reads `1 2`. Deviation: the span of such a node covers the
  comment after it. A streamed view sends that wider span as a `set_meta` patch when the
  comment arrives after the node was finished, so streaming ends with the same map as a
  full parse. At the top level, where nothing reads the gaps, a comment joins no span.
- Fixed: identical siblings that moved lost their IDs when matching by place claimed them
  first: two cards swapped across a fixed sibling were rewritten in place, a reversal
  removed and inserted cards, and random orders lost cards. Alignment now matches identical
  finished subtrees right after keys, wherever they moved (as many as possible in order,
  then the rest in order, so twins keep their order), and only then aligns the rest by
  place. Of the in-order sets of identical subtrees, the one that leaves the most of the
  rest in order wins, so a sibling edited into a copy of another keeps its place. Such a card
  keeps its ID and arrives as a move. Streaming and edit stability are
  unchanged (their tests pass as they were). The alignment moved to `build/align.rs`.
- The test of every order of five keyed cards also checks that each key keeps its ID and
  that the moves are as few as the order allows.
- Tests: `crates/views-ir/tests/moves.rs`, `crates/views-runtime/tests/comment_gap.rs`,
  `crates/views-ir/tests/replay.rs`, two streamed sources with comments in
  `crates/views-ir/tests/stream.rs`; the scanner's span check allows comments after an
  expression.

## Unfinished formulas and the text cursor (9 December 2026)

Unfinished formulas and lambda names, the text cursor over every text field and the hover and
pressed looks are in [status-v1-10.md](status-v1-10.md).

## Timers, requests, heading levels and click selection (9 December 2026)

Timers hidden between frames, requests that follow the newest of a name, heading levels and
word and block selection by clicks are in [status-v1-9.md](status-v1-9.md).

## Edits that merge state, playground checks, form control names, 1.0.0-rc.4 (9 December 2026)

Edits that merge state at every depth, the playground and tool checks, every form control
named on its own node and 1.0.0-rc.4 are in [status-v1-8.md](status-v1-8.md).

## Popups inside the pane, icon labels and list icons (9 December 2026)

Popups that stay inside the pane, icon and slot labels read out, list icons and table default
columns are in [status-v1-7.md](status-v1-7.md).

## Form controls, layout, menus and Markdown through the host (9 December 2026)

Form control steps and changes, every palette name and class kind in the corpus, view files
on Windows, end-to-end runs, layout containers, menus through branches and Markdown links and
pictures through the host are in [status-v1-6.md](status-v1-6.md).

## The edges of 9 December 2026 and 1.0.0-rc.3

Function and clock edges, state size limits, diagnostics that wait for a streaming node, the
component library from git, formula, state, host, timer, catalog and markup edges and
1.0.0-rc.3 are in [status-v1-5.md](status-v1-5.md).

## The first fixes of 9 December 2026 and 1.0.0-rc.2

No panics in sorting and date arithmetic, markup and edit edge cases, number formats and
rounding, action paths and the text limit, tests of catalog validation, keyed siblings as
fixed points and 1.0.0-rc.2 are in [status-v1-4.md](status-v1-4.md).

## The demo app's end-to-end run, stress tests, request ends (8 December 2026)

The end-to-end checks of the demo app and their fixes, the stress and integration tests,
requests that cancel and time out, the source cut while streaming, negative `slice`
positions, the accordion's border, argument counts and menu items in the schema are in
[status-v1-3.md](status-v1-3.md).

## Formula chains, key presses and tests of the built surface (8 December 2026)

Long formula chains, crossed bounds, streamed props and accessible names, key presses with
hover and focus, and the tests for the built surface are in [status-v1-2.md](status-v1-2.md).

## Charts, value formats, layout and the host API (8 December 2026)

Charts with several series, sparklines, value formats and a progress ring, `Stack` and grid
layout, and the host API with the demo app and 1.0.0-rc.1 are in
[status-v1-1.md](status-v1-1.md).

## Tables, a palette color and days with a time (7 December 2026)

Tables a reader sorts and pages, `ColorPicker` palette colors, `CodeInput`, `MonthPicker`
and days with a time of day are in [status-forms-3.md](status-forms-3.md).

## Form controls, second part (6 and 7 December 2026)

`Form` with one submit, a reset and rules, select several and the combobox, and time of
day, a range of days and typed tags are in [status-forms-2.md](status-forms-2.md).

## Form controls, first part (4 December 2026)

Radio groups, ratings, field types, help on every control, the cursor audit, `Else`, four
text functions and that day's review fixes are in [status-forms-1.md](status-forms-1.md).

## Parity steps 2 to 4, first parts (29 November 2026)

Pending and error state of requests, `onLoad` and Enter to submit, `today()`, `now()` and
timers, and help text, the required mark and error text on fields are in
[status-parity-3.md](status-parity-3.md).

## Parity step 2 (29 November 2026)

Notify and confirm, `Dialog`, `Popover` and `Menu`, Markdown in the text selection and the
library pin of that day are in [status-parity-2.md](status-parity-2.md).

## Parity step 1 and the takeover (25 to 29 November 2026)

Line clamp, text selection, images, inline text, the gap list, the full icon set, `Slot` and
the takeover entries are in [status-parity-1.md](status-parity-1.md).

## Milestone 1 (14 and 15 November 2026)

The build log of those two days (the shared CI workflow, UI tests on the main thread,
incremental streaming, the move to Isonomic UI) is in
[status-milestone-1.md](status-milestone-1.md).

## Milestone 0 (14 November 2026)

The entries for Milestone 0, with their deviations, are in
[status-milestone-0.md](status-milestone-0.md).
