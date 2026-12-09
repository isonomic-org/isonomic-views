# Changelog

All notable changes to Isonomic Views. Versions follow semantic versioning; every crate in the
workspace shares one version.

## Unreleased

### Added

- `pattern` on `TextField` and `TextArea` (`digits`, `letters`, `alphanumeric`, `slug`,
  `phone`), checked by a `Form` in one pass over the text; `views_runtime::PATTERNS`,
  `pattern_holds` and `pattern_text`.
- `messages` on every form field: the view's own words for a rule; `Runtime::field_line`.
- A `Form`'s `onSubmit` gets the fields' values as `event` (`Runtime::form_values`).
- `Runtime::form_pending`: while a request a form's submit started waits, the form takes
  no submit and its submit buttons are busy and disabled.
- `resetShared` on `Form`: a reset also puts fields bound to shared state back.
- A text field, text area or number field changed and left shows its broken rule before
  any submit; a stopped submit puts the focus in the first wrong field (`Runtime::form_first_problem`).
- A frame cut by its budget gives a `limit` warning on the first node it did not draw.
- `cargo xtask deps` fails when a package other than `ui` names the component library or the
  framework in code or in a manifest.
- A `NumberInput` or `Slider` whose computed `min` is above its `max` gives a `bad-value`
  warning naming both while it is drawn.
- `shadowed-name` also warns on a lambda parameter named like a scope or `event`; the hint
  of an `unknown-name` offers the lambda parameters and loop names in scope and, in an
  action, `event`.
- `shadowed-name`: a warning on a loop whose `as` or `index` is named like a scope or `event`.
- The validator warns (`bad-value`) when a constant `Timer every` never runs (no number, 0 or
  below) or is below the least period of 0.1 seconds.
- `views_playground::Clock` (`system()`, `manual(..)`) and `Playground::with_clock`, so the
  playground can run on a clock a test moves with `Playground::advance`; `Playground` also
  gains `time`, `pane`, `editor_text`, `diagnostic_lines`, `replaying`, `open_example`,
  `load` and `start_replay`, and `views_playground::Replay` is the replay's pace.
- `cargo xtask guide --check`, and `docs/generated.sha256`: the digests of the generated
  guide, schema and icon list. The required checks compare them in a test of the xtask
  crate.

### Changed

- The span of an element or an expression covers a comment that follows it directly.
- The to-do example loops over its stored list and filters with an `If`, so its checkboxes
  write under every filter.
- The component library pin moves forward. Every form control carries its `label` as the
  accessible name of its own node, with the control's role: a `RadioGroup`, `Rating`,
  `DatePicker` and `CodeInput` are named directly instead of through a group around them.
- A `query` or `call` whose answer at once (`Reply::Now`) cannot be stored now gives
  `Effect::Host { ok: false, message }` instead of `Effect::Error`. Host code that matches
  `Effect::Error` to find such failures should match the failed `Effect::Host` instead.
- A request that starts or ends computes again only the bindings that read its name in the
  `request` scope, and only when what they read changed.
- `cargo xtask report` is part of the required checks. It exits non-zero when a view has an
  error, draws nothing or streams in to a different view; under CI it reuses the
  screenshots' debug build.
- The generated schema is written with its keys in order.
- A constant `Heading level` that is not 1, 2, 3 or 4 is `bad-value`; the schema allows only
  those four as a literal. `views_catalog::heading_level` gives the level a value draws at.

### Fixed

- A frame cut by its budget keeps the state of the loop rows it skipped, so typed text in a
  row past the cut is not lost.
- `SegmentedControl disabled` takes no press and no key, and draws its segments disabled.
- A comment directly between two expressions or two inline tags no longer reads as a space.
- Siblings that only moved (a swap across a fixed sibling, a reversal, any reorder) keep their
  IDs and arrive as moves, instead of having their content rewritten or being removed and
  inserted again.
- A formula that stops early (`{local.n +}`) in a node that has finished arriving is an
  `expr-syntax` error instead of a blank held back for good.
- `ViewPane::diagnostics` lists a formula that does not parse once, not once from the
  validator and once from the runtime.
- A link in a sentence is drawn lighter under the pointer and lighter still pressed also where
  the theme's link colour is the text colour.
- The pointer is the text cursor over the boxes of a `CodeInput`, as over other text fields;
  a disabled one keeps the arrow.
- Text with `lines` under the `truncate` class (its own or a container's) is cut after its one
  line, so the ellipsis is in view and a selection holds only the drawn words.
- A `Heading` with a computed level below 1 draws as level 1, not as the smallest; a value that
  is no number draws as level 2.
- `Markdown` in a `select-none` subtree is no longer selected or copied.
- An edit adds new starting fields inside records the state already holds, in `local` and
  `shared`, and keeps every value held, null included.
- A write through a loop item in a keyed list finds its row by key, so it lands on the row the
  reader saw after rows were added, removed or moved; a row that is gone refuses the write.
- A write inside one row of a stored list re-evaluates that row only, and a write of the value
  already held re-evaluates nothing and does not raise the store's version.
- The validator reports `bad-bind` for binds to a loop index, to items of a computed list and
  to a whole scope, which the runtime refuses.
- An answer at once that cannot be stored fails its request with
  `Effect::Host { ok: false, message }` (was `Effect::Error`) and `request.NAME.error`, as a
  later answer does.
- The `request` scope follows the newest request of each name: an older `query` of a name
  that ends no longer clears `pending` while a newer `call` of that name waits.
- A `Timer` hidden between two frames, by its branch or by its row leaving a `For`, no
  longer runs once more in the next frame.
- Timers due in the same frame run in document order, `For` rows in list order.

## 1.0.0-rc.4 (2026-12-09)

The fourth release candidate. For hosts, the headline is containment: a view now stays
inside what its host allows. A link in `Markdown` opens only through `Host::open`, and its
pictures are asset names the host provides, never loaded from an address. Popups (popovers,
menus, tooltips, lists, calendars, dialogs, questions and notifications) are drawn inside the
view's own pane by default: `Host::contain_overlays()` returns `true` unless a host overrides
it, so a host that wants popups over its whole window returns `false`. The host's answer is
read once, when the pane is made, and the view cannot change it. The rest of this release
covers form controls, layout containers, tables and lists, overlays and feedback, icon and
slot labels, and corpus coverage of every class.

### Added

- `Host::contain_overlays` and `ViewPane::set_contained`, `contained()` and
  `FixtureHost::contained()`. A contained pane draws its popovers, menus, tooltips, lists,
  calendars, month grids, dialogs, questions and notifications inside its own bounds, clipped
  there, and they take the keys.
- `Runtime::checked_text` and `views_catalog::icon_hint`: an icon name an expression gives
  that is not in the icon set is a `bad-value` warning with near names, one per loop
  instance, that follows the value.
- A `List` record's `icon` is drawn in the bullet's place (after the number when `ordered`).
- Spec text (`docs/spec/renderer-tables.md`) and tests for a table's default columns, the
  `percent` and `date` column formats and how a `List` draws its items; corpus view
  `campaign-results`.
- `Runtime::open_link` and `Runtime::text_images`: a followed link and the pictures in a
  text body go to the host as the `open` action and an `Image` do. `text_images` takes the
  instance of the body, so each instance inside a `For` has its own picture warning, and
  `Runtime::keep_text_images` drops those of instances no longer drawn.
- `ViewPane::title`: the view's `title` for the host; it is also the accessible name of the
  view's root.
- A `Grid cols` constant outside 1 to 6, or a fraction, is a `bad-value` warning.
- Enter and Space on a focused `Accordion` header open or close its section.
- Tests and spec text (`docs/spec/renderer-layout.md`) for rows, columns, `Divider vertical`,
  `Tabs` `onChange`, accordion sections and the view title.
- Corpus views `sprint-board` and `storage-plan`. The corpus now uses every palette name,
  height word and kind of class the authoring guide lists, and a test holds that.
- `views_catalog::PATTERNS`, the utility patterns of the authoring guide, is public.
- Window tests that measure what the spacing, size, flex, alignment, grid, `truncate` and
  `border` classes draw, how text size and weight change text, and the height of a
  `ScrollArea` and a `Chart` for each height word.
- `cargo xtask deps` fails when a source file under `crates/views-gpui/src` other than
  `style.rs` reads the component library's theme or names its icon set, or when `style.rs`
  re-exports either under another name.
- Tests and spec text (`docs/spec/renderer-fields.md`) for the form controls' `onChange`,
  `disabled`, `min`, `max`, `step`, `placeholder`, help text and errors, a text area's
  `minLength`, and the editing keys inside a text field.
- Each `Callout` tone shows its own icon when no `icon` is given: a check for success, a
  triangle for warning, a cross for danger, sparkles for accent and the information mark for
  info and neutral. Spec: `docs/spec/renderer-feedback.md`.
- Corpus view `release-status`, with popover, menu and spinner sizes, a disabled menu and
  item, an accent callout and a tooltip.
- Tests of a tooltip's text, the size of a popover's button and of a spinner, a disabled menu
  and a disabled menu item, and each callout tone's icon and colours.

### Changed

- Popups now stay inside the view's pane for every host that does not return `false` from
  `Host::contain_overlays`, including existing hosts: menus, popovers, tooltips, select lists,
  calendars, dialogs, questions and notifications no longer reach over the window. In a contained
  pane a `TimePicker` is a typed field, text fields have no right-click menu, a finger's long press
  or double tap selects no text (taps and scrolling still work), a chart shows no hover box, and a
  `Combobox` lists its options without the search box. The demo app's notifications now show in the
  pane and go by themselves after five seconds.
- `Icon label` is the icon's accessible name and is not drawn; an icon without one is
  decorative. `Slot label` names the slot as a group, and a denied slot's notice names it.
- A `List` record with a description and no title shows the description alone.
- A link in `Markdown` opens through `Host::open` only, never through the system, and a
  refusal warns as a refused `open` does. A refused `Link to` now warns too.
- A picture in `Markdown` is an asset name the host provides, as for `Image`; a URL or path is
  refused without asking. A refused picture is not loaded; the body is drawn as written and the
  text view draws no picture in its place. Nothing in a body is loaded from an address.
- `views_runtime::is_location` ignores case and also refuses `file:`, `blob:`, `mailto:`,
  `javascript:` and similar addresses, `~/` paths and drive letters (`C:/x`, `a:`). Catalog
  validation now reports `url-not-allowed` (an error) for `asset` values it used to accept:
  such addresses, schemes in any case (`HTTPS://`, `Data:`), drive letters and `~/` paths.
- A button, a link, a `Menu` or `Popover` opener or a toggle (`Checkbox`, `Switch`,
  `SegmentedControl`, `Rating`, `ColorPicker`, `CodeInput`) in a `View`, `Col`, `Card`, `Tab`,
  `Section`, `Form`, `Sticky`, `ScrollArea`, `Dialog` or a `Popover`'s body keeps its natural
  width and stands at the start instead of stretching across, also inside `If`, `Else` and
  `For`. A `Col` `align`, an `items-*` class on a `View`, `Col`, `Card`, `Form` or `Sticky`,
  or a width class on the control (not on a `Menu` or `Popover` opener) still places it.
- A field with a width class keeps that width in a `Row` instead of taking a share of it.
- An `Accordion` keeps its open sections by section, so a section added before an open one
  does not open in its place.
- A press on the tab already selected no longer writes the value or runs `onChange`.
- A `NumberInput` steps by its `step` on its buttons and the Up and Down keys, held to `min`
  and `max`, in decimals (three steps of 0.1 store 0.3); before, it stepped by 1. A `step`
  that is not a positive finite number is 1.
- A `Slider` stores `min` plus whole steps, or `max` (0.3, not 0.30000001192092896).
- Confirming the option already chosen in a `Select`, or pressing the segment already chosen
  in a `SegmentedControl`, no longer writes the value or runs `onChange`; an option written
  alike (2 and "2") counts as the one chosen.
- A child of an `If`, `Else` or `For` inside a `Menu` must be a `MenuItem`, a `Divider` or
  another `If`, `Else` or `For`, as a direct child must: anything else there is an
  `invalid-child`; before, it was not reported and was left out when the menu was drawn.
- A `Callout` of tone `accent` draws in the accent colour; before, it drew as `neutral`.
- A `Tooltip` whose `text` is empty or blank shows no tooltip; before, it showed an empty box.

## 1.0.0-rc.3 (2026-12-09)

The third release candidate. For apps, the headline is how Views is built in: `ui` now takes
the component library from git at the commit in `UI_REF`, so an app depends on `views-gpui`
and `ui` from git at this tag and, if it builds the library from its own checkout, patches
that git source once in its workspace manifest; `docs/integration.md` part 0 shows both. The
host API of 1.0.0-rc.2 is kept and added to: `Limits` gains three fields, so a `Limits`
written field by field needs `..Limits::default()`, and diagnostic lists are capped per code.
Besides that, this release adds a stable list of diagnostic codes with positions, limits on
state size, and tightens formula, markup, patch, action, clock, timer and request edges.

### Added

- `views_ir::CODES`, `is_code` and `code_meaning`: every diagnostic code with its meaning, a
  stable list; the authoring guide and the specification list it.
- `views_ir::cap` and `MAX_PER_CODE`: one mistake repeated is reported once with a count, and
  no code has more than 10 diagnostics in a list.
- `Diagnostic::position`, `Diagnostic::end_position`, `views_ir::position` and `Position`:
  1-based line and column in characters.
- `views_catalog::validate_complete`: every diagnostic of a map whose source has ended.
- `views_catalog::validate_artifact` and `Artifact::is_streaming`: diagnostics wait only while
  the source streams in.
- `Limits::max_state_values` (50,000), `max_state_text` (1 MB) and `max_record_fields`
  (500): a write that would pass them is refused with a `limit-state` diagnostic. Limits
  saved without them read with the defaults. `views_runtime::action_arity`.
- Tests and spec text for text, date and clock edges: characters as Unicode scalars, empty
  finds and separators, null arguments, the `isEmail` rule, truthiness, division by zero,
  mixed-kind comparison, nonexistent days, month clamping and the widest offsets.
- Tests for the markup depth limit, hostile bytes, CR LF with a byte-order mark across the
  corpus, and `apply(old, diff(old, new)) == new` for keyed reorders and moves between parents.
- Tests for timer props written as text, pauses between frames, the timer limit, the clock
  scope, dialog grants, failing requests, data denials across edits, shared changes next to
  an own write, the node limit, nearest-name hints and the root of a view.
- Tests and spec text for number literals, names, index access, equality, arithmetic, cut
  input, and `round`, `floor`, `ceil`, `sqrt`, `clamp`, `startsWith`, `text`, `sortBy`,
  `reverse`, `merge` and `coalesce` at their edges.

### Changed

- `ui` takes the component library from git at the commit in `UI_REF`, so an app depends on
  `views-gpui` and `ui` from git at a tag and patches the library's git source to its own
  checkout if it has one; `cargo xtask scratch-host` checks it.
- `views_catalog::validate` holds back a catalog diagnostic on a node the end of the source
  is still inside until the node is complete; `validate`, `check` and `Runtime::diagnostics`
  return capped lists. The viewer pane holds back only while the view streams in.
- `markup::line_col` counts `\r\n` and a lone `\r` as one line break.
- The authoring guide lists the diagnostic codes and says that maps, media players and
  embedded pages are a `Slot`.
- Every list in a written value is held to the list limit, not only the outermost.
- Refused, and nothing stored: a path through a number, text, true/false value or date;
  `toggle` on anything but true, false or null; `append` and `remove` on anything but a
  list or null; `remove` at a negative position; `open` with a blank target; an action
  given too many arguments.
- A `query` or `call` that fails before it reaches the host drops the rest of its list, and
  one whose answer cannot be stored says why in `request.NAME.error`.
- A clock set back no longer holds timers and request timeouts until the time catches up:
  each keeps the wait it had left, measured from the last time known. A request's timeout
  counts from the time of the frame it started in. A `$clock` offset that is not a finite
  number reads as UTC.
- Markup: an unquoted value keeps its slashes and is one error; a value with no name is one
  `bad-attribute`; an empty expression value is left out with a warning; only ASCII
  whitespace collapses in text. A comment inside text is skipped and the text goes on as one
  node, so it adds no space; read text is trimmed of ASCII whitespace only.
- Patches: the index of an insert or move is read against the list as it stands, so moves
  replay in order; a removed parent goes after its child moved out. `Doc::from_json` refuses
  maps whose links disagree.
- `Timer` reads `every`, `repeat` and `running` written as text, a pause holds before a due
  run, and a finished one-shot timer frees its place. A loop variable named `$clock` no
  longer hides the host's time.
- A denied data name keeps its diagnostic through edits; a later dialog grant clears the
  refusal; a title-only question reaches the host by its title; a request that fails at once
  drops the rest of its list; an own `shared` write picks up other viewers' changes.
- The node limit is reported once, not once per dropped node. Names of one or two letters get
  no nearest-name hint.
- A number literal too large for a double is a parse error, and a number shown as text keeps
  its shortest form up to ten decimals. `rows['0']` on a list reads item 0. Comparing lists
  or records costs a step per item. A formula cut after `=`, `&`, `|` or `!`, or inside
  lambda parameters, is incomplete. `clamp` keeps `lo` on a reversed range; `round`, `floor`
  and `ceil` never give -0; `coalesce` stops at the first value that is not null.

## 1.0.0-rc.2 and earlier

The sections for 1.0.0-rc.2, 1.0.0-rc.1 and the work before them are in
[docs/changelog-1.0.0-rc.2.md](docs/changelog-1.0.0-rc.2.md).
