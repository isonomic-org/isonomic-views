# Status: 13 December 2026, limits, the playground, focus, selection, menus, form state and GUI tests

Entries of 13 December 2026 after 1.0.0: every limit in `Limits`, playground arguments and
replays, the focus when its button goes, a selection through change, menus, form state in
formulas and GUI tests for every component, newest first, moved out of [status.md](status.md) to
keep both under 20 KB.

## 2026-12-13 · GUI tests drive every catalog component and action as a reader does (#216)

Three new test files under `crates/views-gpui/tests`, each on the shared `field_support` helpers
and the main-thread runner:

- `shown_display.rs`: an `If` and its `Else` switched by a press and by Space; an `Avatar` and a
  `Kbd` that follow typed text (the window draws exactly as one written with that text, and not
  as one written with another); a `Badge`, a `Card` `Title` and a `Callout` that follow a field
  in the same frame; an `Icon` whose name and label come from state (the label a reader hears
  changes; an unknown typed name warns, and fixing it clears the warning); an `Image` and a
  `Slot` the host grants or refuses; a `List` that grows by typing and Add and shrinks by
  `remove`.
- `shown_figures.rs`: `Progress`, `ProgressRing` and `Stat` stepped by presses and by Enter,
  capped at 100 where they should be, put back by `reset`; an unknown progress that becomes
  known; a `Chart` that gains a point and a second series with its legend; a `Skeleton` and a
  `Spinner` that give way to the content (the button below moves up by their room, and the
  window draws as one that started loaded); a `Spacer` that pushes a button to the row's end; a
  three-column `Grid` that wraps an added item into a second row; a `Stat` `Label` and a
  `Divider` that follow the reader.
- `actions_driven.rs`: the actions no test pressed: `remove` by a condition the reader typed,
  `reset` of one path and of all local state after typing, `open` through the host (once per
  press, by pointer and by Enter), `cancel` of a request the host answers later (the late answer
  changes nothing, a second load runs the rest), and `notify` drawn as a window notification.
- `field_support`: `painted(alternative)` (the text the library's text elements painted, or the
  text a reader hears for an icon or picture) and `picture()` (a hash of the window's pixels,
  for what draws no readable text: initials, key caps, bullets, shimmer).

No library change was needed, and no bug turned up in this step.

- QA plan, step 1: every catalog component and action is driven through input in at least one
  GUI test; the coverage map is in this pull request.

## 2026-12-13 · Form state in formulas, a partly checked checkbox, and form controls at their edges (#197)

- `form` inside a `Form`: a formula reads `form.valid` (no field would stop a submit now),
  `form.dirty` (a field bound to state holds something other than what the view declared) and
  `form.errors` (the line of each field that would stop a submit, in document order). It is
  worked out each time it is read and never cached; a field's own `error` that reads it gets
  null, so nothing loops. A loop variable named `form` hides it. The validator accepts `form`
  inside a form only, and an action cannot write it. The `Form` doc, the authoring guide and
  `docs/spec/runtime.md` say so.
- `Checkbox indeterminate`: a dash, partly checked, whatever `bind` holds, told to assistive
  technology as mixed. A press stores true; a required box drawn partly checked counts as off in
  a `Form`.
- A `TextField` or `TextArea` with no `bind` keeps what is typed in it (cut to the text limit)
  and still runs `onChange`; before, each frame put the empty bound value back.
- `NumberInput` takes commas among the digits while it is typed and drops them when reading
  (`1,000` is 1000). `1e3`, spaces, a second point and other digit scripts are still not taken.
- `Select` follows its state by its confirmed choice, not by the row the keys highlight: the
  arrow keys in the open list now move from the chosen option, and a value that becomes null or
  no option clears what the select shows.
- `TagInput`: Backspace in the empty field takes the last tag out.
- Corpus: `room-booking` gives a `TimePicker` help text and `label-colors` gives its
  `ColorPicker` an `error`.
- `docs/spec/renderer-fields.md` describes the editing keys, number entry, the select and the
  checkbox; the catalog digest moved.

- Added: `form.valid`, `form.dirty` and `form.errors` inside a `Form`; `Checkbox indeterminate`;
  Backspace removes the last tag of a `TagInput`.
- Fixed: a field with no `bind` lost what was typed; a number with commas was refused; a
  `Select`'s arrow keys could not leave the chosen option, and it kept showing a choice after
  its state went to null.
- Not done: arrow keys in an open `DatePicker` calendar (the library's calendar takes no keys);
  IME composition and pointer selection inside a field are checked by hand.

## 2026-12-13 · Menus: submenus, key hints, radio items, a context menu, disabled items read as disabled (#196)

- **Submenus.** A `Menu` inside a `Menu` is a row that opens its own items, at most three menus
  deep (`MAX_MENU_DEPTH`; a fourth level is an `invalid-child`). Over the window it is the
  library's submenu: Right or a press opens it, Left gives the keys back to the outer menu. A
  contained pane opens it in place, under its row and indented, so it never needs room beside
  the menu: Right, Enter or a press opens it (the row reads as expanded) and moves to its first
  item; Left folds it. Choosing an item in a submenu closes every level.
- **Key hints.** `MenuItem shortcut` is written as `onKey` keys are (`ctrl+s`, `meta+shift+z`)
  and drawn at the row's end in the platform's symbols, and given to assistive technology as the
  item's shortcut. One that names no key is a `bad-value`. It is a hint only; `onKey` binds the
  key.
- **`MenuRadio`** (`bind`, `options`, `disabled`, `onChange`): one item per option, the bound
  one checked (a radio item in a contained pane). Choosing one writes its value and runs
  `onChange` when the value changed.
- **`ContextMenu`**: its `MenuItem`, `MenuRadio`, `Menu` and `Divider` children are the menu,
  every other child is the content. A right press on the content opens the menu with a corner at
  the pointer; a left press opens nothing.
- **Disabled items.** In a contained pane (the default) a disabled item reads as disabled to
  assistive technology. Over the window the library's menu item still cannot mark it.
- The lines of a menu are read once, in `menu_lines.rs`, for both ways a menu is drawn. The
  contained menu moves to `contain_menu.rs`.
- Catalog, schema, authoring guide and digest; `docs/spec/catalog.md`, `renderer-overlays.md`
  and `renderer-feedback.md`. The corpus view `file-actions` uses a sort `MenuRadio`, a `Share`
  submenu, a key hint and a `ContextMenu` on each file name.

- Built: submenus, key hints on menu items, a context menu on right press, `MenuRadio`, and a
  disabled contained menu item marked disabled for assistive technology.
- Still open, in the component library: over the window, a disabled menu item is not marked
  disabled for assistive technology, an unchecked item says nothing about its checked state, and
  the menu binds no Home, End or Space (a contained menu has them all).

## 2026-12-13 · A selection follows the view as it changes, and clamped text through change is tested (#209)

- If the text at either end of a selection is no longer drawn in its place (a removed row, a
  replaced item), the selection clears. It never lands on other text in its place. Selected text
  between the ends that leaves (a hidden `If`) drops out on its own. Text that only grows at its
  end keeps the selection. (`copy.rs`, checked once each frame has painted.)
- Runtime fix found on the way: values cached in the row of a loop were reused after the loop's
  list was edited in the source. A row of `["Alpha", "Beta", "Gamma"]` edited to `["Alpha",
  "Gamma"]` still showed "Beta". A cached value now carries a fingerprint of the loops around it
  (`each`, `rows`, `items`, `as`, `index`, `key`), so every row reads the item it has now. This
  applies both to `apply` with patches and to taking the whole map.
- `docs/spec/renderer.md` "Clamped text": the framework cuts by wrapped lines, so the last kept
  line reaches the edge. The old sentence about the last line ending early is gone. The section
  also states the rules for text that fits, resizing, streaming, a link past the cut and a clamp
  in a `For`.
- `docs/spec/renderer-selection.md` gains "A selection while the view changes", and
  `docs/spec/runtime.md` covers the loop fingerprint.

- Selection through change: a selection whose end leaves clears; a middle part that leaves drops
  out; streamed text, rows added above, a drag from a button and a drag out of the window are
  tested. Not done: auto-scrolling a `ScrollArea` while a drag passes its edge. Clamped text:
  cut by wrapped lines (spec corrected); clamp through change is tested. Runtime: rows of a loop
  whose list is edited in the source no longer show cached values of their old items.

## 2026-12-13 · Move the focus on when its button goes (#201)

- `keep_focus.rs`: each `Button` now tracks a focus handle owned by the pane, keyed by `(node
  ID, loop instance)`, so the handle is the same every frame. At the end of each frame, if the
  focused button was not drawn, the focus goes to its neighbour from the last frame's order. A
  frame cut short by the render budget moves nothing.
- Spec: `docs/spec/renderer-selection.md`, "The focus when its button goes".

- Keyboard: the focus moves to the next button when the focused one is removed. The trap inside
  an open dialog and the return to the opener were already in place and tested
  (`overlay_keys.rs`).

## 2026-12-13 · Playground arguments, typing during a replay, and the host path in the report (#200)

- `views-playground --help` lists `--file <path>`, `--replay`, `--speed <n>`, `--stop-at <byte>`
  and `--press <x,y>`, in any order. A file that cannot be read is an error before a window
  opens; an unknown argument or a value that does not read prints the usage and exits non-zero.
  `--stop-at` inside a character stops at its start; `--press` gives the window a left press and
  release at that point on the first frame after the stream is in. Example: `cargo run -p
  views-playground -- --file corpus/todo-list.view --replay --stop-at 400`.
- `Args::parse`, `Playground::start_replay_with(per_tick, stop_at)`,
  `Playground::press_when_ready(x, y)`, `Replay::stopping`, and `Playground::focus_editor` for
  tests.
- Typing in the editor while a replay runs ends the replay and the view is drawn from the
  editor's text, typing included. Before, the typing was kept by the editor and dropped by the
  view.
- `headless::host_path` streams a view into a pane in a window a chunk at a time with a frame
  after each `ViewPane::append`, then drags its first slider through values with a frame after
  each. The report prints both against one frame at 60 Hz: in all, and the worst chunk or frame.
  The report's grid view gains the slider every card follows (one node; the view at the node
  limit has one card fewer). It fails when the source streamed into the pane differs from the
  one sent.
- Spec: `renderer-tools.md`.

## 2026-12-13 · Every limit in Limits, rate caps over host time, and typed limit kinds (#195)

- `Limits` gains `max_notices` (3), `max_notice_chars` (240), `max_label_chars` (40),
  `max_waiting` (16), `max_timers` (16), `min_timer_ms` (100, a floor), `max_image_bytes` (8
  MB), `max_form_fields` (500) and `max_inline_depth` (16). The runtime reads each from the
  `Limits` it was given, never from a constant; the public constants stay as the defaults. The
  defaults are today's values, so no view changes.
- The stored form reads with `#[serde(default)]`: `{}` is the defaults, a partial object fills
  the rest, and an unknown field is ignored. The setters are one `with_<field>` per field, as
  before.
- Rate caps per view over host time, from presses and timers together: in any 10 s
  (`rate_window_ms`) at most 6 notifications, 3 questions and 20 host requests (`query`, `call`,
  `open`). One more is skipped before it reaches the host or the screen, with one `limit-rate`
  warning at its place. The window is half-open; host time that goes back clears it; without
  host time only the per-list cap holds. New code `limit-rate` in `CODES`, the guide and
  `docs/spec/ir.md`.
- `LimitKind` (`nodes`, `depth`, `source`, `text`, `list`, `steps`, `state`, `render`, `timers`,
  `rate`) on `Diagnostic::limit`, written as `"limit"` in the stored form. Codes that name one
  kind set it; a cut frame says `render`, a timer past the cap `timers`, and an `expr-eval` from
  a formula out of steps or too long says `steps`, `list` or `text`. The codes themselves do not
  change.
- `ViewPane::frame_report()` gives a host the last frame's build time and time budget, the
  elements built and the element budget, and whether it was cut; `truncated()` and `build_us()`
  are no longer hidden.
- The form note no longer names 500, since a host may change the limit: "This form has too many
  fields, so it cannot be submitted."
- Specs: `ir.md` (limits, kinds, codes), `runtime.md`, `runtime-requests.md` (rate caps),
  `runtime-time.md`, `renderer-limits.md`. Guide digests updated.
