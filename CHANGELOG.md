# Changelog

All notable changes to Isonomic Views. Versions follow semantic versioning; every crate in the
workspace shares one version.

## 1.2.0 (2026-12-30)

- All packages declare 1.2.0. Tag `v1.1.0` still declares 1.0.0.
- `FORM_FIELDS` keeps its original array type. `is_form_field` covers newer controls too.
- The scratch host checks that both the component library and its extra crate resolve once
  from the app's checkout.

- `Code` and Markdown fences share syntax highlighting, four-column tabs, wrapping or
  sideways scrolling, and host-mediated copy (`Runtime::copy_pressed` takes the instance
  frame). Blocks over 500 lines fold to 200. `Code` takes `lineNumbers` and `wrap`.
- Markdown shows HTML literally and never requests images from HTML tags.
- `List` accepts `Item` children instead of `items`, including through `If`, `Else` and `For`
  (`writes_items`). Nested lists vary markers by depth. Lists support `start`, `reversed`
  and accessible row positions. Items take `icon`, `trailing`, `badge` and `onClick`.
- `Math` scales with text and wraps inside `Text`. Reading and copying use the spoken form
  (`INLINE_ATOMS`, `RunStyle::math`, `Runtime::math_words`).
- Formats follow the reader's locale, which the host gives in the new `HostContext`
  (`Host::context`): number and group marks, currency placement and symbols, percent and
  compact units, date order and month and day names, AM and PM, for English, German, French,
  Spanish, Italian, Portuguese, Dutch, Swedish, Polish, Russian, Turkish, Japanese, Chinese,
  Korean and Hindi and some of their regions; any other language is written in English
  (`views_expr::Locale`, `docs/spec/locale.md`).
- `currency` takes its decimals from the ISO 4217 code (`¥5`, `KWD 5.000`), and a `Column`
  takes `currency` for a currency column (default USD).
- A missing number (null or NaN) is an em dash in `number`, `currency`, `percent`, `compact`
  and `plural`, and in a table's number, currency and percent columns, never `NaN`; before,
  the functions gave null and a cell was blank. `formatDate`, `formatTime`, `formatDateTime`
  and `relativeTime` write a missing value as the same dash.
- Plural rules for languages without number and date data (Arabic's `zero`, `two`, `few` and
  `many`, and others), and `many` for whole millions in French, Spanish, Italian and
  Portuguese. Chinese in traditional characters is written in English until it has data.
- A `Stat`'s value and change, a calendar's title and day names, a month picker's months and
  the line under a cut list follow the reader's locale; the line is the new word `list.cut`.
- `plural(n, {one, few, many, other, "=0"})` picks by the locale's plural rules, with `#` for
  the number; `plural(n, one, many)` keeps working and follows the locale's `one`.
- `formatDate` and `formatTime` take the styles `short`, `medium`, `long` and `full`, and text
  in single quotes; the default date is the locale's medium one (unchanged in English).
- `formatDateTime(t, pattern?)` shows a moment in the reader's zone and names the zone when the
  moment was written in another; `relativeTime(t)` writes `3 minutes ago` by the host's
  clock; `compact(x, "long")` spells the unit out (`1.2 thousand`).
- Views read `host.locale`, `host.language`, `host.dark`, `host.timeZone`, `host.textScale`
  and `host.reducedMotion`. The renderer applies the look, text scale and reduced motion the
  host's context asks for, from the next frame.
- The engine's own words (empty states, page buttons, picker prompts, Close, OK, Cancel and the
  like) come from a table the host translates (`HostContext::with_word`, `WORDS`).
- `Chart` kinds `radar`, `radial`, `heatmap` (a row per record, a column per series, cells in a
  sequential palette from the series color, with a scale) and `funnel`; `horizontal` bars;
  `xTitle` and `yTitle` axis titles.
- Charts: a null or missing value is a gap in place (read as "no value"), not a left-out
  record; long line, area and sparkline charts are downsampled per series (500 records,
  keeping extremes and gaps) and scatter charts to 2,000 dots; bars, heat map rows, radar
  spokes, radial rings and funnel stages past their cap draw their first records with a line
  that says so; one series of bars, a line or an area draws on the canvas like several.
- `Limits::max_chart_records` (default 20,000): the records one `Chart` reads; the rest are
  counted and named in a warning.
- Charts draw in from the theme's plot motion (at once with reduced motion), take the keyboard
  (arrow keys walk the points, each read out), and are figures with a summary and a table of
  their records for assistive technology, their numbers in the reader's locale.
- Menus: `MenuGroup` gathers items of a `Menu` or `ContextMenu` under a heading; in a
  contained menu it is read as a group named by the heading, a group inside another stands
  inside it, and the keys pass over the heading.
- Buttons: `variant="link"` (still a button for assistive technology), `label` as the
  accessible name of an icon-only button, `ButtonGroup` for related buttons in a named group,
  and `SplitButton`, a `Button` with its `Menu` opened from a caret. A blank `label` names nothing:
  an icon-only `Button` or `Toggle` with one still gets the `icon-button-without-label` warning.
- `CheckboxGroup` binds the list of the ticked options' values; a press changes only its own
  value and keeps bound values that are no option; a required one needs an option ticked.
- Two written options with one value on a `CheckboxGroup`, `RadioGroup`, `Select`,
  `ToggleGroup` or `SegmentedControl` are a `duplicate-key` warning; a field both `required`
  and `optional` is an `ignored-prop` warning.
- `Slider` takes `vertical`.
- Fields: the help stands under the label, `optional` draws a mark, and `labels` on a `Form` or
  `Field` puts the labels beside the controls, always or from the `md` width. The help or the
  error describes a text or number field and a named group for assistive technology.
- `readOnly` on `Checkbox`, `Switch`, `Slider`, `SegmentedControl`, `RadioGroup`, `Rating`,
  `Toggle`, `ToggleGroup`, `MonthPicker`, `TagInput`, `ColorPicker`, `CodeInput`, `FileInput`
  and `CheckboxGroup`: the runtime refuses writes through the bind of a read-only control and
  runs no `onChange` (`Runtime::read_only`); the pickers show their value as selectable text.
  A read-only `Checkbox`, `CheckboxGroup` box, `RadioGroup` radio and `SegmentedControl`
  segment carries the description "Read only" for assistive technology.
- `disabled` on `Field`, `Form`, `ButtonGroup` and `SplitButton` disables every control inside
  (`Runtime::disabled`), up to a `Dialog`, `Sheet` or `Popover`, and stops a reorderable list
  inside from moving; a disabled `Form` neither submits nor resets.
- Producing views from a model: `views_artifacts::ViewProducer` gives the tool definitions as
  JSON, the system-prompt text with the long or short authoring guide for the tier
  (`Guide::Full`, `Short`, `Fit(bytes)`; corpus examples built in as `GUIDE_EXAMPLE_SOURCES`),
  and `handle(store, name, input_json)` from JSON text to the result's JSON text
  (`docs/producing-views.md`).
- Streamed tool input: `ViewProducer::begin` gives a `ToolStream` that takes a call's raw JSON
  argument fragments cut anywhere (`push`), with the source text each one completed
  (`Progress`), and `preview` draws the call so far: a new view's title and source, or an
  update's edits applied to the stored version as far as they apply (`Progress::id` says when
  an update's view is known). `finish` runs the call; `cancel(store, call, why)` stores nothing
  and answers `error: "cancelled"` with a message for the reason (`Cancel::Stopped`, `Broken`,
  `TimedOut`). A call refused at finish draws as a cancelled one, with `Preview::error`.
- Tool input is read strictly: an object that names a key twice is `invalid_input` with the
  key's path in `field` (at most 200 bytes), so a preview never shows another value than the one stored. An input
  over six bytes per byte of the source limit (twice for `view_update`) plus 64 KiB is
  `invalid_input`; a streamed call keeps at most that, keeps nothing after the closing brace,
  and reads deep nesting and long keys in bounded memory. Source past the limit sets
  `Progress::cut` and `Preview::cut`, and nothing of that text after the cut is shown; an
  update preview longer than the source limit is cut there with `Preview::cut`.
- `views_ir::apply_edits_prefix(source, edits)` applies edits as far as each matches exactly
  once, as `Artifact::apply_edits` matches them, and says how many applied.
- Actions: `increment(path, by?)` counts a number up or down (null counts as 0),
  `insertAt(path, index, item)` puts an item into a list before a position, and
  `if(cond, then, else?)` runs one action or a list of them in its place, so the actions after
  it see what its branch stored and a `confirm` or request inside a branch holds them too.
  The validator checks the actions of both branches.
- Text functions: `title(text)` and `match(text, pattern)`, a small pattern language read in one
  pass with no backtracking (`MAX_PATTERN`, `docs/spec/expressions.md`).
- `readOnly` on `TextField` and `TextArea`: focusable and selectable, not editable. Also on
  `NumberInput` (no step buttons) and on `Select`, `Combobox`, `DatePicker` and `TimePicker`,
  which show their value as selectable text and do not open.
- `onSuccess` and `onError` on `Button` and `Form` run when the last `query` or `call` of a
  list succeeds or fails (`event` is the message); a button whose request waits is busy, with a
  spinner, and takes no press (`Runtime::busy`).
- `Button` takes `loading` and `trailingIcon`.
- `Table`, `List`, `Chart` and a `For` with the new `empty` text draw the `Empty` state by
  themselves when they have nothing to show.
- `Callout` takes blocks as well as inline text, with its `Button`s in a row of actions, and
  `bind` with `onDismiss` for a close button; a danger callout is an alert.
- `Badge` takes `variant="outline"`, a leading `icon`, a status `dot` and `onRemove` for a
  removable tag.
- New components: `Quote` with a `cite` line, `Figure` with a caption and an optional label,
  `Empty` with an icon, a title, a description and an action, and `AvatarGroup` with +N.
  `Avatar` takes a `status` dot.
- Drawings: `Drawing` with `Rect`, `Circle`, `Line`, `Path`, `Caption` and `Group`, every value
  bound to data, colors from the palette and tones only, and shapes that can be pressed
  (`docs/spec/renderer-drawing.md`). New: `MARKS`, `is_mark_color`, and `views_runtime::draw`
  (`parse_path`, `view_box`, `layout_flow`, `layout_tree`).
- Diagrams: `Diagram` with `Node` and `Edge`, laid out headless as a flow, a tree or a sequence,
  down or to the right, with pressable nodes.
- Math: `Math` reads a subset of TeX notation in pure Rust and draws it inline or on its own
  line, with a spoken form for assistive technology (`docs/spec/renderer-math.md`). New:
  `views_runtime::math` (`parse_tex`, `layout_math`, `spoken`, `commands`).
- Embedding in another app: `ViewPane::focus_into` moves focus into the view's first or last
  stop, and `ViewEvent::Escaped` tells the app that Escape was pressed with nothing open, so a
  grid block or an editor block can share its Tab order (`docs/integration.md`).
- The long authoring guide's size budget is 112 KB, room for the components added in this release.
- `Timeline`, `Calendar` and `Board` in the catalog (`docs/spec/renderer-data-views.md`): a
  timeline draws events on a line, a calendar shows a month with events on their days and steps
  between months (kept in `bind`), and a board shows cards in columns that a reader moves by
  dragging or with Alt and the arrows, writing `bind` and running `onMove`. `FollowUps` joins
  the conversation tier: chips that run `onSelect` with the text to send. New:
  `WEEK_STARTS`. The corpus gains views for each, and `stock-editor`, a table edited in place.
  The schema defines the tones and the palette once (`$defs/tone`, `$defs/color`); its size
  budget is 320 KB.
- New components: `Sheet`, a panel from an edge of the pane; `Split` and `SplitPane`, two or
  three panes with handles to drag or move with the keys; `Carousel`; `Gallery`, a grid of
  pictures with a viewer; `Toggle` and `ToggleGroup` (`docs/spec/catalog-panes.md`). A `Sheet`
  ends the form around it, as a `Dialog` does.
- The schema's size budget counts it as compact JSON, as a host ships it.
- Right-to-left views: `dir` on `View`, `Row`, `Col` and `Card`, and `set_direction`,
  `direction` and `Direction` for the app. Rows start at the right, start alignment is the
  right, text is aligned to the right, and arrows that point along the line are mirrored.
- Text scale: `set_text_scale` and `text_scale` multiply every size token and the base text
  size, from 50 to 300 percent (`TEXT_SCALES`).
- Reduced motion: `set_reduce_motion`, `follow_system_motion` and `reduce_motion`. The items
  of a `For` fade in over the theme's motion token, at once while motion is reduced.
- Reordering: `reorder` and `onReorder` on `For`. The reader drags an item to a new place or
  moves the focused one with alt and an arrow key; the new order is written to the list's
  state. `Runtime::reorder`, `Runtime::reorder_failed`, `moved` and `reorder_event`.
  `Tokens` has `text`, the base text size.
- New actions, each only from a press of the reader and through the host, which denies by
  default: `copy(text)` (`Host::copy`, `Effect::Copy`; the renderer writes the clipboard and
  says "Copied to the clipboard"), `download(name, text)` (`Host::download`, `Download`,
  `file_name`), `print()` (`Host::print`) and `ask(text, context?)` (`Host::message`,
  `Message`). `ConversationHost` sends `ask` messages through the new `Conversation::ask` with a
  `SentMessage`; the default refuses. New: `PRESSES` (now also what `views-artifacts` exports),
  `MAX_COPY_CHARS`, `MAX_DOWNLOAD_CHARS`, `MAX_FILE_NAME_CHARS`, `MAX_MESSAGE_CHARS`,
  `MAX_CONTEXT_CHARS`.
- `FileInput`: a button that asks the host for files (`Host::pick_files`, `FilePick`), or takes
  files dropped on it, and stores `{name, size, type, asset}` for each, never a path. `accept`,
  `maxSize` and `multiple`; a later answer goes to `Runtime::files_chosen` or
  `ViewPane::files_chosen`. New: `FixtureHost::with_files`, `FixtureHost::handed`,
  `MAX_FILE_BYTES`, `MAX_FILES`, `takes`, `size_text`, and the code `limit-file`.
- The `saved` scope (`<View saved={{...}}>`): per-viewer state the host may keep between visits
  through `Host::saved` and `Host::save`, with writes held for `SAVE_AFTER` and a cap of
  `MAX_SAVED_BYTES`. A host that refuses makes it like `local`. New: `Runtime::saved`,
  `Runtime::save_now`, `Runtime::keeps_saved`, `FixtureHost::keeping`
  (`docs/spec/runtime-steps.md`).
- `undo()` and `redo()` take back the reader's steps in `local` and `saved`, one press at a
  time; a host request is a boundary and `shared` is never undone. The pane takes cmd with z on
  macOS and ctrl with z elsewhere, and with shift and z or y, outside fields that take typing. New: `Runtime::undo`,
  `Runtime::redo`, `Runtime::can_undo`, `MAX_UNDO`, `Effect::Undone`.
- `<Watch value={...} onChange={...} />` runs actions when a value changes, at most once per
  change; watchers that chase each other stop with `watch-loop`. New: `Runtime::run_watchers`,
  `MAX_WATCH_ROUNDS`.
- `focus(key)` and `scrollTo(key)` name an element by its `key`; the pane moves the focus
  and scrolls the areas around the element, and the pane itself, to show it.
  New: `Effect::Focus`, `Effect::Scroll`, `Runtime::keyed`.
- `random()`, `randomInt(a, b)` and `shuffle(list)` draw, in actions only, from a generator
  seeded by `Host::random_seed` (`FixtureHost::with_seed`). In a shown formula they are
  `random-outside-action`.
- New components: `Pagination`, `Steps`, `Breadcrumb` and `Tree` for moving through content;
  `Facts` with `Fact` rows for labelled values; and `Cite` marks with a `Sources` list, numbered
  by first use (`docs/spec/renderer-navigation.md`). `Runtime::citation`, `Runtime::sources` and
  `Runtime::sources_node` give the numbers; `STEPS_STATES` lists the states of a step. The
  validator reports a `Fact` outside `Facts`, a `Cite` inside a link, a cited source that is not
  listed, and a second `Sources`. The JSON Schema's size budget is now 320 KB.
- Templates: `<Define name="…" params="…">` directly inside `<View>` declares one, and an
  element named like it uses it; the builder puts the template's content there with the
  parameters filled in, and `<Children />` stands for the use's children
  (`docs/spec/ir.md#templates`). New codes `define-name`, `define-param` and
  `define-recursive`. A source with a template is re-parsed in full while it streams.
  `views_expr::rename_free` replaces the free names of a formula.
- Mixed output: `views_markup::Envelope` finds views in a streaming reply of prose and views,
  with `Piece`, `split_message` and `views_in` (`docs/spec/mixed-output.md`).
- Repairs: `views_catalog::repair` makes the safe repairs to a finished source (the fence or
  prose around the view, aliases in `ALIASES`, certain fixes, unknown props, open tags) and
  reports each as a `repaired` diagnostic (`docs/spec/catalog-fixes.md#repairs`).
- Writability: briefs and collected answers in `qa/writability`, scored by
  `views_catalog::score` (`Brief`, `Score`, `Summary`, `PASS_RATE`) and tabled per catalog
  version by `cargo xtask writability`. A component without a brief fails the tests unless it
  is listed in `qa/writability/uncovered.txt`; a new component ships with a brief that passes.

### Changed

What a view written in English shows differently, with no locale from the host:

- `plural` writes the count with group marks: `plural(1234, "seat", "seats")` was
  `1234 seats` and is `1,234 seats`. A negative count picks by its size, so `plural(-1, …)`
  is `-1 seat` (was `-1 seats`). A missing count is `— seats` (was `0 seats`).
- `currency` writes common symbols for more codes: `CNY` `CN¥5.00` (was `CNY 5.00`), `KRW`
  `₩5`, `BRL` `R$5.00`, `MXN` `MX$5.00`, `HKD` `HK$5.00`, `NZD` `NZ$5.00`, `TWD` `NT$5.00`,
  `ILS` `₪5.00`, `VND` `₫5` and `PHP` `₱5.00` (each was the code, a space and two decimals).
- `currency` takes its decimals from the ISO 4217 code: none for `ISK`, `CLP`, `KRW`, `VND`
  and the other codes without a minor unit (`ISK 5`), three for `BHD`, `IQD`, `JOD`, `KWD`,
  `LYD`, `OMR` and `TND` (`KWD 5.000`), four for `CLF` and `UYW`; every other code keeps two.
- `compact` groups the digits past 1000T: `compact(1.2345678e17)` was `123456.8T` and is
  `123,456.8T`.
- A `formatDate` or `formatTime` pattern that is exactly `short`, `medium`, `long` or `full`
  is that style (`formatDate(d, "long")` is `March 14, 2027`; it was the letters as written),
  and text in single quotes is written without the quotes (`'at'` is `at`, `''` a quote).
- `formatDate(null)` and `formatTime(null)` are `—` (were null, which shows nothing), and
  `formatTime` of NaN is `—` (was `00:00`).
- A `Stat` whose value or change is a number writes it with group marks: a value of `100000`
  shows `100,000` (was `100000`), a change of `1234` shows `+1,234` (was `+1234`).

## Earlier versions

The section for 1.1.0 is in [docs/changelog-1.1.0.md](docs/changelog-1.1.0.md); the one for
1.0.0 is in [docs/changelog-1.0.0.md](docs/changelog-1.0.0.md); the one for 1.0.0-rc.6 is in
[docs/changelog-1.0.0-rc.6.md](docs/changelog-1.0.0-rc.6.md); the one for 1.0.0-rc.5 is in
[docs/changelog-1.0.0-rc.5.md](docs/changelog-1.0.0-rc.5.md); those for 1.0.0-rc.4 and
1.0.0-rc.3 are in [docs/changelog-1.0.0-rc.4.md](docs/changelog-1.0.0-rc.4.md); those for
1.0.0-rc.2, 1.0.0-rc.1 and the work before them are in
[docs/changelog-1.0.0-rc.2.md](docs/changelog-1.0.0-rc.2.md).
