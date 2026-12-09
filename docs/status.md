# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-09 · Every form control named on its own node

- The component library moves to the commit that lets every form control take an accessible
  name. A `TextField`, `TextArea`, `NumberInput`, `Select`, `Combobox`, `Checkbox`, `Switch`,
  `RadioGroup`, `Slider`, `Rating`, `DatePicker`, `TimePicker`, `TagInput` and `CodeInput` now
  carry their `label` on the control's own node, with its role; a `RadioGroup`, `Rating`,
  `DatePicker` and `CodeInput` no longer sit in a named group. A `SegmentedControl` and a
  `ColorPicker` keep the named group around their buttons. In a contained pane the opener
  button of a `Select`, `Combobox` or `DatePicker` carries the name.
- Tests: `crates/views-gpui/tests/names.rs`, one case per control kind, in both popup modes
  where a control has a popup.

## 2026-12-09 · 1.0.0-rc.4

- Every crate is at 1.0.0-rc.4; `CHANGELOG.md` has its section (the sections for 1.0.0-rc.2
  and earlier moved to `docs/changelog-1.0.0-rc.2.md`), and `docs/integration.md` pins the
  tag `v1.0.0-rc.4`.

## 2026-12-09 · Popups that stay inside the pane

- Changed: everything a view opens over other content stays inside its pane by default. The
  new `Host::contain_overlays` defaults to `true`; a host whose view may reach over the window
  returns `false`. The pane reads it once, when it is made. `ViewPane::set_contained(true)`
  contains such a pane too, `false` takes back only that, and `contained()` says which applies.
  `FixtureHost` keeps window-wide popups unless made with `.contained()`.
- A contained pane draws every `Popover`, `Menu`, `Tooltip`, the lists of `Select`, `Combobox`
  and a multiple `Select` (without the search box; a single choice not `required` has a "No
  choice" row), the calendar of a `DatePicker`, the `MonthPicker` grid, `Dialog`, the `confirm`
  question and notifications itself, in a layer over its content, beside the opener, inside the
  pane and clipped to it. Popups opened inside a dialog are drawn above it. A press inside a
  popup closes only those opened from it; a press elsewhere closes them all. When the pane or an
  opener moves, the frame that sees it asks for another, which places the popups again.
- Keys: a list takes the focus, Up, Down, Home and End move, Enter or Space chooses, Escape
  closes the innermost popup; rows are menu items or list options. A dialog or question takes
  the focus and keeps it, closes on Escape, and holds back the view's `onKey`.
- Focus goes back to the popup or dialog a closed popup was opened from; a tall dialog scrolls;
  notifications are announced, take presses and go by themselves after five seconds (the demo
  app's now show in the pane); frames are asked for only while a popup is open.
- A contained `TimePicker` is a typed field with no list; text fields have no right-click menu; a
  finger's long press or double tap selects no text (taps and scrolling still work); a chart shows
  no hover box and lets the wheel through; a tag's remove button has no tooltip. Only the system's
  input method window cannot be contained.
- Tests: views-gpui `contained.rs` (support in `contained_support`) puts a pane smaller than the
  window away from its corner, opens each popup near the pane's edges and checks that no pixel
  outside the pane changes and that the popup is open; it chooses with the keys, closes with
  Escape, keeps a popover open under its list, draws a list over a dialog, places a popup again
  after the pane moves without drawing frames by force, and checks the chart. Two cases show
  that without containment the popover and the text field's menu do reach past the pane.

## 2026-12-09 · Icon and slot labels are read out

- Changed: an `Icon label` is the icon's accessible name: a labelled icon is an image named by
  the label, never drawn and taking no extra space; an icon without one, or with an empty
  label, is decorative and stays out of the accessibility tree. Before, the label was accepted
  and dropped. The catalog now documents it as the name read out, not a visible label.
- Added: an icon name an expression gives that is not in the icon set draws `square` and is a
  `bad-value` warning on the node with the validator's hint (`trash-2` offers `trash-can`); it
  follows the value, a null name has none, and inside a `For` each instance has its own
  (`Runtime::checked_text`). Before, the square was drawn with no word about it.
- Changed: a `Slot label` names the slot: granted or denied, the slot is a group named by the
  label, and a denied slot's notice says what it was for ("Private draft is not available
  here."), keeping "This content is not available here." without a label. Before, nothing
  read the label.
- Spec: `docs/spec/renderer-names.md`.
- Tests: views-catalog `media_labels.rs`, views-runtime `checked.rs`, views-gpui
  `media_labels.rs` (a window test).
## 2026-12-09 · Lists draw their icons; table default columns and formats specified

- Changed: a `List` record's `icon`, when it is a name from the icon list, is drawn in the
  bullet's place; in an `ordered` list the number stays and the icon follows it. Another name
  leaves the bullet. Before, the icon was documented and never drawn.
- Changed: a `List` record with a description and no title shows the description alone,
  without an empty title line before it.
- Added: spec text for a table's default columns (the first row's fields, in name order), the
  `percent` and `date` column formats at their edges, and how a `List` draws its items:
  `docs/spec/renderer-tables.md`.
- Added: corpus view `campaign-results`, a table with default columns, `percent` and `date`
  columns, and a list with icons.
- Tests: `list_items.rs` and `table_formats.rs` in views-gpui.
- Not built: a literal `icon` name in `List` items is not checked by the validator; the list
  draws the bullet for a name outside the icon list.

## 2026-12-09 · Markdown links and pictures go through the host

- Changed: a press on a link in a `Markdown` body opens it through `Host::open`, exactly as
  the `open(target)` action does, and through nothing else; before, the text view handed it to
  the system. A refusal is the same `Effect::Host { ok: false }` the app hears and the same
  `action` warning on the node as a refused `open`. A `Link to` goes the same way
  (`Runtime::open_link`); before, a refused one said nothing.
- Changed: a picture in a `Markdown` body (`![alt](name)`, a reference picture, an HTML
  `<img>` from an expression) is an asset name asked of `Host::image`, as an `Image asset` is;
  before, the text view loaded its address itself. A URL or a path never reaches the host
  (`url-not-allowed`); a refusal is `host-denied`; one warning per body, and inside a `For`
  one per instance of the body, which goes with the instance. The body is drawn exactly as
  written. A granted picture is drawn from the host's bytes; a refused one is not loaded, and
  the text view draws no picture in its place (it draws no alt text for a picture that does
  not load). The text view's image source is the pane's, so nothing in a body is ever loaded
  from an address.
- The body is read, only to know which names to ask for, with the text view's own options
  (math on, and a `$$` block holds no picture); in HTML a comment, another tag's attribute or
  the text of `<script>`, `<textarea>` and the like holds none, and `src` has its character
  references decoded. A picture this reading misses is not asked for and is not loaded either.
- A name is a location in any case, and `file:`, `blob:`, `mailto:`, `~/` paths and drive
  letters (`C:/x`) are locations too; the catalog now rejects such an `asset` value
  (`url-not-allowed`).
- Checked: `Image` and `Avatar` draw only host bytes by name; `Embed` events, `Slot`, `Code`
  and plain text open and fetch nothing; the "Show more" toggle of clamped text has no target.
- Tests: views-runtime `links.rs` and `image.rs`; views-gpui `markdown.rs` (window tests: a
  granted picture is drawn from the host's bytes, refused pictures leave the body as written
  and are never fetched, a picture the reading misses is never fetched, a body in a `For`)
  and the unit tests in `src/markdown/scan/tests.rs`.
## 2026-12-09 · Menus through branches, callout tones, tooltips with no text

- Changed: the children of an `If`, `Else` or `For` inside a `Menu`, through any number of
  them, follow the menu's rule: a `Button`, a `Text` or loose text there is an
  `invalid-child`, as it is directly in the menu. Before, it got no diagnostic and was left
  out when the menu was drawn. Tests: `overlay_props.rs` in views-catalog (with 400
  generated nestings).
- Changed: with no `icon`, each `Callout` tone shows its own icon (`info` for neutral and
  info, `circle-check`, `triangle-alert`, `circle-x`, and `sparkles` for accent), and
  `accent` draws in the accent colour instead of as `neutral`. `style::callout_icon` and
  `style::callout_accent` hold the mapping.
- Changed: a `Tooltip` whose `text` is empty or blank shows nothing.
- Added: `overlay_props.rs` in views-gpui reads in a window that a tooltip with no text
  shows nothing, that `size` sets the height of a popover's button and the room of a
  spinner, that a disabled menu (also by a formula) reads disabled and opens nothing, that a
  disabled item ignores a press and is passed over by the arrow keys, and that each callout
  tone draws its own icon and colours, a title line and wrapped text. Spec:
  `docs/spec/renderer-feedback.md`.
- Added: the corpus view `release-status` uses a popover's and a menu's `size`, a menu's
  `disabled` by a formula, a disabled item, both spinner sizes, an accent callout and a
  tooltip whose text turns empty; it draws clean in light and dark.
- Not built: a disabled `MenuItem` is not marked disabled for assistive technology; the
  component library's menu item has no way to set it yet.

## 2026-12-09 · Layout containers: buttons, accordion keys, tabs, grid columns, view title

- Changed: a button, a link, a `Menu` or `Popover` opener or a toggle (`Checkbox`, `Switch`,
  `SegmentedControl`, `Rating`, `ColorPicker`, `CodeInput`) in a container that stacks its
  children (`View`, `Col`, `Card`, `Tab`, `Section`, `Form`, `Sticky`, `ScrollArea`, `Dialog`,
  a `Popover`'s body), also through `If`, `Else` and `For`, keeps its natural width and stands
  at the start; before, it stretched to the container's width. A `Col` with `align`, an
  `items-*` class on a `View`, `Col`, `Card`, `Form` or `Sticky`, and a width class on the
  control (a `Menu` or `Popover` opener reads none) still place it. A `Grid` cell still
  stretches what it holds. A field with a width class keeps that width in a `Row`.
- Changed: the view's root always has its element ID, so state below it does not depend on
  whether there is a title.
- Changed: the title of each `Accordion` header takes the keyboard focus, and Enter or Space
  on it opens or closes its section. Open sections are kept by section, not by position, so a
  section added before an open one no longer opens in its place.
- Changed: a press on the tab already selected no longer writes the value or runs the
  `Tabs` `onChange`.
- Added: a `Grid cols` constant outside 1 to 6, or a fraction, is a `bad-value` warning; the
  grid still keeps it to that range when drawn.
- Added: `ViewPane::title` gives the host the view's `title`, and the title is the accessible
  name of the view's root.
- Tests for `Row wrap`, `Col justify`, how fields and buttons take width, `Divider vertical`
  in a row, `Tabs` `onChange`, the accordion's keys and open sections, and the view title:
  `flex_layout.rs` and `containers.rs` in views-gpui, `layout_ranges.rs` in views-catalog.
  Spec: `docs/spec/renderer-layout.md`.
- Not built: the focus look of an accordion header is the accent surface on its title, not
  the library's focus ring, since the library's header does not take the focus itself. The
  host is not told when the title changes; it reads `ViewPane::title` after a frame.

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
