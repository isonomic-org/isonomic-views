# State, bindings, actions and the host (views-runtime)

## Scopes

| Scope | Who sees it | Saved | Written by |
| --- | --- | --- | --- |
| `local` | one viewer | no | actions, binds |
| `saved` | one viewer | if the host keeps it ([runtime-steps.md](runtime-steps.md)) | actions, binds |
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
reads it. `each` that is null repeats nothing, without a word (data still loading); a record,
a number or a text repeats nothing and is a `bad-value` warning on the loop, with a hint to use
`range(n)`, `keys(r)` or `values(r)`. A table's `rows` is read the same way.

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

`set(path, value)`, `toggle(path)`, `increment(path, by?)`, `append(path, item)`,
`insertAt(path, index, item)`, `remove(path, index | x => cond)`, `if(cond, then, else?)`,
`reset(path?)`, `query(name, args?, into)`, `call(name, args?, into?)`, `cancel(name)`,
`open(target)`, `notify(text, tone?)`, `confirm(text | {title, text, ok, cancel, tone})`,
`focus(key)`, `scrollTo(key)`, `undo()` and `redo()` (the last four in
[runtime-steps.md](runtime-steps.md), with watchers and random numbers), and `copy(text)`,
`download(name, text)`, `print()` and `ask(text, context?)`.
A notification's text is cut to 240 characters (`MAX_NOTICE_CHARS`), and so is a question's
text; a question's title and its two labels are cut to 40 (`MAX_LABEL_CHARS`), counted in
characters, each cut ending in an ellipsis. Several actions are separated by `;`. `event` holds the new value in `onChange`.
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
refused. `increment` adds `by` (1 when left out; a negative number counts down) to a
number, and treats null as 0; a value or a `by` that is not a number is refused. `append`,
`insertAt` and `remove` treat null as an empty list and refuse any other value that is
not a list. `remove` with a number takes it as a position, rounded down: past the end removes
nothing, below 0 is refused; with a condition it removes every item it holds for; with any
other value, every item equal to it. `insertAt` puts the item before the position, rounded
down: at or past the end it goes last, below 0 or not a number is refused. `open` with a blank target is refused (target kinds:
[runtime-requests.md](runtime-requests.md)). An action given more arguments than it takes (`action_arity`) is refused.

`if(cond, then, else?)` in an action list runs the actions of one branch in its place: `then`
and `else` are each one action or a list of them (`[set(local.a, 1), notify("Done")]`), and a
missing `else` runs nothing. The condition is read when the `if` is reached, so it sees what
the actions before it stored; the actions after the `if` run after its branch, and a
`confirm` or a request inside a branch holds them too. Branches nest. A condition that fails
to evaluate runs neither branch, gives `Effect::Error` and records an `action` diagnostic.
The validator checks the actions of both branches as if they stood in the list.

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
(16 KB): `set`, `toggle`, `increment`, `append`, `insertAt` and `remove` from an action, and `Runtime::write_bind` from a field, cut every text
in the value they store (a text, or one inside a list or a record) to its first `max_text`
bytes, on a character boundary, and store the rest of the value as it is. A cut is a
`limit-text` warning on the node: for an action list until its next run, for a write through
`bind` until the node's next write that needs no cut. A text of exactly `max_text` bytes is
stored whole. A formula cannot build a longer text in the first place (see
[expressions.md](expressions.md)), so a cut text comes from outside the view: `event`, `data`
or state the host put there. `Runtime::fit_text` and `cut_text` give the same cut.

`notify` gives `Effect::Notify { text, tone }` for the renderer to show. The tone is `info`,
`success`, `warning` or `danger`; anything else is `info`. One action list shows at most
`Limits::max_notices` (3), and a text is cut to `Limits::max_notice_chars` (240). Lists nobody
pressed (`onLoad`, `onTick`) show at most `MAX_UNASKED_NOTICES_PER_MINUTE` (12) notices and
start at most `MAX_UNASKED_QUERIES_PER_MINUTE` (60) queries in a minute of host time; past that
the action is a refused host request (an `action` warning; a refused query drops the rest of
its list).

Rate caps over host time on notifications, questions and host requests are in
[runtime-requests.md](runtime-requests.md).

`confirm` gives `Effect::Confirm(Ask)` and holds the rest of the list, with its loop variables
and its `event`, until `Runtime::answer(agree)`. Agreeing runs the rest (which may ask again);
declining drops it. `Runtime::asking()` is the open question. A view has one open question at
a time: a list that asks while one is open is an error and runs nothing further. A refused
`confirm` runs none of the later actions. Both ask the host first (`Host::notify`,
`Host::confirm`) because they draw outside the view's own box.

`query`, `call`, `cancel` and the `request` scope are in [runtime-requests.md](runtime-requests.md).

`copy`, `download`, `print` and `ask` hand something out through the host, and only from a
press of the reader: a list started through one of `PRESSES` (`onClick`, `onSubmit`,
`onRowClick`, `onAccept`, `onAction`, `onOpen`). On load, from a timer, on a hover, a focus, a
key or a change, or after waiting for a late answer, each is a refused host request
(`Effect::Host { ok: false }` and an `action` warning) that never reaches the host; the
validator reports it as `bad-action`. Each asks the host, which denies by default:

- `copy(text)` asks `Host::copy`; granted, it gives `Effect::Copy { text }` and the renderer
  writes the clipboard. An empty text or one over `MAX_COPY_CHARS` (1,000,000) characters is
  an error, not cut.
- `download(name, text)` gives the host a `Download` (`Host::download`): the name through
  `file_name` (the part after the last `/` or `\`, without control characters and
  `: * ? " < > |`, trimmed of dots and spaces, at most `MAX_FILE_NAME_CHARS` (120), and
  `download.txt` when nothing is left) and the text, at most `MAX_DOWNLOAD_CHARS` (5,000,000).
  The host asks the reader where to save it.
- `print()` asks `Host::print` to print the view.
- `ask(text, context?)` gives the host a `Message` (`Host::message`): the trimmed text, at
  most `MAX_MESSAGE_CHARS` (4,000), and only the context the view attaches, written out in at
  most `MAX_CONTEXT_CHARS` (16,000). Nothing else of the view's state goes with it. The host
  may show the message to the reader before it is sent, and should when it was built from
  data. A host with no conversation denies it.

`download`, `print` and `ask` count as host requests for the rate caps.

## Files

A `FileInput` asks `Host::pick_files` when the reader presses it or drops files on it
(`Runtime::pick_files(id, frame, dropped)`). The `FilePick` carries a ticket, the declared
types (`accept`, a list or a text split at commas: extensions such as `.pdf`, types such as
`text/csv`, kinds such as `image/*`), the largest size (`maxSize`, at most and by default
`MAX_FILE_BYTES`, 100 MB), whether it takes several (`multiple`, at most `MAX_FILES`, 20) and
what was dropped, for the host alone. The host answers with a list of `{name, size, type,
asset}`, at once (`Reply::Now`) or later through `Runtime::files_chosen(ticket, answer)`; a
pick of a node that left the view, or that a newer pick of the node replaced, is ignored.
The runtime keeps a file only with an asset and a size, of a declared type and not over the
size, cleans its name as `download` does, and stores `{name, size, type, asset}` at `bind` (the
list with `multiple`, else the first file), then runs `onChange` with it. A file it does not
keep is a `limit-file` warning naming it; nothing kept leaves the value as it was. A refusal
is a `host-denied` warning. A disabled input asks nothing. The view never sees a path or
the bytes: the asset names the file for the host's own requests.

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

See [runtime-forms.md](runtime-forms.md).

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
dialog, copy, download, print, message, pick_files, time, random_seed, saved, save, cancel, contain_overlays }`. Every method denies by default (the two `_begin` methods
pass on to `query` and `call`, and `cancel` does nothing); `DenyAll` is the default host. Views have
no network, files, data or images of their own. `FixtureHost` is an in-memory host for tests,
screenshots and the playground.

## Images

`Runtime::image(node, prop, frame)` evaluates the asset name and asks `Host::image` for its
bytes, once per name; the answer is kept until `forget_images`. A denial or failure is a
`host-denied` diagnostic on the node. A name that is a location (`is_location`: a URL, an
address, a path; see [renderer-host.md](renderer-host.md)) is `url-not-allowed` and never
reaches the host. Bytes over `MAX_IMAGE_BYTES` (8 MB) are refused. Before any decoder sees
them, a picture whose header declares more than `MAX_IMAGE_PIXELS` (16 million) and a GIF or
WebP that ends before its last block are refused with `limit-image`; an SVG keeps only what its
own bytes hold (outside `href`s and `@import`s are taken out). `forget_refused_images` forgets
only the names the host refused. `FixtureHost::with_image` grants an image in tests.
Pictures in `Markdown` and followed links: [renderer-host.md](renderer-host.md).

## Slots

`<Slot name="...">` is a place whose content the host draws, for things the engine cannot
render (an editor's rich text with its own undo and sync). `Runtime::slot(node, frame)` asks
`Host::slot(name)`; a denial (the default) is a `host-denied` diagnostic. A grant returns a
`SlotRequest { node, inst, name }`. The node ID and loop instance are stable while the view
streams and when unrelated source is edited, so the host can key its own state on them.
