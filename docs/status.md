# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Markdown links and pictures go through the host

- Changed: a press on a link in a `Markdown` body opens it through `Host::open`, exactly as
  the `open(target)` action does, and through nothing else; before, the text view handed it to
  the system. A refusal is the same `Effect::Host { ok: false }` the app hears and the same
  `action` warning on the node as a refused `open`. A `Link to` goes the same way
  (`Runtime::open_link`); before, a refused one said nothing.
- Changed: a picture in a `Markdown` body (`![alt](name)`, a reference picture, an HTML
  `<img>` from an expression) is an asset name asked of `Host::image`, as an `Image asset` is;
  before, the text view loaded its address itself. A URL or a path never reaches the host
  (`url-not-allowed`); a refusal is `host-denied`; one warning per body. A refused picture is
  drawn as its alt text, with no image element; a granted one from the host's bytes. The text
  view's image source is the pane's, so nothing in a body is ever loaded from an address.
- The body is read with the text view's own options (math on, and a `$$` block holds no
  picture); in HTML a comment, another tag's attribute or the text of `<script>`,
  `<textarea>` and the like holds none, and `src` and `alt` have their character references
  decoded. A refused picture's words are escaped for Markdown even when it was an inline
  `<img>` tag, so an alt such as `[Pay here](doc:x)` stays words, and an empty comment sets
  them apart from text they would join (`![x]![](u)(y)` no longer becomes a picture of `y`).
- Each instance of a body inside a `For` keeps its own picture warning and its own reading;
  both go with the instance. A name is a location in any case, and `file:`, `blob:`,
  `mailto:` and drive letters (`C:/x`) are locations too.
- Checked: `Image` and `Avatar` draw only host bytes by name; `Embed` events, `Slot`, `Code`
  and plain text open and fetch nothing; the "Show more" toggle of clamped text has no target.
- Tests: views-runtime `links.rs` and `image.rs`; views-gpui `markdown.rs` (window tests: a
  granted picture is drawn from the host's bytes, a picture the reading misses is never
  fetched, a body in a `For`) and the unit tests in `src/markdown/scan_tests.rs`.

## 2026-12-09 · End-to-end runs on Linux and Windows

- `.github/workflows/ci-ui-qa.yml` (in place of `views-qa.yml`) runs the demo app's
  end-to-end cases on GitHub's Linux and Windows machines, nightly and by hand, through the
  shared UI QA workflow, and uploads each system's results. It reads no list of machines
  and no key: the component library comes from git at the commit in `UI_REF`, as in every
  other build.

## 2026-12-09 · View files keep line feeds on Windows

- `.gitattributes` keeps every `.view` file at LF line ends, so a Windows checkout holds the
  same source as any other: the demo app's edit case looked for `\n` and found `\r\n`.

## 2026-12-09 · Every palette name, height word and class kind in the corpus

- Added: two corpus views, `sprint-board` and `storage-plan`. With the others the corpus now
  uses all twelve palette names, every height word and every kind of class the authoring
  guide lists. `the_corpus_uses_every_palette_name_height_word_and_class` in views-catalog's
  `corpus.rs` reads the class words from `PATTERNS` (now public), the height words from the
  catalog and the palette names from props and parsed string values, and fails when one goes
  unused.
- Added: `class_layout.rs` in views-gpui measures in a window what these classes draw:
  `gap-x-N`, `gap-y-N`, `px-N`, `py-N`, `pt-N`, `pb-N`, `w-N`, `max-w-N`, `w-full`, `h-N`,
  `h-full`, `grow`, `shrink-0`, `flex-1` with `min-w-0`, the `items-*` and `justify-*` words
  (a class wins over the `justify` prop), `grid-cols-N` with `col-span-N`, `truncate` and the
  inset of `border`. It checks that each text size is taller than the one before and bold is
  wider than normal, and measures the height of a `ScrollArea` and a `Chart` for each height
  word. Text alignment, `text-muted`, backgrounds and radii are not measured; `tokens.rs`
  tests their mapping. The two new views draw without diagnostics in light and dark.
- Added: `cargo xtask deps` reads every source file under `crates/views-gpui/src` and fails
  on one other than `style.rs` that reads the theme or names icons (rule 5), and on a public
  re-export of either from `style.rs`, naming the file and line. Comments and strings are
  left out. Tests: `xtask/src/theme_tests.rs`.

## 2026-12-09 · Form controls: steps, decimal sliders, changes only on a change

- Changed: a `NumberInput` steps by its `step` on a press of its up or down button and on the
  Up and Down keys; before, both stepped by 1 whatever `step` said. A `step` that is not a
  positive finite number is 1. The step is held to `min` and `max` and rounded to the
  decimals of the step (or of the value when it has more, ten at most), so steps of 0.1
  store 0.3 and 0.1 + 0.2 steps to 0.4.
- Changed: a `Slider` stores `min` plus whole steps, or `max`, worked out in 64 bits, so a
  step of 0.1 stores 0.3 and not 0.30000001192092896.
- Changed: confirming the option already chosen in a `Select`, and pressing the segment
  already chosen in a `SegmentedControl` (also when it is written alike, the option 2 and the
  text "2"), no longer writes the value or runs `onChange`.
- Tests for `onChange` of the text fields, number field, switch, slider, select, segmented
  control and date picker (run after the write, once per change, the value as `event`);
  `disabled` of the number field, slider, select, date picker and rating; `min`, `max` and
  `step` of the number field and the slider; a date picker's placeholder; help text and
  errors of the number field, switch, segmented control, radio group, time picker, tag input
  and color picker; a text area's `minLength`; and the editing keys inside a text field.
  Files: `field_changes.rs`, `field_limits.rs`, `field_notes.rs` in views-gpui, `rules.rs`
  in views-runtime. Spec: `docs/spec/renderer-fields.md`.
- Not built: pointer selection, word selection by double press and composition by an input
  method inside a text field are the component library's and are not pinned by a test here.

## 2026-12-09 · 1.0.0-rc.3

- Every crate is at 1.0.0-rc.3; `CHANGELOG.md` has its section, and `docs/integration.md`
  part 0 pins `views-gpui` and `ui` at the tag `v1.0.0-rc.3`, with the component library
  taken from git at the commit in `UI_REF`.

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
