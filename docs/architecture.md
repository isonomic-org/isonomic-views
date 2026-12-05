# Architecture review (views)

Reviewed 5 December 2026 at `1fc9609`. What the engine is today, where its boundaries and data
paths run, what can go wrong, and the order to fix it in. Nothing in the code changed with
this review. Numbers are from this machine (16 cores, release build, software renderer):
`cargo xtask report`, plus throwaway tests that were deleted after the run. Each finding is
marked **confirmed** (reproduced) or **read** (from the source only).

## 1. Current architecture

A view is markup. It becomes a tree, then a flat node map with stable IDs, then live values,
then native components. About 15,500 lines of source and 6,100 of tests, 73 corpus views.

| Crate | Lines | Owns | Depends on |
| --- | --- | --- | --- |
| views-expr | 2,456 | formula lexer, parser, evaluator, `Value`, `deps`, functions | nothing here |
| views-markup | 932 | iterative never-failing scanner, `Stream` | nothing here |
| views-ir | 1,775 | `Doc`, ID alignment, `diff`/`apply`, `Artifact`, `Grow`, `Limits` | markup |
| views-runtime | 2,315 | scopes, reactive cache, actions, `Host`, requests, clock, timers | expr, ir |
| views-catalog | 2,970 | components, props, classes, icons, schema, guide, validator | expr, ir, runtime |
| ui | 7 | the one re-export of the component library | the library |
| views-gpui | 4,735 | `ViewPane`: walks the map each frame and builds components | all of the above |
| views-playground | 268 | editor, live pane, diagnostics, replay | gpui, ir, runtime |
| xtask | 272 | screenshots, report, guide, dependency allow-list | catalog |

The first five are headless; `cargo xtask deps` holds their dependency closure to an
allow-list and scans for file, network and process access.

## 2. Module boundaries

What holds:

- views-expr and views-markup are leaves. The headless crates build and test with no UI.
- Everything a view takes from outside goes through `Host`, which denies by default, and the
  runtime refuses `call` and `open` in lists the reader did not start.
- Only `ui` names the library; only `style.rs` reads the theme.
- `Artifact` is the single owner of source text and node map; streaming and full re-parse
  give the same map and patches, guarded by property tests.

Where the boundary is soft:

- **The patch boundary stops at the IR.** `Artifact` returns patches, but nothing below it
  consumes them. `ViewPane::refresh` hands the runtime a clone of the whole `Doc`
  (`views-gpui/src/pane.rs:210`), and the renderer rebuilds every element each frame. The
  contract's sentence "only the resulting minimal patches reach the renderer" is not yet
  true. This is the root of findings P1 and P2 below.
- **Two copies of the map.** `Artifact.doc` and `Runtime.doc` are separate owned values kept
  equal by cloning.
- **Tag names live in three places** with no compile-time link: the catalog's component
  table, the runtime (`If`, `Else`, `For`, `Timer`, `Dialog`, `INLINE_TAGS`) and the string
  matches in `render.rs`, `widgets.rs` and `display.rs`. A component added to the catalog and
  not to the renderer is found at run time, as the unknown-tag placeholder, not at build time.
- **views-catalog depends on views-runtime** (for `ACTIONS`, `INLINE_TAGS`, `is_location`).
  It works, but it makes the catalog a consumer of the runtime instead of the description
  both follow.
- **Limits are split.** `Limits` holds seven; about a dozen more are constants elsewhere
  (`MAX_NOTICES`, `MAX_NOTICE_CHARS`, `MAX_WAITING`, `MAX_TIMERS`, `MIN_TIMER_SECONDS`,
  `MAX_IMAGE_BYTES`, the 50,000-entry cache cap, the depth of 128 in the scanner, 48 in the
  formula parser, 16 for inline runs). A host cannot see or tune them in one place.

## 3. Data flow

```
chunk ─ Artifact::append ─ markup::Stream (rescans only the cut-off construct)
          └ Grow/Plan: lowers finished children, emits patches, applies them to Doc
edit ── Artifact::apply_edits ─ full parse ─ align to old IDs ─ diff ─ Grow::resync
          │
ViewPane::refresh ─ Doc cloned ─ Runtime::set_doc (prune caches, root defaults,
          │                                         fetch_data, sync)
frame ─ ViewPane::render: load() → tick() → overlays → sync() → walk from the root
          ├ If/Else/For expand through Runtime::branch / for_frames (Frame + Inst)
          ├ each prop: Runtime::eval → parsed cache → value cache keyed (node, prop, inst)
          ├ component state kept in `held` by (node ID, Inst); unseen loop rows dropped
          └ elements handed to the library for layout and paint
event ─ listener ─ write_bind / dispatch ─ Runtime::set ─ invalidate(path) ─ cx.notify()
host ── data, query/call (now or later via settle), image, slot, dialog, notify, time
```

Measured (`cargo xtask report`):

| | 641 nodes | 2,000 nodes |
| --- | --- | --- |
| Parse | 0.48 ms | 1.6 ms |
| Evaluate every binding | 0.70 ms | 2.6 ms |
| Build elements, cold / warm cache | 0.89 / 0.87 ms | 2.98 / 2.95 ms |
| Layout and paint, warm | 5.9 ms | 18.7 ms |
| Frame total against 16.7 ms | 8.0 ms, pass | 26.0 ms, miss |
| Streamed in 24-byte chunks, IR only | 2.5 ms | 7.9 ms, worst chunk 18 µs |
| The same with the pane's clone and `set_doc` | 55 ms | 732 ms, worst chunk 1.13 ms |

Three things follow. The IR's streaming is not the problem (3.9 µs per node). Layout and paint
dominate a frame, and the build step gains nothing from a warm value cache, so the reactive
cache saves formula work only. And the report measures `Artifact::append` alone: the path the
pane actually runs per chunk is about 100 times slower at the node limit and grows with the
square of the document.

## 4. Correctness risks

**C1. A long formula aborts the process (confirmed).** The formula parser bounds its own
recursion at 48 but builds chains in loops: `binary` (`views-expr/src/parser.rs:236`) for
`1+1+1+…` and `postfix` (`:278`) for `a.b.b.b…`. A 16 KB attribute gives a tree 8,190 deep.
`Evaluator::eval` (`eval.rs:168`) recurses once per level and the step limit (20,000) does
not stop it. Result: stack overflow and abort in a debug build even with an 8 MB stack, and
in a release build on a 2 MB stack (every spawned thread, every test thread). `deps`, the
validator's `walk` and `Expr`'s drop recurse over the same tree. This breaks rule 1.

**C2. Shared structure makes state exponentially large (confirmed).** `Runtime::set` checks
only the length of the outermost list (`runtime.rs:443`). `set(local.a, [local.a, local.a])`
doubles the logical size while memory stays flat, because values share. An 854-byte view
that does this 24 times in `onLoad` and shows `{local.a}` spends 1.5 s in `Value::to_text`
(`value.rs:158`) on the UI thread to produce text that is then cut to 16 KB; each further
doubling doubles the time, and a `Timer` can keep doubling without the reader. `==` and
`to_json` walk the same structure with no step charge. This breaks the promise in
`limits.rs` that a hostile view wastes only its own rectangle.

**C3. Two loop rows with the same `key` show the same values (confirmed).** `for_frames`
hashes `(node, key)` into the row's `Inst` (`runtime/text.rs:119`). Rows `a, a, b` get two
equal `Inst`s; the value cache and `held` are keyed by it, so the second row reads the first
row's cached values (`1, 1, 3` for items `1, 2, 3`) and shares its input state. Nothing
reports a duplicate key.

**C4. A viewer can miss another viewer's write (confirmed).** After its own write to
`shared`, a runtime sets `seen_version` to the store's version (`runtime.rs:457`) and drops
only the cache entries on its own path. If viewer B wrote `shared.x` since A last synced and
A then writes `shared.y`, A's `sync()` returns false and A keeps showing the old `x` until
something else touches it. It matters as soon as #9 (shared state pushed to viewers) lands.

**C5. A frame cut short by the time budget drops state (read).** Past `max_render_us`
(8 ms) `element` returns an empty box before it records the node as seen
(`render.rs:158`). Dialogs are protected ("a frame cut short decides nothing"), but
`held.retain` (`pane.rs:333`) and the timer sweep (`clock.rs:67`) are not: loop rows after
the cut lose their input state and mask, and timers under a skipped element start again.
The cut depends on machine load, so the same view behaves differently from frame to frame;
at 2,000 nodes the build step alone is 3 ms of the 8.

**C6. The value cache is cleared whole at 50,000 entries (read).** `runtime.rs:344`. Entries
of rows that no longer exist are never removed otherwise, so a view with a churning keyed
list climbs to the cap and then pays one frame that evaluates everything.

**C7. `apply` and `Doc::from_json` trust their input (read).** A `Move` under a node's own
descendant, or a stored map with a cycle, makes `preorder`, `depth` and `ancestors` loop
forever. Harmless while patches and maps only come from this process; a risk the day they
cross a wire.

**C8. The source grows without bound (read).** `Artifact::append` (`artifact.rs:93`) keeps
appending past `max_source`; only parsing stops there. `apply_edits` does check.

**C9. Fingerprints are 64-bit hashes with no check (read).** A collision in `align` hands an
ID to different content. It costs a wrong reuse of component state, not memory safety.

## 5. Performance risks

**P1. Every chunk clones the map and rescans every binding (confirmed, table above).**
`refresh` clones `Doc` (strings and two maps per node); `set_doc` then walks every binding of
every node in `fetch_data` (`runtime.rs:191`), cloning each dependency set. Removal in
`set_doc` is quadratic too (`removed.contains`, `:151`).

**P2. Every frame rebuilds everything (read, with the report).** One `cx.notify()` walks the
whole map. Per element: the `Node` is cloned whole (`render.rs:163`), its children list and
class string are cloned, an element ID is formatted and hashed, and `style::tokens` copies
the token set. Per prop read: two `String` allocations and an `Inst` clone to form the cache
keys (`runtime.rs:305`) before the lookup. A slider drag pays all of it per move.

**P3. Layout and paint are the largest share of a frame.** 18.7 ms at the node limit on the
software renderer. PROGRESS.md already says to measure on a real Mac first; that stands.
There is no culling: a `ScrollArea` or a long page builds what is off screen.

**P4. Invalidation scans the whole cache.** `invalidate` (`runtime.rs:397`) tests every
dependency of every entry with a string prefix compare on each write.

**P5. Inside `For`, one row's change re-evaluates every row.** Each row's frame carries the
list's dependencies, so a write to `shared.items.3.done` overlaps `shared.items` and drops
every binding of every row, including those that read no loop variable. `for_frames` itself
runs every frame and clones the variable list and a set of strings per row
(`runtime/text.rs:97`).

**P6. Scope lookups copy.** Each read of `data` in a formula clones the top-level map
(`runtime.rs:504`); each read of `request` builds a value.

**P7. Long text and literal bodies stream quadratically.** The scanner rescans the cut-off
construct from its start on every chunk, and each step emits `SetText` with the whole text.
A 16 KB paragraph in 24-byte chunks is about 5.6 MB scanned and as much patch payload; a
`Code` body near the 256 KB source limit is about 1.3 GB scanned.

**P8. An edit parses twice and aligns with a full table.** `refresh` re-parses, then
`Grow::resync` parses again to rebuild streaming state. `align` allocates `(h+1)(w+1)` cells
(`build.rs:381`): 32 MB for 2,000 siblings. If `resync` fails, every later chunk repeats the
full path. `diff` finds each child's index with a linear search (`diff.rs:49`).

**P9. Diagnostics are rebuilt per chunk and per frame.** `Grow::advance` rebuilds the whole
list each step (`grow.rs:136`); the playground runs the full validator, which parses every
formula again, in each `render` (`views-playground/src/app.rs:142`).

## 6. Plan, in order

Each step is one branch and pull request, with tests first and no change of behaviour
unless stated.

### Now: correctness (small, independent)

1. **Bound the formula tree (C1).** Count depth in the `binary` and `postfix` loops as the
   recursive paths do, so the parser refuses a chain deeper than a new `MAX_CHAIN` (try
   256, and check it against every corpus formula). Test: both 16 KB chains return a parse
   error on a 256 KB stack. Record the new limit in spec/expressions.md.
2. **Bound stored values (C2).** In `Runtime::set`, count the nodes of the value with a
   budget (`max_list * 64`, stopping at the budget, so the count is itself bounded) and
   refuse beyond it with a `limit` error. Make `to_text` and `to_json` stop at `max_text`
   instead of building first. Test: the doubling view gets a diagnostic and draws in under a
   frame.
3. **Duplicate keys (C3).** In `for_frames`, keep the keys seen; a repeat gets its index
   mixed into the hash and one `duplicate-key` warning on the `For`. Test: rows `a, a, b`
   show `1, 2, 3`.
4. **Shared writes (C4).** In `set`, compare the store's version before the write with
   `seen_version`; if they differ, `invalidate("shared")` before recording the new version.
   Test: the two-viewer sequence above.
5. **Truncated frames keep state (C5).** Skip `held.retain`, the `masked` sweep and the
   timer sweep when `truncated` is set, as dialogs already do. Test with the injected
   `FrameClock`.
6. **Stop appending past the limit (C8)** and reject cyclic `Move`s in `apply` (C7): both
   are a few lines with a property test each.

### Next: the streaming and frame path (measurable)

7. **Measure the real path.** Make `cargo xtask report` time `ViewPane::append`, not only
   `Artifact::append`, and print total and worst chunk. Add a headless bench for a slider
   drag (frames per write). Every later step is judged against these two numbers.
8. **Stop cloning the map (P1).** Give `Runtime` the map by shared reference: `Artifact`
   keeps `Rc<Doc>` and mutates through `Rc::make_mut`, or the runtime borrows the artifact's
   map for the frame. One copy, no clone per chunk. Expected: the 354 ms of clone time at
   2,000 nodes goes to zero.
9. **Feed patches to the runtime (P1).** `Runtime::apply(&[Patch])`: prune caches for
   `Remove`, re-read dependencies for `Insert` and `SetProp` only, re-evaluate the root's
   defaults only when the root's props changed. `set_doc` stays for full replacement. Use a
   set for removed IDs. Expected: per-chunk cost proportional to the patches, worst chunk
   back under the report's 1 ms target with a wide margin.
10. **Cheaper prop reads (P2).** Intern prop names (`&'static str` from the catalog, or a
    small symbol table) and key the caches by `(NodeId, PropId)` with a per-instance inner
    map, so a hit allocates nothing. Borrow the node in `element` instead of cloning it; pass
    child lists as slices from the shared map; compute tokens once per frame.
11. **Index invalidation (P4, C6).** Keep `path → entries` beside the cache so a write
    touches only what depends on it, and drop entries of instances not seen for a frame
    instead of clearing at 50,000.
12. **Precise rows (P5).** Record the list dependency on a row's frame only for bindings
    that read the loop variable; cache `for_frames` by the list value and key expression.

### Later: structural

13. **Retained subtrees (P2, P3).** After step 9 the pane knows which nodes changed. Keep
    built subtrees for unchanged, complete nodes whose dependencies did not move, and
    rebuild only the dirty path to the root. First confirm on a real Mac how much of the
    18.7 ms is the software renderer; if the library can cache layout for an unchanged
    subtree, use that rather than a cache of our own. Add culling for `ScrollArea`.
14. **Text streaming (P7).** Let the scanner resume inside text and literal bodies (keep the
    collapsed text and the scan position), and add an `append_text` patch so a growing
    paragraph sends only its new characters. This changes the patch set: agree it with the
    chat project first, as PROGRESS.md requires for the contract.
15. **Edits (P8).** Trim the common prefix and suffix of siblings before the alignment
    table; make `resync` reuse the parse that `reparse` just did; build a child-index map in
    `diff`.
16. **One description of components.** Move the action and inline-tag lists into the
    catalog (or a small shared crate below both), remove the catalog's dependency on the
    runtime, and have the renderer dispatch on a catalog enum so a component with no
    renderer arm fails to compile. Add a test that every catalog component appears in the
    corpus.
17. **One place for limits.** Move the runtime's constants into `Limits` with serde
    defaults, so the stored form stays readable and a host can tune them.
18. **Diagnostics (P9).** Keep a version on `Artifact`; cache the validator's result per
    version in the pane; in `Grow`, append to the list instead of rebuilding it.

## 7. What to leave alone

- The flat map with aligned IDs, and the rule that streaming equals a full re-parse. It is
  the part with the strongest tests and the best numbers.
- The iterative scanner. It is linear and cannot overflow the stack.
- Deny-by-default `Host` and the `unasked` rule for lists the reader did not start.
- `Value` sharing. It is why state writes are cheap; C2 is fixed by counting, not copying.

## 8. Open questions

- Does the chat runtime call `ViewPane::append` per chunk or per frame? Batching per frame
  hides P1 in practice but not its quadratic total.
- Will patches or maps ever cross a process boundary? If yes, C7 moves to "now".
- What is a frame worth on the target Mac? The order of steps 10 and 13 depends on it.
