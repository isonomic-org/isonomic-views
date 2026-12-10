# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-10 · A search field in contained lists, list icons checked, touch through gesture recognition, alt text for refused pictures

- Added: the list of a `Combobox` in a contained pane has a search field above its options,
  as the window's own combobox list has. It takes the focus when the list opens and starts
  empty each time; what is typed narrows the options to those whose label holds it, in any
  case and without the spaces around it (`contain_search.rs`). Up and Down move along the
  options left, Enter picks the one the keys are on (a choice of several stays open), Escape
  closes; Space, Home and End stay in the field. While a search is typed the "No choice" row
  is hidden, and with no option left the `empty` text shows under the field. The field has
  no right-click menu, like every text field in a contained pane. Deviation: a multiple
  `Select` keeps its list without a search field, in a contained pane as in the window,
  whose multiple select has none either; only the combobox searches.
- Added: the validator checks the `icon` of each item record in a `List` whose `items` are
  written as a constant, like `items={[{title: "A", icon: "nope"}]}`: an unknown name is a
  `bad-value` warning, "items: 'nope' is not a known icon", with the hint an `Icon name`
  gets. A warning, since the list still draws the item with its usual marker. An empty or
  computed name is not checked there.
- Added: a picture in a `Markdown` body that the host refused (or whose bytes are no
  picture) shows its alt text in muted type, where the picture would be, read out as an
  image with that name. The library's text view has no fallback of its own for a picture
  that fails, so the pane claims such pictures with a Markdown extension of the text view
  and draws the alt text itself; the body is still drawn as written, and nothing is
  fetched. Deviation: a refused picture written as an HTML `<img>` tag still draws nothing.
- Tests: touch through the window's own gesture recognition. Raw finger events go in as the
  platform reports them: a finger that goes down presses nothing until it lifts in place, a
  finger that travels is a scroll and presses nothing, and a finger resting past the long
  press time still taps when it lifts. The long press waits on the test clock, which only a
  test moves (no real timer, no wall clock read in the tests). The recognition itself reads
  the wall clock for the gap between two taps and the speed of a finger, and offers no way
  to give it another clock; each case has one tap at most and a scroll presses nothing at any
  speed, so those readings cannot change what the cases see.
- Tests: `crates/views-gpui/tests/contained_search.rs`, `crates/views-gpui/tests/touch_gestures.rs`,
  `crates/views-catalog/tests/list_icons.rs`, a case in `crates/views-gpui/tests/markdown.rs`.

## 2026-12-09 · Fields: rings, the text limit, names, segmented controls and ratings

- A field with an error draws the library's danger ring on `NumberInput`, a one-choice
  `Select` and `DatePicker` (one day, a range, a day and time), as text fields, time
  pickers and tag inputs already did. The library's combobox (a `Combobox`, a `Select` with
  `multiple`) has no invalid look, so the pane draws the same ring around it, and around the
  opener button of a select, combobox or date picker in a contained pane
  (`style::invalid_ring`). `ViewPane::ringed` tells a test which controls the last frame
  ringed. Deviation: the library tells assistive technology nothing of the invalid state,
  and the ring itself is checked through `ringed`, not in pixels (screenshots do not run on
  every machine).
- No field or action stores a text longer than the text limit (16 KB): `write_bind` and the
  storing actions cut every text in the value to its first 16 KB on a character boundary
  (`Runtime::fit_text`, `views_runtime::cut_text`) and leave a `limit-text` warning; a text
  field shows and holds at most the limit, also when state from outside the view is longer,
  and `onChange`, `onSubmit`, `onFocus` and `onBlur` get the cut text. Deviation: a typed
  letter at the limit is dropped without a warning, since nothing new is stored.
- Every control kind has a test that its label is its accessible name, now also each `type`
  of text field, a date range and a date-and-time picker, a field with help and an error,
  and more controls in a contained pane.
- A `SegmentedControl` whose value is none of its options draws no segment chosen, so a
  required one that a form counts as empty looks empty.
- `Rating`: a digit sets that many stars (above `max` sets `max`, 0 clears); the arrows,
  Home and End are the library's. Decided and documented: a press on the current value
  does not clear it but lowers it by one (a press on a lit star sets one below it). A value
  is shown rounded half away from zero within 0 to `max` (3.5 shows 4, -1 shows 0, 99 shows
  `max`) and never written back. Deviation: the hover preview is the library's and is
  checked only for storing nothing; its lit stars are not read by a test.
- Tests: `crates/views-runtime/tests/text_limit.rs`, `crates/views-gpui/tests/field_rings.rs`,
  `crates/views-gpui/tests/rating.rs`, more cases in `crates/views-gpui/tests/names.rs`.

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

## Crossed bounds and moved cards (9 December 2026)

Crossed computed bounds, a disabled `SegmentedControl`, charts whole at once, comments between
expressions and moved cards are in [status-v1-11.md](status-v1-11.md).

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
