# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Markup values, comments in text and patches that replay

- Changed: an unquoted attribute value ends at whitespace, `>` or the closing `/>`, so a path
  or URL (`href=a/b`) is one `unquoted-value` error and no longer leaves a stray attribute. A
  value with no name (`="x"`, `={a b}`) is one `bad-attribute` error over all of it. An empty
  or blank expression value (`min={}`) is left out with an `empty-expression` warning. Only
  space, tab, line feed, carriage return and form feed collapse in text; an ideographic space
  is kept. Tests: `attributes.rs` and `hostile_bytes.rs` in views-markup, `bad_values.rs` in
  views-ir.
- Changed: a comment inside text is skipped and the text goes on after it as one node, so
  `ab<!-- c -->cd` reads `abcd`, a comment next to an inline tag or an expression adds no
  space, and whitespace between two comments stays one space. Read text is trimmed of ASCII
  whitespace only, so ideographic and no-break spaces at its ends are kept
  (`comment_gap.rs` in views-runtime).
- Changed: the `index` of an insert or move is read against the child list as it stands when
  the patch is applied (right after the previous new sibling), so keyed reorders with several
  moves replay to the new order; a removed parent whose child moved elsewhere is removed after
  that move. `Doc::from_json` refuses a map whose keys, root, parents or children disagree.
  Tests: `replay.rs` and `map_json.rs` in views-ir.
- Not built: a comment between two expressions or inline tags (`{1}<!-- c -->{2}`) still
  reads as a space, since the node map does not tell a comment from whitespace there. Moved identical siblings
  that same-tag matching by place has already claimed (a swap across a fixed sibling, a
  reversal of distinct cards) still keep their IDs by place, not by content.

## 2026-12-09 · State, host, timer and catalog edges

- `Timer` reads `every`, `repeat` and `running` written as text; a pause written between
  frames holds before that frame's run; a one-shot timer that has run frees its place under
  `MAX_TIMERS`. A loop variable named `$clock` no longer stands in for the host's time.
- A denied data name keeps its `host-denied` diagnostic through edits and streaming; a later
  dialog grant clears the refusal warning; a title-only question is shown to the host by its
  title; a `query` or `call` that fails at once by its own error drops the rest of the list;
  an own write to `shared` picks up another viewer's earlier change.
- The node limit is reported once per cut, in a full build and while streaming alike.
- Nearest-name hints are not offered for names of one or two letters.
- Not changed: per-row cache precision inside `For`, keyed stored paths for `For` items,
  per-field `shared` sync, the nested merge of new state fields, and the validator checks of
  `every` and `repeat` constants. Tests: `timer_edges.rs`, `host_state_edges.rs`
  (views-runtime), `node_limit.rs` (views-ir), `hints_roots.rs` (views-catalog).

## 2026-12-09 · Formula language and function edges

- Number literals, the names a formula reads, index access, equality, arithmetic, cut input
  and the limits are pinned by `language_edges.rs`; `round`, `floor`, `ceil`, `sqrt`,
  `clamp`, `startsWith`, `text`, `sortBy`, `reverse`, `merge` and `coalesce` at null, NaN,
  infinity, wrong types and large inputs by `function_edges.rs`, both in views-expr.
- Changed: a number literal too large for a double is a parse error, not infinity. A number
  shown as text keeps its shortest form up to ten decimals (`1234567.891`). `rows['0']` on
  a list reads item 0, as `set` and `bind` write it. Comparing lists or records costs a step
  per item. A cut `=`, `&`, `|` or `!` at the end, and a cut lambda parameter list, are
  incomplete. `clamp` keeps `lo` on a reversed range and lets NaN through. `round`, `floor`
  and `ceil` never give -0. `coalesce` stops at the first value that is not null.
- Not built: a loop variable named after a state root (`local`, `shared`, `data`,
  `request`) hides it inside the loop with no diagnostic. `sqrt` of a negative number stays
  NaN, as the spec says.

## 2026-12-09 · The component library from git

- `crates/ui` takes Isonomic UI from git at the commit in `UI_REF`
  (`https://github.com/isonomic-org/isonomic-ui`), not from a path next to the repository. An
  app depends on `views-gpui` and `ui` from git at a tag and, when it builds the library from
  its own checkout, adds one `[patch."https://github.com/isonomic-org/isonomic-ui"]` stanza;
  `docs/integration.md` says how. `cargo xtask deps` checks that `UI_REF` and the rev agree.
- `cargo xtask scratch-host` writes an app next to the repository that takes Views from git at
  the current commit with that patch, and checks that one patched copy of the library is
  linked; `--build` also compiles it. CI runs it. It needs the network (git and crates.io),
  so it is a task, not a test.

## 2026-12-09 · Diagnostics: streaming, a cap per code, positions, a published list of codes

- `validate` holds back a catalog diagnostic on a node of the open path (the nodes the end of
  the source is still inside) until it is complete, so a half-written attribute, text or child
  does not flash an error; no prefix of a corpus view raises one. An element closed by an
  ancestor's closing tag is reported. `check` and the new `validate_complete` hold nothing
  back; `validate_artifact` holds back only while the artifact streams (`is_streaming`), and
  the viewer pane uses it, so a source given whole, replaced or edited shows everything.
- `views_ir::cap` folds one mistake repeated past 10 of its code into the first, ending
  `(and N more like it)`, and keeps at most 10 of a code, the last `and N more like these`.
  The validator and `Runtime::diagnostics` return capped lists. Two tests that counted 11 or
  more identical diagnostics now count one with its count.
- `Diagnostic::position(src)` and `end_position`, and `views_ir::position`: 1-based line and
  column in characters. `markup::line_col` now treats `\r\n` as one break and a lone `\r` as
  one, and no longer counts the `\r` as a column.
- `views_ir::CODES` lists the 43 codes with their meanings; the node map page and the
  authoring guide list them, and tests check every emitted code against it. The guide's
  `Slot` entry says maps, media players and embedded pages are a `Slot`.
- Spans are tested over streamed prefixes of the corpus, with multi-byte text and CR LF, past
  the source limit and after an edit removed the node.

## 2026-12-09 · State size limits and the edges of actions

- Stored state is bounded whole: every list and record in a write, and each scope's values
  and text (`Limits::max_state_values`, `max_state_text`, `max_record_fields`, read with
  their defaults from older saved limits). A write past a limit stores nothing and leaves a
  `limit-state` diagnostic.
- A path through a number, a text, a true/false value or a date is refused; through null it
  makes records. After an edit, writes follow the stored value and `reset` the new start.
- `toggle` on a value that is not true, false or null, `append` and `remove` on one that is
  not a list or null, `remove` below position 0, a blank `open` and too many arguments are
  refused. `action_arity` is shared with the catalog's checks.
- A `query` or `call` that fails before it reaches the host now drops the rest of its list,
  as one that fails at the host does, and an answer too big to store fails its request with
  a reason in `request.NAME.error`; other failed actions let the list go on, as before.

## 2026-12-09 · Function and clock edges

- Text functions count Unicode scalar values, never bytes, and do not group them as a reader
  sees them; `upper` and `lower` use the full case mapping. Empty finds and separators, null
  arguments, the `isEmail` rule, truthiness, division by zero, equality and ordering of mixed
  kinds, date edges and the clock at the reader's midnight and at +14:00 and -12:00 are
  written in `docs/spec/expressions.md` and pinned by `text_edges.rs`, `truthiness.rs` and
  `date_edges.rs` in views-expr and `clock_edges.rs` in views-runtime.
- Changed: a clock set back keeps the wait each running timer and request timeout had left,
  measured from the last time known; before, a timer waited until the time caught up. A
  request's timeout counts from the time of the frame it started in, not the host's time. A
  `$clock` offset that is not a finite number reads as UTC. The rows of `len`, `split`,
  `replace` and `isEmail` in the functions table say what they do at their edges.
- Not built: an offset outside the real range (-12:00 to +14:00) is taken as given.

## 2026-12-09 · 1.0.0-rc.2

- Every crate is at 1.0.0-rc.2; `CHANGELOG.md` has its section, and `docs/integration.md` a
  first part on pinning a release: this repository at its tag next to the component library
  at the commit in `UI_REF`, with `views-gpui` as a path dependency.

## 2026-12-09 · Keyed siblings as fixed points

Fixes #140.

- Matching old and new children in order now treats keyed children, matched first, as fixed
  points for the old open element: among matchings that score the same, one that does not
  pair it across a keyed child, or with a finished child that finished old children of the
  same content can take, wins. `<View><Col key="a"></Col><Col>` edited to
  `<View><Col></Col><Col key="a"></Col><Col>` keeps the open `Col`'s ID, and the added `Col`
  gets a new one; before, the added one took it. Lists without a keyed child, finished
  children and a source that only grows are matched as before; an unkeyed child between
  keyed ones that swap, and a finished child that moves past a keyed one, keep their IDs.

## 2026-12-09 · Tests of catalog validation at its edges

- `crates/views-catalog/tests/validation_edges.rs`, `validation_actions.rs` and
  `validation_robust.rs`: the root and its version, literal checks per prop type, class words,
  constant `lines`, names in nested loops and lambdas, bind paths, placement through any
  depth, the shape and argument counts of action lists, every prefix of a broken view, limits,
  threads, and a schema whose every reference resolves and follows the catalog.
- The JSON Schema wrote the universal `key` over a component's own `key`: `Table`'s row key
  got the wrong description, and `Column`'s `key`, a text prop, became expression-only, so a
  written `key="name"` failed the schema. A component's own prop now wins, as
  `Component::prop` already found it.

## 2026-12-09 · Action paths, the text limit, strict dates, skeleton lines, class numbers

Fixes #68, #72, #74, #77, #81, #82, #87 and #91.

- Actions: a whole scope (`set(local, 5)`, `toggle(local)`, `append(shared, 1)`) is not a
  path, and a write through a list position that does not exist (`local.items[9]`, a removed
  loop item) or a name on a list (`local.items.name`) stores nothing. Each gives
  `Effect::Error` and an `action` diagnostic instead of replacing the scope or reporting
  `Effect::Set`. `set_state` and two-way binding refuse the same paths. `reset()` with no
  path still restores all local state.
- A loop variable named `local`, `shared` or `data` stands for its item for writes as it does
  for reads (and for what its bindings depend on); over computed items it is not writable.
- An action list that does not parse records an `expr-syntax` diagnostic on the node; it
  goes when the list next runs or a new document fixes or removes it, and a new document
  with another syntax error there names that one.
- A list or record turned into text by a function (`text`, `upper`, `padStart`, `split`,
  `indexOf`, `join`, `+`, ...) is built only up to the text limit, and text a function
  builds past `max_text` and past the longest text it was given is a size error (`upper`
  that grows, long `formatDate` patterns, `plural`, `currency`, `replace` that grows, known
  before it is built). A long host text passed on at its length (`coalesce`, `first`, `max`,
  `trim`, `replace(t, 'a', 'b')`, `t + ''`, `join([t])`, `repeat(t, 1)`) is not refused.
- `date(text)` reads exactly `YYYY-MM-DD`: no sign, no short parts, no further digit after
  the day. A time after the day is still ignored.
- The 1 to 10 `lines` range applies to `Text` and `Heading` only; `<Skeleton lines="12">`
  validates (the renderer draws 1 to 12).
- Class numbers are plain tokens: `gap-+3`, `p-03`, `w-008` are `bad-class`.
- Tests: `crates/views-runtime/tests/write_paths.rs`,
  `crates/views-expr/tests/text_limit_dates.rs`, `crates/views-catalog/tests/lines_numbers.rs`
  and the unit test in `crates/views-expr/src/bounded.rs`.

## 2026-12-09 · Number formats, rounding, `num`, aggregates with nulls, number props

Fixes #62, #64, #66, #83, #85, #86, #88, #89 and #90.

- `number`, `currency`, `percent` and `round` round by one rule, so they always agree: the
  shortest decimal text of the number, the one Rust's `{}` prints, is rounded a half away
  from zero (`number(2.5)` is `3`, `currency(0.125)` is `$0.13`, `round(1.45, 1)` is 1.5,
  `round(1.005, 2)` is 1.01). `round` of a number too large to
  scale gives the number back instead of infinity.
- `compact` takes the unit of the rounded value (`compact(999999)` is `1M`), and shows
  infinity as `∞` and `-∞`; `currency` keeps the sign of negative infinity (`-$∞`).
  Deviation: `T` is the largest unit, so a value that rounds to 1000T or more stays in
  trillions (`compact(999999999999999)` is `1000T`).
- `num(text)` is null for text not written as digits, including `NaN`, `inf`, `infinity`,
  and for a number too large to hold (`'1e400'`).
- `min`, `max` and `avg` of several values skip a null first value as they skip one
  elsewhere. `merge(5, {a: 1})` names the number, not the record.
- A `Number` prop written as `NaN`, `inf`, `infinity` or `1e400` is `bad-value`; the
  `TagInput` `max`, `CodeInput` `length` and `lines` checks report such a word once, and a
  word in a binding (`max={inf}`) only as an unknown name. The renderer reads such text
  as no value.
- Tests: `crates/views-expr/tests/numbers.rs`, the unit tests of `numbers.rs` and
  `format.rs`, `crates/views-catalog/tests/number_literals.rs`; the ignored `compact` test
  in `stress.rs` runs again.

## 2026-12-09 · Markup and edit edge cases

Fixes #61, #63, #65, #67, #70, #71, #73 and #78.

- `apply_edits` counts overlapping places: `aa` in `aaa` is `Ambiguous { count: 2 }`. The
  count is linear in the source and the find.
- An element that is not closed yet keeps its ID when a sibling of the same tag is added or
  removed before it: an old open node prefers a new node it could have grown into (same
  finished children, text that continues its text, and same props once its opening tag
  was complete) over one that only has its tag, and a new open node is never identical to
  a finished one. While the source only grows the earliest such node still wins, as before.
- `apply` ignores a `Move` of an unknown node, a `Move` to an unknown parent or into the
  moved node itself, and an `Insert` under an unknown parent, so a patch list replayed out of
  step leaves no dangling child or unreachable node.
- `&nbsp;` in text stays U+00A0 and does not collapse; so does a literal no-break space
  (U+00A0, U+2007, U+202F), which used to collapse too.
- A self-closing tag past the nesting limit, or inside a tag that is ignored for it, is
  ignored with `too-deep`, as the same tag with a closing tag is.
- An expression closed by the wrong bracket (`{a)}`, `{max(a, b]}`) is dropped with a
  `wrong-bracket` error, together with a `}` that follows the wrong bracket, and the rest of
  the document is parsed. Brackets are now matched by
  kind, so `{f(a]}` is caught as well. In an attribute, the attribute is dropped.
- An opening tag cut by the end of the input spans its name and complete attributes in the
  tree, and so do its open ancestors, as `Stream::cut` shows it; `Stream::open_end` gives
  that end. `consumed` is unchanged.
- Attributes are de-duplicated with a hash map, so a tag is read in linear time in its
  number of attributes; a unit test counts name comparisons.
- Tests: `crates/views-markup/tests/edges.rs`, `crates/views-ir/tests/edges.rs`, the unit
  tests in `crates/views-markup/src/scan/attr.rs`, and the stress test for overlapping finds,
  no longer ignored.

## 2026-12-09 · No panics in sorting and date arithmetic

Fixes #60, #69, #76 and #79.

- `sortBy` uses an order that is total on any keys: numbers, text, dates, true/false, then
  other values, each kind in its own order, with null and NaN keys last either way. Before,
  keys that could not be compared counted as equal, which is no consistent order, and the
  sort panicked on lists of about 21 items or more, in release builds too.
- Dates a formula makes stay between 0001-01-01 and 9999-12-31: `date(y, m, d)`, `addDays`,
  `addMonths`, `date + n`, `date - n` and `today()` give null outside that range and for NaN
  or infinite counts. `daysBetween`, `date - date` and `weekday` work in floating point or
  reduce first, so no date a host passes in can overflow them either. Before, huge numbers
  panicked in a debug build and wrapped to a wrong date in a release build.
- Tests: `crates/views-expr/tests/no_panics.rs` and the unit tests of `date.rs`.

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
