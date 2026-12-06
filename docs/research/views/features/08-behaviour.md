# Features: behaviour (V-076 to V-090)

Events, actions, control flow, time, and the formula functions that format what a reader
sees. Runtime: `views-runtime/src/{actions,branch,clock,load,request}.rs`; expressions:
`views-expr/src/{stdlib,text,date,time,format}.rs`; renderer: `timers.rs`, `pane.rs`. Spec:
`docs/spec/runtime.md` ("Actions", "Time"), `docs/spec/expressions.md`.

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-076 | `onClick`, `onChange` | done | P0 |
| V-077 | Actions | done | P0 |
| V-078 | `onLoad` | done | P0 |
| V-079 | `Timer` | done | P0 |
| V-080 | `If`, `For` | done | P0 |
| V-081 | `Else` | done | P0 |
| V-082 | `onKey`, focus, blur, hover events | missing | P1 |
| V-083 | Drag and drop, reorder | missing | P2 |
| V-084 | `Define`: reusable templates | missing | P2 |
| V-085 | `Pages` with history | partial | P2 |
| V-086 | `copy()`, `download()`, print | missing | P2 |
| V-087 | Transitions from motion tokens | missing | P2 |
| V-088 | Text functions | partial | P1 |
| V-089 | Dates, times and durations | done | P0 |
| V-090 | Locale formats, time zones, relative time | partial | P2 |

## V-076 `onClick`, `onChange`

- **What**: event props hold action lists. `onClick` on `Button`, `Link`, `MenuItem`;
  `onChange` on every control with `bind`, with the new value as `event`; `onSubmit`
  (V-046), `onClose` (V-061), `onTick` (V-079), `onLoad` (V-078).
- **Order**: the bound value is written first, then `onChange` runs, then the pane redraws.
- **Edge cases**: a click on a disabled button (nothing); a click while a request from the
  same button is pending (double submit: the newer request replaces the older, V-011); a
  press, drag off and release (no click); a double click (two clicks); `onChange` that
  writes the bound path (no loop); `event` used after a `confirm` or a `query` (kept with
  the held list); an event prop that is a value, not an action list (`bad-action`).

## V-077 Actions

- **What**: `set(path, value)`, `toggle(path)`, `append(path, item)`, `remove(path, index |
  x => cond)`, `reset(path?)`, `query(name, args?, into)`, `call(name, args?, into?)`,
  `open(target)`, `notify`, `confirm`. Paths must name `local.*` or `shared.*` (or a loop
  item standing for one).
- **Edge cases**: `append` to null (creates a list?) or to a non-list (error); `append`
  past 500 items; `remove` with an index out of range, a negative index, a lambda that
  matches all; `toggle` on null or a number; `reset()` with no path (all local) while a
  field has focus; `set(data.x, 1)` and `set(request.x, 1)` (`bad-action`); an action that
  errors mid-list (the rest: dropped or run?); values in later actions see writes of earlier
  ones; `set(local.a, local.a + 1)` twice in one list adds two.
- **Tests**: `views-runtime/tests/runtime.rs`, `views-catalog/tests/events.rs`.
- **Gaps**: `insert(path, index, item)`, `move(path, from, to)` (needed by V-083),
  `update(path, x => ...)`; `after(seconds, action)`.

## V-078 `onLoad`

- **What**: runs once in the life of a runtime, in the first frame in which the root's
  opening tag is whole; never again for later streaming or edits. May `set`, `query`,
  `notify`, `confirm`; `call` and `open` are refused without a `confirm` before them.
- **Edge cases**: `onLoad` attribute still streaming (held back; must not run a prefix of
  the list); an edit that changes `onLoad` after it ran (does not run again); a view shown
  in two panes (once per runtime); `onLoad` that opens a `Dialog` (allowed?); a failing
  `query` in it (the rest drops, `request.x.error` set).
- **Tests**: `views-runtime/tests/load.rs`, `views-gpui/tests/events.rs`.

## V-079 Timer

- **What**: `every` (at least 0.1 s), `running`, `repeat`, `onTick` with `event` counting
  runs from 1. Runs while the renderer names it each frame; in a hidden branch it stops and
  starts afresh when shown. A late timer fires once. At most 16; none without a clock.
  `Runtime::next_tick()` is the only real wait; tests move the fixture clock.
- **Edge cases**: `every` changing while running; `running` toggled (resume keeps the
  phase?); a timer inside `For` (one per instance, capped at 16); the window hidden or the
  machine asleep for an hour (fires once); time moving backwards; `onTick` that hides its
  own timer; a countdown reaching zero exactly; drift over 10 minutes.
- **Tests**: `views-runtime/tests/clock.rs`; corpus `focus-timer.view` (a `Timer`),
  `countdown.view` (`today()`).

## V-080 `If`, `For`

- **What**: `If when`; `For each`, `as` (default `item`), `index` (default `index`). Both
  expand in place with no wrapper. Loop instance state is keyed by `(node ID, instance)`.
  State for instances not rendered in a frame is dropped.
- **Edge cases**: `when` that is null, 0, `""`, `[]` (truthiness table); `each` that is
  null, a record, a number, text; 501 items; nested `For` with shadowed names; `key` on the
  child for identity when the list reorders; removing the first row while the second has
  focus; `If` flipping every frame; state inside an `If` that hides (dropped: a typed draft
  is lost).
- **Tests**: `views-runtime/tests/branch.rs`, `views-gpui/tests/branch.rs`.
- **Gaps**: no keyed loop instances for derived lists; no virtualization (V-111).

## V-081 `Else`

- **What**: shows when the `If` right before it among its siblings is hidden; `when` makes
  it an else-if; text between branches does not break the chain, any other element does;
  an orphan is `else-without-if` and draws nothing.
- **Edge cases**: `Else` after `For`; a comment between; an `Else when` after a final
  `Else`; a chain inside `Menu`; the `If` still streaming when the `Else` arrives.

## V-082 Key, focus, blur and hover events (missing)

- **Wanted**: `onKey` on `View` and containers with a fixed vocabulary of chords
  (`onKey={{ "cmd-k": ..., "escape": ... }}`), `onFocus`, `onBlur` on fields (validation on
  leave, V-047), `onHover` enter and leave with a state path (`hover={local.h}`), double
  click. Reader-started standing for keys and clicks; hover does not unlock `call` or `open`.
- **Edge cases to design for**: a chord the host or the platform owns (the host wins);
  keys while a text field has focus (the field wins except for declared chords); key repeat;
  hover events at 60 per second (state write only on enter and leave).

## V-083 Drag and drop, reorder (missing)

- **Wanted**: `For reorder` over a stored list (drag a row by a handle, a line shows the
  drop place, the list is rewritten by a move); drag between lists (`Board`, V-075);
  `onDrop` with the dragged item as `event`; keyboard reordering (pick up with Space, move
  with arrows, drop with Space, cancel with Escape) with announcements.
- **Edge cases to design for**: a drag that leaves the pane; auto-scroll near the edges;
  the list changing under a drag (shared state from another viewer); a drop on itself.

## V-084 `Define` (missing)

- **Wanted**: `<Define name="PriceRow" params="label amount">...</Define>` then
  `<PriceRow label="Seats" amount={x} />`; children passed through a placeholder; scoped
  names; no recursion (or bounded); counts against node limits where used.
- **Edge cases to design for**: use before definition while streaming; a name that shadows
  a catalog component (error); IDs of nodes inside an instance (definition node plus use
  site); state inside two uses stays separate.

## V-085 `Pages` (partial)

- **Today**: `Tabs`, or state with `If`/`Else`.
- **Wanted**: `Pages bind` with `Page name` children, `go(name)`, `back()`, a history stack
  per view, scroll position kept per page, optional host integration for the back gesture.

## V-086 `copy()`, `download()`, print (missing)

- **Wanted**: `copy(text)` (reader-started only, then a `notify`), `download(name, text)`
  and print or export through the host (V-096). All deny by default.

## V-087 Transitions (missing)

- **Wanted**: enter and leave of `If` branches, list insert, remove and move, value changes
  (progress, numbers), open and close of sections, from motion tokens (duration and easing
  names) only; off with reduced motion (V-095); never blocking input; never in screenshots.

## V-088 Text functions (partial)

- **Today**: 64 functions; text ones are `upper lower trim contains startsWith endsWith
  isEmail replace split indexOf padStart padEnd repeat join text plural len slice`.
- **Missing**: `title(text)`, `match(text, pattern)` with a bounded pattern language.
- **Edge cases**: counting in characters, not bytes (joined emoji, combining marks);
  `upper('ß')`; `replace` with an empty find; `split` with an empty separator; null inputs
  give null; size errors checked before building.

## V-089 Dates, times and durations

- **What**: `date`, `year`, `month`, `day`, `weekday` (0 = Monday), `addDays`, `addMonths`
  (clamped to month end), `daysBetween`, `today`, `now`, `formatDate` (tokens `yyyy MMMM MMM
  MM dd d EEEE EEE`), `formatTime` (`HH H hh h mm ss a`), `duration` (`4:05`, `1:02:05`).
- **Edge cases**: `date("2026-02-30")` (null); `addMonths(date(2026,1,31), 1)`; year 0 and
  9999; negative durations; `duration(86400)`; `formatTime` across midnight at an offset;
  12 a.m. and 12 p.m.; an unknown pattern token (literal).

## V-090 Locale, zones, relative time (partial)

- **Today**: English formats; the reader's UTC offset only.
- **Wanted**: number, currency, date and plural formats by the host's locale; zones by name
  with daylight saving; `relative(t)` ("3 minutes ago", "in 2 days") that refreshes; first
  day of the week; 12 or 24 hour by locale.

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Press | click or keyboard activation | `onClick` list runs in order | V-076, V-077 |
| Change | any control | bind written, `onChange` runs with `event` | V-076 |
| First show | first whole frame | `onLoad` runs once | V-078 |
| Tick | host time passes | `onTick` runs, frame redraws | V-079 |
| Branch | state changes | `If`/`Else`/`For` expand in place; instance state follows | V-080, V-081 |
| Held list | `confirm`, `query`, `call` | the rest waits, then runs or drops | V-062, V-011 |
