# Changelog

All notable changes to Isonomic Views. Versions follow semantic versioning; every crate in the
workspace shares one version.

## Unreleased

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

## 1.0.0-rc.2 (2026-12-09)

The second release candidate. It keeps the host API of 1.0.0-rc.1 and adds request ends,
the source cut while streaming and `duplicate-key`; it fixes the panics found so far (long
formula chains, crossed bounds, sorting, dates), and tightens numbers, text limits, action
paths, markup edges and ID stability. `docs/integration.md` says how to pin this release.
This section lists the changes since the 1.0.0-rc.1 section below; the `v1.0.0-rc.1` tag was
set on a later commit and already holds some of them.

### Added

- `cancel(name)` action, `Effect::Cancelled`, `Host::cancel(ticket)` (does nothing by
  default), `Runtime::set_request_timeout` and `ViewPane::set_request_timeout`: a request
  stops waiting when cancelled, when it times out, or when the node that started it leaves.
- `Artifact::dropped`: bytes streamed past the source limit and not kept.
- `wrong-bracket` error for an expression closed by the wrong bracket; the rest of the
  document is parsed. `markup::Stream::open_end`.
- A `duplicate-key` warning on a `For` whose rows repeat a key, also inside another loop.
- `cargo xtask deps` fails when a test reads the real clock, sleeps or opens a socket.
- `Limits::max_render_elements` (default 10,000): the elements one frame may build. A cut
  falls at the same place on every machine. Limits saved without it read with the default.
- A `For` over a list longer than the list limit says so under its items; a `Stat` whose
  value failed says it could not be worked out.

### Changed

- A long chain of operators (`1+1+…`) is a size error instead of overflowing the stack;
  `Slider` and `NumberInput` with `min` above `max` or a NaN bound no longer panic.
- An `Accordion` section marked `open` opens when it streams in; a field's `placeholder` and a
  `TextArea`'s `rows` follow the source after the first frame; every form control's `label`
  is its accessible name.
- `slice` counts negative positions from the end; an `Accordion`'s rounded border is drawn
  whole.
- Argument counts are checked when the first argument is null, and `date()` takes one or
  three; `sum([])` is `0`, not `-0`; the JSON Schema accepts a `MenuItem` inside `If`, `Else`
  or `For` in a `Menu`; a long wrong icon name is checked quickly.
- An open element after a keyed sibling keeps its ID when a sibling is added before the keyed
  one; keyed children are fixed points when the rest are matched in order.
- The JSON Schema keeps a component's own prop where it shares a name with a universal one:
  `Column`'s `key` takes written text again, and `Table`'s `key` has its own description.
- Actions refuse a whole scope as a path (`set(local, 5)`) and a write through a missing list
  position or a name on a list, with `Effect::Error` and an `action` diagnostic, where they
  replaced the scope or reported `Effect::Set` for nothing stored. `Runtime::set_state` and
  two-way binding refuse the same paths.
- A loop variable named `local`, `shared` or `data` is written where it is read: the item.
- An action list with a syntax error records an `expr-syntax` diagnostic.
- Expression functions and `+` that build text, also from a list or record, keep to
  `max_text` with a size error; text passed on at its length is not refused, so `replace`,
  `join`, `repeat` and `+` no longer refuse a long host text they do not grow.
- `date(text)` takes only `YYYY-MM-DD` (four, two, two digits); `2024-01-059`, `2024-+1-05`
  and `24-01-05` are null.
- `Skeleton lines` is no longer checked against the 1 to 10 text clamp range.
- Class utilities with a signed or zero-padded number (`gap-+3`, `p-03`) are `bad-class`.
- `number`, `currency`, `percent` and `round` round by one rule, so they agree: the
  shortest decimal text of the number, a half away from zero (`round(1.45, 1)` is 1.5,
  `number(2.5)` is `3`); `round` of a very large number stays finite.
- `compact` moves to the next unit when rounding reaches it (`1M`, not `1000K`) and shows
  infinity as `∞`; `currency` keeps the sign of negative infinity.
- `num` of `NaN`, `inf`, `infinity` or a number too large to hold is null.
- `min`, `max` and `avg` of several values skip a null first value; `merge` names the type
  of the argument that is not a record.
- A `Number` prop written as `NaN`, `inf` or `1e400` is `bad-value`.
- `sortBy` orders keys of mixed kinds (numbers, text, dates, true/false, other) with null
  and NaN keys last, where it could panic before.
- Dates a formula makes stay in years 0001 to 9999: `date(y, m, d)`, `addDays`, `addMonths`,
  `date ± n` and `today()` give null outside them, where huge numbers could panic or wrap.
- `Artifact::append` keeps no more source than the source limit; `apply_edits` after such a
  cut keeps it, `replace_source` ends it.
- `FixtureHost` has a public `cancelled` field.
- A run of an action list clears the `action` warning left by its last run.
- `Limits::max_render_us` defaults to 50 ms (was 8 ms) and only guards against a frame that
  would hold the app up; `max_expr_steps` defaults to 100,000 (was 20,000), so a pass over a
  host list of 10,000 items fits.
- The view pane scrolls vertically when the view is taller than it.
- A second click of the reader on the same button before the view has drawn again is
  dropped; `ViewPane::press` always runs.
- A `Stat` value stays on one line and ends in an ellipsis when too narrow.
- Notifications are no wider than the narrowest window between its margins.
- `examples/host-demo`: Tab works from a window with nothing focused, the stat cards wrap
  in a narrow window, an approved order's button is disabled until the list reloads, and
  the status line says "1 problem".
- `apply_edits` counts overlapping matches of a find, so `aa` in `aaa` is ambiguous.
- An element not closed yet keeps its ID when a same-tag sibling is added or removed before
  it.
- `apply` ignores `Move` and `Insert` patches that name an unknown node or parent.
- A no-break space in text (`&nbsp;` or the character) is kept and does not collapse.
- A self-closing tag past the nesting limit is ignored with `too-deep`.
- An opening tag cut by the end of the input spans its name and complete attributes.
- Reading a tag is linear in its number of attributes.

## 1.0.0-rc.1 (2026-12-08)

The first release candidate: the engine is ready to embed in an app. The surface an app uses
is described in [docs/integration.md](docs/integration.md) and shown working in
`examples/host-demo`.

### Added

- `views-gpui` re-exports every type an app needs (`Host`, `HostError`, `Reply`, `Request`,
  `SharedStore`, `MemoryStore`, `Value`, `Effect`, `Edit`, `EditError`, `Diagnostic`,
  `Limits` and the rest), so an app depends on that one crate.
- `ViewEvent::Acted(effects)`: a pane tells the app what each list of actions did.
- `ViewPane::reload_data` and `Runtime::reload_data`: the host's data changed, so the view
  asks for it again and keeps its state.
- `ViewPane::state` and `set_state` (and the same on `Runtime`): read any scope and write
  `local` or `shared` by a dotted path.
- `ViewPane::shared_changed` and `ViewPane::waiting`.
- `set_appearance` and `appearance` switch every view between light and dark.
- `Edit::new`; `EditError` and `HostError` implement `Display` and `std::error::Error`.
- `examples/host-demo`: an app that loads a view, gives it data, answers its action, reloads
  the data and switches theme, with a headless smoke test that runs in CI.
- `docs/integration.md`: the guide to embedding a view.

### Changed

- `Effect` is `#[non_exhaustive]`; a match on it needs a `_` arm.
- Accessors of `ViewPane` that only tests use (widget state entities, frame counters, the
  render clock) are hidden from the documentation. They still exist and may change.

### Before 1.0.0-rc.1

Milestones 0 and 1 and the parity steps since: see [docs/status.md](docs/status.md) and the
files it points to.
