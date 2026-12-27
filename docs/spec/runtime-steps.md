# Saved state, undo, watchers, focus and chance (views-runtime)

## The `saved` scope

`saved` is per-viewer state the host may keep between visits, for one artifact. It reads and
writes like `local`, by actions and by `bind`, and starts from `<View saved={{...}}>`. When the
view starts the runtime asks `Host::saved()` once: a record it gives is what the viewer saved
last time, and the starting record fills in the fields it lacks, at any depth, as an edit does
for `local`. A field the reader set is kept when the view's starting value changes, and a
field a later edit adds gets its starting value. A host that refuses (the default) keeps
nothing: `saved` then lives as long as the view, exactly like `local`, and `Host::save` is
never called. `Runtime::keeps_saved()` says which.

A write is held for `SAVE_AFTER` (1) second of the host's clock, so a burst of writes, as from
a slider, is sent once with `Host::save(value)` at the start of the next frame after that
second; without a clock it is sent at the start of the next frame. `Runtime::save_now()` sends
a held write at once, for an app that closes the view. `saved`, written out as JSON, may take
at most `MAX_SAVED_BYTES` (64 KB): a write past it stores nothing, gives `Effect::Error` and a
`limit-state` diagnostic. The state limits of `local` hold too. `reset(saved.x)` takes the
view's starting value. When the same viewer has the view open twice, as on two devices, each
copy writes its own record and the host keeps the last it was sent.

## Undo and redo

`undo()` and `redo()` take back and take again the reader's steps. A step is one act of the
reader: the list of one event, or the rest of a list after the reader agreed to a question,
with what the watchers ran after it. However many paths it wrote, it is undone whole: a step
keeps `local` and `saved` as they were before it, and undoing puts both back. Fields an edit of
the view added since keep their starting values. `shared` is never undone, since it is every
viewer's. A step that asked the host for something (a `query` or `call` granted, or taken for
later) cannot be taken back, so it is a boundary: the history before it is dropped, and it is
not a step itself. A new step drops what could be redone. At most `MAX_UNDO` (100) steps are
kept, the oldest dropped first. Lists the reader did not start (`onLoad`, timers) are no steps.

`undo()` and `redo()` give `Effect::Undone { back, scopes }`, naming the scopes that changed
(none when there was nothing to take), for the renderer or the host to announce.
`Runtime::undo`, `Runtime::redo` and `Runtime::can_undo` do the same from outside. The pane
takes cmd with z on macOS, ctrl with z elsewhere, to undo, and the same with shift and z, or
y, to redo, unless a field that takes typing has the focus: there the keys undo the typing.
What watchers wrote after a press is part of that press's step, so undoing the press takes
their writes back too. A watcher whose value the undo changed back sees the change on its next
look and runs again.

## Watchers

`<Watch value={...} onChange={...} />` runs actions when a value changes. It draws nothing.
`Runtime::run_watchers` looks at every shown watcher at the start of each frame
(`Runtime::tick`) and after each list the reader starts, in document order: one whose `value`
differs from what it saw last runs `onChange`, with the new value as `event`. A watcher runs at
most once per change and never while the view is drawn. Its first look only notes the value,
and so does the first look after its formula was edited, so a watcher that arrives, streams in
or is rewritten runs nothing by itself; a watcher still streaming is not looked at. Hidden by
an `If`, or inside a `For` or a `Table`, it is not shown and runs nothing; the validator warns
`misplaced` for one in a loop. Two watchers on one path both run, in document order.

What a watcher writes may change what another watches, or what it watches itself; they look
again, up to `MAX_WATCH_ROUNDS` (8) times. A watcher that writes a value it then sees again
unchanged settles. Past the rounds the watchers chase each other: the last to run is reported
with `watch-loop`, and they look again next frame. Nobody pressed anything, so as for a
`Timer`, `call` and `open` need a `confirm` first, and `focus` does not run.

## Focus and scroll

`focus(key)` moves the focus to the element whose `key` is `key`, and `scrollTo(key)` brings it
into sight. The key is written as text, or as a formula outside any `For`; `Runtime::keyed(key)`
finds the first such element in document order. A key no element has, as one not streamed in
yet, does nothing: `Effect::Error` and an `action` warning. Only the reader's own act may move
the focus: in a list the view runs by itself the action is refused, and the validator reports
it as `bad-action`. They give `Effect::Focus { key, node }` and `Effect::Scroll { key, node }`.

Once the frame has drawn it, the pane gives the focus to the first field that takes typing at
the element or inside it, or else the first button there; the target then announces itself by
its own name. A target the frame did not draw, in a closed tab or accordion or a hidden
branch, takes nothing. For both actions the pane then brings the element into sight: each
`ScrollArea` around it, from the innermost out to the pane itself, moves the least that shows
it, its top first when it is taller than the area. A target the frame did not draw moves
nothing. An app also hears `Effect::Scroll` through `ViewEvent::Acted`.

## Random numbers

`random()`, `randomInt(a, b)` and `shuffle(list)` (see [expressions.md](expressions.md)) draw
from a generator the host seeds: `Host::random_seed()`, asked the first time a view draws, the
same for every viewer of one artifact when the host gives one seed. One seed gives one
sequence, so tests and replays draw the same numbers; `FixtureHost` gives 0 unless made
`with_seed`. A host that gives no seed (the default) makes them an error. A number is drawn
only while an action runs: in a formula the view shows they are an error, so nothing on screen
changes from one frame to the next by chance, and the validator reports them there as
`random-outside-action`. Draw in an action and show what it stored.
