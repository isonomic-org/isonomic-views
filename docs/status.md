# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-10 · A search field in contained lists, list icons checked, touch through gesture recognition, alt text for refused pictures

- Added: the lists of a `Combobox` and of a multiple `Select` in a contained pane have a
  search field above their options, as the window's own combobox list has. It takes the
  focus when the list opens and starts empty each time; what is typed narrows the options to
  those whose label holds it, in any case and without the spaces around it
  (`contain_search.rs`), and the keys start on the first option left, not on one already
  chosen. Up and Down move along the options left, Enter picks the one the keys are on (a
  choice of several stays open; with no option left it picks nothing, keeps the list open
  and goes no further), Escape closes; Space, Home and End stay in the field. While a search
  is typed the "No choice" row is hidden, and with no option left the `empty` text shows
  under the field. The field has no right-click menu, like every text field in a contained
  pane. Escape or a press on the pane beside the list gives the focus back to the button
  that opened it. Deviation: a multiple `Select` in the window has no search box (the
  library's own list), so only the contained one searches.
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

## 2026-12-10 · Public API made safe to grow

- Changed: every public enum that may gain variants is `#[non_exhaustive]` (values,
  expressions, markup nodes and attribute forms, node kinds, severities, patches, edit and
  host errors, replies, tones, field problems, prop types, categories, utility classes), so
  a match outside its crate needs a `_` arm. Inside the workspace the renderer, the
  playground and the tests have one; an unknown patch makes `Runtime::apply` take the whole
  map, and an unknown markup node or attribute form is reported by the builder as
  `unknown-markup` (new code, a warning) and ignored. Each such arm says it is a deliberate
  fallback.
- Changed: structs a host builds (`Limits` of both crates, `Time`, `Edit`, `FixtureHost`)
  are `#[non_exhaustive]` and made with `Default` or a constructor and `with_*` setters;
  structs a host reads (diagnostics, documents and nodes, `Ask`, `HostImage`, `Request`,
  `SlotRequest`, runs, chart data, catalog entries, `style::Tokens`) are `#[non_exhaustive]`
  with their fields still public. New constructors for tests: `Node::new`, `NodeData::new`,
  `Request::new`, `SlotRequest::new`. Docs, the demo app, the playground and every test use
  them.
- Changed: the pane's hooks for tests and the report (counters, element IDs, `table_view`,
  `field`, `ringed`, `month_year`), the types only they return, `views_gpui::fixtures` and
  `Runtime::evals` are `#[doc(hidden)]`.
- Left exhaustive, closed by nature: `UnOp` and `BinOp` (the language's operators),
  `PropValue` (literal or expression), `Trend` (up, down, flat), `Appearance` (light or
  dark), and the plain records `Span`, `Position`, `Page`, `Sort` and `Inst`. `Chain`,
  `Frame`, `Artifact`, `Runtime` and the stores already have private fields. The renderer
  helpers `views-runtime` exports (formats, keys, chart scales, rules) keep their API.
- README: a "Stability" section. The semantic versioning applies to the git release tags.
- Changed: the minimum Rust version is the pinned toolchain, 1.98, inherited by every crate.
- Spec pages that name the hidden hooks (`hover_id`, `link_look`, `ringed`, `fixtures`) say
  they are test hooks outside the stable API.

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

## Forms, cut frames, crossed bounds and moved cards (9 December 2026)

Form rules and submit, a cut frame that keeps its rows' state, crossed bounds, a disabled
`SegmentedControl`, charts whole at once, comments and moved cards are in
[status-v1-11.md](status-v1-11.md).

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
