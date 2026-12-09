# State, bindings, actions and the host (views-runtime)

## Scopes

| Scope | Who sees it | Saved | Written by |
| --- | --- | --- | --- |
| `local` | one viewer | no | actions, binds |
| `shared` | every viewer, identically | yes, through `SharedStore` | actions, binds |
| `data` | every viewer | no (host-owned) | read-only |

Starting values come from `<View local={{...}} shared={{...}}>`. When the document changes,
new fields are added and existing values are kept. `SharedStore` has an in-memory
implementation (`MemoryStore`); a collaborative store implements the same trait later. Every
viewer holds the same store; `Runtime::sync` picks up other viewers' changes by version.

`data.<name>` is requested from the host once per name; a denied request yields null and a
`host-denied` diagnostic. When the host's data changes it calls `Runtime::reload_data(name)`
(`None` for every name): the cached answer is dropped, the host is asked again for the names
the view reads, formulas that read them are recomputed and a stale `host-denied` is cleared;
`local` and `shared` are kept.

`Runtime::state(path)` reads any scope by a dotted path (`shared.seats`); `set_state(path,
value)` writes `local.*` and `shared.*` and refuses anything else, an empty segment, or a
value over a state limit (see Actions).

## Reactive cache

Each evaluated binding is cached per (node, prop, instance) with the state paths it read. A
write to a path invalidates only entries whose paths overlap it (one is a prefix of the other).
Inside `For`, the item variable maps to its stored path (`shared.items.3`) when the list is a
stored list, so `bind={item.done}` writes to the right place and dependencies are precise. A row
of a `For` with a `key` is its own instance, kept while rows move; rows whose keys repeat are
told apart by their count, so each keeps its own values and component state, and the loop
carries one `duplicate-key` warning. Inside another loop the warning stays while any row of the
outer loop repeats a key, and clears once none does or those rows leave. `Runtime::evals` counts
cache misses; a test asserts that moving a slider re-evaluates exactly the one binding that
reads it.

## Text and runs

`Runtime::runs(node, frame)` gives a node's content as styled runs: its text and
`{expression}` children and those of the inline tags inside it (`INLINE_TAGS`: Strong, Em,
Underline, Strike, Mono, Link), up to 16 levels deep. A run carries its text and a `RunStyle`
(five flags and the innermost `Link` node). Neighbouring runs never share a style, a
whitespace-only gap between two children is one space, the whole is trimmed, and its length is
bounded by the text limit. `Runtime::text` is the runs joined.

## Actions

`set(path, value)`, `toggle(path)`, `append(path, item)`, `remove(path, index | x => cond)`,
`reset(path?)`, `query(name, args?, into)`, `call(name, args?, into?)`, `cancel(name)`,
`open(target)`, `notify(text, tone?)`, `confirm(text | {title, text, ok, cancel, tone})`.
Several actions are separated by `;`. `event` holds the new value in `onChange`.
Paths must name `local.*` or `shared.*` state (or a loop item standing for one). A whole
scope (`set(local, 5)`) is not a path, and neither is a list position that does not exist
(`local.items[9]`, also the position just past the end or below 0; `append` adds an item)
or a name on a list (`local.items.name`), or a field of a number, a text, a true/false value
or a date (`local.count.x`): such an action stores nothing, gives `Effect::Error` and records
an `action` diagnostic. A path through null or a missing field makes the records it needs.
Writes follow the stored value: after an edit changes a starting value's type or drops a
field, the stored value is kept and written as it is, and `reset` takes the new starting
value (null for a dropped field).

`toggle` stores the opposite of true or false, and true for null; on any other value it is
refused. `append` and `remove` treat null as an empty list and refuse any other value that is
not a list. `remove` with a number takes it as a position, rounded down: past the end removes
nothing, below 0 is refused; with a condition it removes every item it holds for; with any
other value, every item equal to it. `open` with a blank target is refused. An action given
more arguments than it takes (`action_arity`) is refused.

A failed action leaves what the actions before it stored, and the list goes on: an error, a
refused `open` or `notify`. A `query` or `call` that fails, at the host or before it reaches
it (a bad argument or `into` path, an answer that cannot be stored), drops the rest, and so
does a `confirm` that is refused or has nothing to ask.

Stored state has a size limit, measured whole, so a value that holds itself
(`set(local.a, [local.a, local.a])`) or a `Timer` that appends cannot grow it without bound.
A write is refused when a list in the written value holds more than `max_list` (500) items,
a record in it or the record it adds a field to more than `max_record_fields` (500) fields,
or when its scope afterwards would hold more than `max_state_values` (50,000) values, counting
lists, records and items, or `max_state_text` (1 MB) of text and field names. A refused write
stores nothing, gives `Effect::Error` naming the limit, and in an action list records a
`limit-state` diagnostic; a request whose answer is refused so fails, at once or in
`settle`, and `request.NAME.error` says why. Starting values are not cut: the fields of a
record that starts too wide stay writable, and a scope that starts over the value or text
limit stores only a write that brings it back under. A loop variable shadows a scope of
the same name, so inside `<For as="local">` the path `local` is the item, for writes as for
reads. A list that does not parse runs nothing and records an `expr-syntax` diagnostic.

`notify` gives `Effect::Notify { text, tone }` for the renderer to show. The tone is `info`,
`success`, `warning` or `danger`; anything else is `info`. One action list shows at most
`MAX_NOTICES` (3), and a text is cut to `MAX_NOTICE_CHARS` (240).

`confirm` gives `Effect::Confirm(Ask)` and holds the rest of the list, with its loop variables
and its `event`, until `Runtime::answer(agree)`. Agreeing runs the rest (which may ask again);
declining drops it. `Runtime::asking()` is the open question. A view has one open question at
a time: a list that asks while one is open is an error and runs nothing further. A refused
`confirm` runs none of the later actions. Both ask the host first (`Host::notify`,
`Host::confirm`) because they draw outside the view's own box.

`query` and `call` go to `Host::query_begin` and `Host::call_begin` with a `Request { ticket,
name, args }`. `Reply::Now(value)` stores the value and the list goes on. `Reply::Later` gives
`Effect::Waiting { request, ticket }` and holds the rest of the list, with its loop variables
and `event`, until `Runtime::settle(ticket, answer)`: a value is stored and the rest runs; a
failure records a diagnostic and drops the rest. A failure at once also stops the list. A
newer request of the same kind and name replaces one still waiting (its answer is then
ignored), and at most `MAX_WAITING` (16) wait at once. `Runtime::waiting()` lists them.
A request also stops waiting, its rest dropped and a late answer ignored, when a list runs
`cancel(name)` (every query and call of that name; nothing waiting is no error, and the request
reads as neither pending nor failed), when the node whose list started it leaves the document,
or when `Runtime::set_request_timeout(Some(seconds))` is set and that much host time has passed
since it started (checked by `tick`; `request.NAME.error` says it timed out; a request that
began while the host gave no time counts from the first tick that has one). Each is told to
the host through `Host::cancel(ticket)`, and `cancel` and a timeout give
`Effect::Cancelled { requests }`. A request started from a row of a `For` belongs to the node
in the template, not to the row: taking the row out of the list leaves the request waiting,
and its answer runs the rest in that row's frame.

The read-only `request` scope holds, for the latest request of each name, `pending` (true or
false) and `error` (the message, or null): `request.orders.pending`. A name never requested
reads as null. Bindings that read it are recomputed when a request starts or ends.

`Runtime::load()` runs the root's `onLoad` list, once in the life of a runtime: not before the
root's opening tag has fully arrived (the root has a child or is closed), and never again for
later streaming or edits. A root without the prop counts as loaded at that same moment.

A list the reader did not start (`onLoad`) may `set`, `query`, `notify` and `confirm`, but a
`call` or an `open` in it is refused without asking the host: `Effect::Host { ok: false }`
and a diagnostic. A refused `call` ends the list as a failed one does. What follows a
`confirm` the reader agreed to is theirs and may do both. The standing of a list is kept
with the actions that wait for a request, so it holds across `Runtime::settle`.

## Pointer and keyboard events

`Runtime::hover(id, frame, inside)` runs `onHover` with `inside` as `event`. The pointer
passing over is no press, so the list stands as `onLoad` does: `call` and `open` need a
`confirm` first. `onFocus` and `onBlur` are dispatched as other events, with the field's value.
The renderer runs none of the three on a `disabled` control.

`Runtime::key(id, frame, name, in_field)` runs the root's `onKey` with the key's name as
`event` when `Runtime::wants_key` says so. A name lists the held modifiers in the order
`ctrl`, `alt`, `shift`, `meta`, then the key, joined by `+` ("ctrl+shift+k", "escape", "?").
A press is named by the key and the modifiers held, never by what Alt (Option, or AltGr,
which some platforms send as Ctrl and Alt) makes the key type: Option and `/` types `÷` and is
"alt+/", AltGr and `8` is "ctrl+alt+8". Only Shift changes the name. Letters are lower case
and a capital is `shift` with its letter ("A" is "shift+a"); any other character with Shift
held is named by the character Shift alone makes it type, without `shift`, whatever else is
held (Shift and `/` is "?", Ctrl, Shift and `/` is "ctrl+?", Option, Shift and `/` is
"alt+?"; "ctrl+/" is Ctrl and `/` alone). The typed character is used for that only when Alt
is not held; when it is, or the platform gives the key unshifted and says nothing of what it
types (no character, or with Ctrl or Meta the key itself), the character is the one Shift
types on that key on the US layout. A key the platform already gives as a character Shift
types there (`?` with Shift held) is that character, so Ctrl, Shift and `?` is "ctrl+?". Any
other key with no such character keeps its own, and with Ctrl or Meta also `shift`, so Ctrl,
Shift and that key is never Ctrl and the key alone.
`parse_key` reads a key as a view writes it, also "Esc", "cmd+Enter" or "ArrowUp", and
`key_name` names a key from what the platform reports, the key and the character it types;
both give None for no key, and `parse_key` for a name no press gets: `shift` with a character
that is no letter ("shift+/"), and `alt` with a character only Option types on the US Mac
layout ("alt+÷"; `option_key` gives the key to write, "alt+/"). With a `keys` list (or one
text) only the keys it names run `onKey`, at most `MAX_KEYS` (32) of them, and only text in
the list names a key. A list from a formula (`keys={local.keys}`) is not checked before it
runs: an entry that is no text or names no key runs on no key, entries after the first 32 are
not read and run on no key, and a value that is neither a list nor text runs on none;
without one every key runs it but one that may type a character (`is_typing`: one character
or space, with no modifier, `shift`, `alt`, or `ctrl` and `alt` together, the last two for
Option and AltGr; `meta`, or `ctrl` without `alt`, makes a chord). A key that may type never
runs it while a field has the focus (`in_field`): a control that takes typed text, listed or
not, so Option and AltGr type in a field. A focused button, checkbox or select takes no
typing, so its keys still run `onKey`. The validator reads one text in braces (`keys={"?"}`) as a list of one.

## Forms

`form.rs` and `rules.rs`. The fields of a `Form` are the `TextField`, `TextArea`,
`NumberInput`, `Select`, `Combobox`, `DatePicker`, `TimePicker`, `MonthPicker`, `TagInput`,
`RadioGroup`, `SegmentedControl`, `Rating`, `Slider`,
`Checkbox` and `Switch` nodes it shows now: `If`, `Else` and `For` are followed, and a
`Form`, `Dialog`, `Popover` or `Menu` inside it is not entered: each of those is a surface
or a group of its own, and the renderer and the validator draw the same line.
A field in a `Tab` that is not selected or in a closed `Section` still belongs to its form: which
tab or section is open is the renderer's state, and a form checks all of its steps.

`Runtime::field_problem(field, frame)` gives the first rule a field breaks (`Problem`), and
`Problem::text()` the line shown for it:

| Rule | Broken when | Line |
| --- | --- | --- |
| `required` | the value is null, blank text or an empty list; a `Checkbox` or `Switch` that is off; a `Rating` of 0 | This field is required. |
| `minLength` on `TextField`, `TextArea` | fewer characters | Use at least N characters. |
| `maxLength` on `TextField`, `TextArea` | more characters | Use at most N characters. |
| `min` on `NumberInput` | a smaller number | Enter N or more. |
| `max` on `NumberInput` | a larger number | Enter N or less. |
| `type="email"` on `TextField` | not shaped like an address (as `isEmail`) | Enter an email address. |
| `min` on `TimePicker`, `DatePicker`, `MonthPicker` | an earlier time; a day, or the first day of a range, before it; an earlier month | Pick T or later. |
| `max` on `TimePicker`, `DatePicker`, `MonthPicker` | a later time; a day, or the last day of a range, after it; a later month | Pick T or earlier. |

For `required`, a `TimePicker` that holds text that is no time of day holds nothing, and so
does a `DatePicker` that holds neither a day nor a first and a last day. A time is
`"HH:MM"` on the 24-hour clock (`parse_time`; seconds after it are read and dropped), and
a day is a date in the years 1 to 9999 or text that reads as one (`day_of`, `span_of`).
The limits of a `TimePicker` are read on either clock (`views_expr::parse_clock`: `"09:00"`,
`"9am"`, `"5:30 PM"`); the line names them on the 24-hour clock.

A `DatePicker` with `time` holds text like `"2027-03-14T09:30"` (`moment_of`: the day and,
where there is one, the minutes since midnight). Such a value is checked to the minute: a
`min` without a time stands for the start of its day and a `max` without one for its end,
and the line names a limit as it is written (`Pick 2027-03-14 09:00 or later.`). A value
without a time is checked by days. A `MonthPicker` holds text like `"2027-03"`
(`month_of`, which also takes the month a day lies in); the line names the month in words
(`Pick March 2026 or later.`), and for `required` text that is no month holds nothing.

`Runtime::today()` is the reader's day at the last frame, the day `today()` gives.

A field that holds nothing and is not required breaks no rule. Lengths count characters,
not bytes. A limit that is not a finite number (or a negative length) is no rule.

`Runtime::submit(form, frame)` runs `onSubmit` unless a field that is not disabled stops
it: one that breaks a rule, or one whose `error` is not blank. A stopped form is remembered
(`form_stopped`) until a submit goes through or the form is reset; while it is, the
renderer shows each field's broken rule. `Runtime::reset` sets every field bound to `local`
state to the value the view declared at that path, forgets the stop and runs `onReset`. A
key the declared state or a declared list row lacks resets to null; a field of a list row
the view did not declare (one added later) is left as it is. A form of more than 500 fields
(`MAX_FORM_FIELDS`) is never submitted: the try stops it like a field would, and
`Runtime::form_note` then gives the line that says why ("This form has more than 500
fields, so it cannot be submitted.") until a reset.

## Time

The runtime has no clock. `Runtime::tick()`, called by the renderer at the start of a frame,
asks `Host::time()` for a `Time { seconds, offset_minutes }` (seconds since 1970 in UTC; the
reader's offset from UTC) or nothing. Formulas read it through the scope name `$clock`:
`today()` is the reader's date, `now()` the seconds, and both are null without a clock.
Every formula of a frame sees the time of its tick, and bindings that use `today()`, `now()`
or `formatTime()` are computed again when it moves. A host may give a clock only after the
first frame or take it away: the formulas become null and timers stop without one, and start
afresh once it is there. A time that moves backwards, also from the last time known before
the clock went away, is shown as it is, but running timers and request timeouts keep the
wait they had left. A request's timeout counts from the time of the frame it started in,
or from the next frame with a time when that one had none.

A `Timer` runs while the renderer names it in each frame (`Runtime::timer(id, frame)`), so one
in a hidden branch stops and starts afresh when shown again. It first fires `every` seconds
after it was first named, then every `every` seconds counted from the frame in which it
fired; one that is several periods late fires once. `repeat` false fires a single time; `running`
false stops it. Written as text, `every="2"` is the period and `repeat="false"` and
`running="false"` are false. A pause written between frames holds before that frame's run, and
a one-shot timer that has run keeps no place under the limit; a timer that then gets a place
loses its `limit` warning. `event` in `onTick` counts the runs from 1. The period is at least
`MIN_TIMER_SECONDS` (0.1), at most `MAX_TIMERS` (16) run at once (more leave a `limit`
diagnostic), and without a clock none runs. `onTick` stands as `onLoad` does: no `call`
and no `open` without a `confirm`. `Runtime::next_tick()` is the wait until the next timer.

`Runtime::open_dialog(id, frame)` asks `Host::dialog` for a `Dialog` node whose value turned
true. A refusal writes `false` back to the bound path and leaves a diagnostic on the node; a
later grant clears it. `confirm` asks `Host::confirm` with its text, or its title when it has
no text. A `query` or `call` that fails at once, by a refusal or an error of its own, drops the
actions after it. `$clock` is always the host's time: a loop variable of that name does not
stand in for it. A diagnostic of a denied data name lasts through edits and streamed chunks,
and the name is not asked again. A viewer's own write to `shared` also picks up a change
another viewer made before it.

## The host

`trait Host { data, query, call, query_begin, call_begin, open, image, slot, notify, confirm,
dialog, time, cancel }`. Every method denies by default (the two `_begin` methods pass on to
`query` and `call`, and `cancel` does nothing); `DenyAll` is the default host. Views have no
network, files, data or images of their own. `FixtureHost` is an in-memory host for tests,
screenshots and the playground.

## Images

`Runtime::image(node, prop, frame)` evaluates the asset name and asks `Host::image` for its
bytes, once per name; the answer is kept until `forget_images`. A denial or failure is a
`host-denied` diagnostic on the node. A name that is a location (`is_location`: a URL, a data
URL, a path) is `url-not-allowed` and never reaches the host. Bytes over `MAX_IMAGE_BYTES`
(8 MB) are refused. `FixtureHost::with_image` grants an image in tests.
`Runtime::text_images(node, names)` asks for the pictures a `Markdown` body names the same way,
with one diagnostic for the node. `Runtime::open_link(node, prop, target)` runs `open(target)`
for a followed link, as an action in the node's `prop` would.

## Slots

`<Slot name="...">` is a place whose content the host draws, for things the engine cannot
render (an editor's rich text with its own undo and sync). `Runtime::slot(node, frame)` asks
`Host::slot(name)`; a denial (the default) is a `host-denied` diagnostic. A grant returns a
`SlotRequest { node, inst, name }`. The node ID and loop instance are stable while the view
streams and when unrelated source is edited, so the host can key its own state on them.
