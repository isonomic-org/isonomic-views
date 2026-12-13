# State, bindings, actions and the host (views-runtime)

## Scopes

| Scope | Who sees it | Saved | Written by |
| --- | --- | --- | --- |
| `local` | one viewer | no | actions, binds |
| `shared` | every viewer, identically | yes, through `SharedStore` | actions, binds |
| `data` | every viewer | no (host-owned) | read-only |

Starting values come from `<View local={{...}} shared={{...}}>`. When the document changes,
new fields are added and existing values are kept, at any depth: a field added inside a
record the state already holds (`form.email` beside a typed `form.name`) gets its starting
value, while a value the state holds is kept, null included, and so is a value of another
kind than the new start. A changed starting value does not replace what is held; only a field
whose starting value was null and that still holds null takes a new start (a start that read
`data` before it arrived). A field dropped from the start stays. `SharedStore` has an in-memory
implementation (`MemoryStore`) and one kept in step with copies elsewhere (`SyncedStore`).
Viewers in one process hold the same store; `Runtime::sync` picks up other viewers' changes by
version, and a store that tells of changes makes the pane redraw without polling: see
[runtime-shared.md](runtime-shared.md).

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
stored list, so `bind={item.done}` writes to the right place and dependencies are precise. In a
list with a `key`, a write through the item finds its row by key when it is made, so it lands
on the row the reader saw even after rows above it were added, removed or moved (by another
viewer, or while the reader types); a row that is gone refuses the write and nothing is
stored. Rows whose keys repeat are found by their count. The rows of a stored list depend on
the list's order and length only: a write inside one row re-evaluates that row's readers, a
write to the list or above it every row. A keyed row keeps its instance when it moves, but a
value cached at another position is not used, so a row whose key passes to another row (a
write to `rows.0.id`) shows its own values. The rows of a computed list (`filter(...)`) depend on
all the list reads. A write of the value already held (every step of its path present)
stores nothing, re-evaluates nothing and does not raise the store's version. A
of a `For` with a `key` is its own instance, kept while rows move; rows whose keys repeat are
told apart by their count, so each keeps its own values and component state, and the loop
carries one `duplicate-key` warning. Inside another loop the warning stays while any row of the
outer loop repeats a key, and clears once none does or those rows leave. `Runtime::evals` counts
cache misses; a test asserts that moving a slider re-evaluates exactly the one binding that
reads it.

A new document reaches the runtime two ways. `set_doc(doc)` takes a whole map and looks at all
of it. `apply(next, patches)` takes the patches an `Artifact` change returned together with
its new map: it copies only the nodes the patches name (and the parents whose child lists
change, and everything under a removed node), drops the parsed formulas, cached values,
diagnostics and repeated-key warnings of removed nodes only, re-checks the action lists of the
nodes it copied, and asks the host only for data names those nodes read. The result is the one
`set_doc(next)` gives: the same map, diagnostics, state, values and number of evaluations,
checked after every streamed character and across line removals, swaps and edits of every
corpus view and across mixed random changes under tight limits. The work is that of the
patches, plus copying the child lists of the parents they touch and the map's list of
diagnostics. Patches that do not lead to `next` are caught when the maps then differ in size,
and the whole map is taken instead (`fallbacks`, hidden, counts it); builds with debug
assertions also check that the maps are equal. A value cached in a row of a loop also
keeps the source of the loops around it (`each`, `rows`, `items`, `as`, `index`, `key`): once
that changes the value is not used, so every row reads the item it has now. A cached value whose formula changed is still recomputed
on next use, as before. `doc_work` (hidden; for tests) counts the nodes and table entries
updates looked at: one row streamed into a view of over 2,000 nodes costs `apply` 10, against
3,500 for `set_doc`.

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
it (a bad argument or `into` path, an answer that cannot be stored), drops the rest (a
request gives `Effect::Host { ok: false }`, see [runtime-requests.md](runtime-requests.md)),
and so does a `confirm` that is refused or has nothing to ask.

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

No write by a field or an action stores a text longer than the text limit, `max_text`
(16 KB): `set`, `toggle`, `append` and `remove` from an action, and `Runtime::write_bind` from a field, cut every text
in the value they store (a text, or one inside a list or a record) to its first `max_text`
bytes, on a character boundary, and store the rest of the value as it is. A cut is a
`limit-text` warning on the node: for an action list until its next run, for a write through
`bind` until the node's next write that needs no cut. A text of exactly `max_text` bytes is
stored whole. A formula cannot build a longer text in the first place (see
[expressions.md](expressions.md)), so a cut text comes from outside the view: `event`, `data`
or state the host put there. `Runtime::fit_text` and `cut_text` give the same cut.

`notify` gives `Effect::Notify { text, tone }` for the renderer to show. The tone is `info`,
`success`, `warning` or `danger`; anything else is `info`. One action list shows at most
`Limits::max_notices` (3), and a text is cut to `Limits::max_notice_chars` (240).

Rate caps over host time on notifications, questions and host requests are in
[runtime-requests.md](runtime-requests.md).

`confirm` gives `Effect::Confirm(Ask)` and holds the rest of the list, with its loop variables
and its `event`, until `Runtime::answer(agree)`. Agreeing runs the rest (which may ask again);
declining drops it. `Runtime::asking()` is the open question. A view has one open question at
a time: a list that asks while one is open is an error and runs nothing further. A refused
`confirm` runs none of the later actions. Both ask the host first (`Host::notify`,
`Host::confirm`) because they draw outside the view's own box.

`query`, `call`, `cancel` and the `request` scope are in [runtime-requests.md](runtime-requests.md).

`Runtime::load()` runs the root's `onLoad` list, once in the life of a runtime: not before the
root's opening tag has fully arrived (the root has a child or is closed), and never again for
later streaming or edits. A root without the prop counts as loaded at that same moment.

A list the reader did not start (`onLoad`) may `set`, `query`, `notify` and `confirm`, but a
`call` or an `open` in it is refused without asking the host: `Effect::Host { ok: false }`
and a diagnostic. A refused `call` ends the list as a failed one does. What follows a
`confirm` the reader agreed to is theirs and may do both. The standing of a list is kept
with the actions that wait for a request, so it holds across `Runtime::settle`.

## Pointer and keyboard events

See [runtime-events.md](runtime-events.md).

## Forms

`form.rs` and `rules.rs`. The fields of a `Form` are the `TextField`, `TextArea`,
`NumberInput`, `Select`, `Combobox`, `DatePicker`, `TimePicker`, `MonthPicker`, `TagInput`,
`RadioGroup`, `SegmentedControl`, `Rating`, `Slider`,
`Checkbox` and `Switch` nodes, and each `Field` (only its `error` counts), it shows now: `If`, `Else` and `For` are followed, and a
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

`pattern` on a `TextField` or a `TextArea` names a shape from a fixed list (`PATTERNS`):
`digits`, `letters` (any script), `alphanumeric`, `slug` (lowercase ASCII letters and digits
in runs joined by single dashes) or `phone` (7 to 15 digits, perhaps after `+`, with spaces,
dashes, dots or brackets between). Each is checked in one pass over the trimmed text, so no
text makes a check slow; there is no expression language to backtrack. A name not on the
list asks for nothing (the validator calls it a `bad-value`). It is checked after the
lengths and before the address of an `email` field; its line is `pattern_text` ("Use digits
only.").

`Runtime::field_line(id, frame)` is the line of the first broken rule: the field's own words
for that rule in its `messages` record, keyed by the prop that sets the rule (`required`,
`minLength`, `maxLength`, `min` and `max`, also for times and days, `type` for the address,
`length` for every rule of a `CodeInput`, `pattern`), or else the standard line. Words that
are null or blank give the standard line. Only the line changes: the rule is the same.

`Runtime::submit(form, frame)` runs `onSubmit` unless a field that is not disabled stops
it: one that breaks a rule, or one whose `error` is not blank. `event` in it is
`Runtime::form_values`: a record of each field's value that is not disabled, under the last
part of the path it is bound to (`local.email` gives `email`, `row.qty` gives `qty`); when
two fields end in the same name the first in document order keeps it. A bind path that ends
in a list index (`local.tags.0`) gives that index as text (`"0"`) for its key. While a
request that the form's `onSubmit` started waits for its answer (`form_pending`), a submit
does nothing. A request that is never answered keeps the form pending until it stops
waiting another way: `cancel(name)`, the host timeout, a newer request of the same name, or
the form leaving the view.
`form_first_problem` names the first field in document order that stops a submit. A stopped form is remembered
(`form_stopped`) until a submit goes through or the form is reset; while it is, the
renderer shows each field's broken rule. `Runtime::reset` sets every field bound to `local`
state to the value the view declared at that path, forgets the stop and runs `onReset`;
with `resetShared` on the form it also sets every field bound to `shared` state to the
value the view declared, each a write the store may refuse. Without it shared state is
left alone. A
key the declared state or a declared list row lacks resets to null; a field of a list row
the view did not declare (one added later) is left as it is. A form of more than 500 fields
(`Limits::max_form_fields`) is never submitted: the try stops it like a field would, and
`Runtime::form_note` then gives the line that says why ("This form has too many fields, so
it cannot be submitted.") until a reset.

Inside a `Form` a formula reads `form` (see `form_scope.rs`): `valid` (no field would stop
a submit now), `dirty` (a bound field differs from what the view declared) and `errors` (the
line of each field that would stop a submit). It is never cached; a field's `error` that
reads it gets null. Outside a form `form` is an unknown name.

## Time

The clock, `today()`, `now()` and the `Timer` component are in [runtime-time.md](runtime-time.md).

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
dialog, time, cancel, contain_overlays }`. Every method denies by default (the two `_begin` methods
pass on to `query` and `call`, and `cancel` does nothing); `DenyAll` is the default host. Views have
no network, files, data or images of their own. `FixtureHost` is an in-memory host for tests,
screenshots and the playground.

## Images

`Runtime::image(node, prop, frame)` evaluates the asset name and asks `Host::image` for its
bytes, once per name; the answer is kept until `forget_images`. A denial or failure is a
`host-denied` diagnostic on the node. A name that is a location (`is_location`: a URL, an
address, a path; see [renderer-host.md](renderer-host.md)) is `url-not-allowed` and never
reaches the host. Bytes over `MAX_IMAGE_BYTES` (8 MB) are refused. `FixtureHost::with_image`
grants an image in tests.
Pictures in `Markdown` and followed links: [renderer-host.md](renderer-host.md).

## Slots

`<Slot name="...">` is a place whose content the host draws, for things the engine cannot
render (an editor's rich text with its own undo and sync). `Runtime::slot(node, frame)` asks
`Host::slot(name)`; a denial (the default) is a `host-denied` diagnostic. A grant returns a
`SlotRequest { node, inst, name }`. The node ID and loop instance are stable while the view
streams and when unrelated source is edited, so the host can key its own state on them.
