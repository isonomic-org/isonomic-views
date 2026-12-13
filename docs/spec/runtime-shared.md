# Shared state: change notices and copies kept in step

`shared` is the same for every viewer of a view. This file says how a viewer learns of a
change it did not make, and how copies of `shared` in different processes stay the same.

## Change notices

`SharedStore::subscribe(listener)` registers a `Listener` (`Rc<dyn Fn(&Change)>`) and gives a
`ListenerId`; `unsubscribe(id)` removes it. A `Change` names the path written (relative to
`shared`; empty for the starting record or a whole-record write) and the store's version after
it. Both methods have defaults that do nothing (`subscribe` gives `None`), so a store written
before them still works: its viewers read it at the start of each frame (`Runtime::sync`), and
the app calls `ViewPane::shared_changed` to ask for one.

A listener runs while the store is being changed, so it must not read or write the store or
the runtime that holds it. It only asks for a frame.

`MemoryStore` and `SyncedStore` tell their listeners of every write, the starting record when
it adds a field, and (`SyncedStore`) every write from another copy that changes the value.

`Runtime::watch_shared(listener)` and `unwatch_shared(id)` pass through to the store. A
`ViewPane` subscribes on its first frame and unsubscribes when it is dropped. On a notice it
schedules one task on the UI thread (one for a burst of notices); the task runs
`Runtime::sync` and asks for a frame only if the store's version moved past what the runtime
had seen. So a pane's own writes, which the runtime has already seen, cost no second frame,
and nothing polls.

## Copies kept in step: `SyncedStore`

`SyncedStore::new(replica)` is one copy of a view's `shared` state. Every copy of the same
state gets a different replica number from the host, and a number is never used again by a
new copy unless that copy first takes in the writes of the old one (`writes()`): two writes
with the same stamp are taken as one, so a reused number with a clock back at zero would
lose writes. The store makes no connection itself:

- `take_outgoing()` gives the writes made here since the last call, oldest first. The host
  sends them to every other copy over whatever channel it owns.
- `receive(writes)` takes writes from other copies, in any order, in batches or one at a time,
  and says whether the value changed.
- `writes()` gives every write that still counts; a copy that joins late takes it from any
  other copy.

A `Write` is a path, a value, a kind (`Set` replaces the value at the path; `Fill` adds the
missing fields of a starting record) and a `Stamp` (`clock`, `replica`). The clock of a copy
moves past every stamp it has seen, so a write made after hearing another has a greater stamp.
Stamps are ordered by clock, then by replica. A write from elsewhere whose clock is past
`MAX_CLOCK` (half of `u64::MAX`) is ignored, so a broken copy cannot stop the others' clocks.

### Conflict rules

1. Of two writes to the same path, the one with the greater stamp wins on every copy.
   Two writes that cross (made before either copy heard the other) have stamps that are
   ordered too: the greater clock wins, and on equal clocks the greater replica number.
2. A `Set` to a path hides every write under that path with a smaller stamp. A write under a
   path with a greater stamp than the `Set` above it is applied on top of it. Hidden writes
   are dropped, so a store holds at most one `Set` per path written, besides the starting
   records (one `Fill` for each runtime start that added a field).
3. A `Fill` (the starting record of a viewer's runtime) only adds fields that are missing, at
   any depth, so it never undoes a write, whenever it arrives. A `Set` to the whole record
   with a greater stamp hides it.
4. A write heard twice, or one a later write hides, changes nothing.

The value of a copy is its writes that still count, applied in stamp order over an empty
record. So two copies that have heard the same writes hold the same value, whatever the
order they heard them in. Tests: `crates/views-runtime/tests/shared_sync.rs` (crossing
writes, hidden writes, writes heard twice or in shuffled orders, the starting record, two
runtimes) and `crates/views-gpui/tests/shared_push.rs` (a pane redraws on another viewer's
change and stops listening when closed; two panes on linked copies converge).

Out of scope: presence, cursors and per-viewer permissions on shared state. Saving shared state
and deciding who may write it are the host's.
