# Features: engine (V-001 to V-016)

The headless core: source text in, a node map with stable IDs out, state and formulas on top,
a host that grants nothing by default. Crates: views-markup, views-expr, views-ir,
views-runtime, views-catalog. Spec: `docs/spec/markup.md`, `expressions.md`, `ir.md`,
`runtime.md`, `catalog.md`.

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-001 | Markup parser that never fails | done | P0 |
| V-002 | Stable node IDs | done | P0 |
| V-003 | Incremental re-parse while streaming | done | P0 |
| V-004 | Expressions | done | P0 |
| V-005 | Limits on formulas and views | done | P0 |
| V-006 | State scopes and the reactive cache | done | P0 |
| V-007 | Patches | done | P0 |
| V-008 | Validator | done | P0 |
| V-009 | Authoring guide and JSON Schema | done | P0 |
| V-010 | Host that denies by default | done | P0 |
| V-011 | Pending and error state of requests | done | P0 |
| V-012 | Host clock | done | P0 |
| V-013 | Shared state pushed to every viewer | missing | P3 |
| V-014 | State kept per viewer between sessions | missing | P2 |
| V-015 | `random()` with a host seed | missing | P2 |
| V-016 | Undo of state changes | missing | P2 |

## V-001 Markup parser that never fails

- **What**: `parse(src)` returns a tree for every input and every prefix of it. Tags are
  components, attributes are props (`"text"`, `'text'`, `{expression}`, bare means true),
  children are elements, text, `{expression}` and comments.
- **Behaviour at the end of the input**: a partial tag name is held back; an element shows
  with its complete attributes while a partial one is held back; partial `{...}` text is held
  back; a partial closing tag is ignored; `<!` and `<!-` are held back; text and literal
  bodies show, marked not complete; open elements close with `unclosed-tag`.
- **Text rules**: whitespace runs collapse to one space, whitespace-only runs drop, one
  boundary space is kept; eight entities (`&lt; &gt; &amp; &quot; &apos; &lbrace; &rbrace;
  &nbsp;`); braces match across nested brackets and string literals.
- **Recovery**: `stray-close`, `unquoted-value`, `stray-lt`, `duplicate-attribute`,
  `bad-attribute`, `too-deep`, `empty-expression`, each with a byte span. A closing tag that
  matches an ancestor closes everything above it. Depth past 128 is ignored.
- **Interactions**: none with a reader; the author (a model) sees diagnostics, the playground
  shows them with line and column.
- **Edge cases**: a multi-byte character cut by a chunk; `<` in text; `}` inside a string
  inside an expression; `{{ a: 1 }}` record literal as an attribute; a comment that never
  ends; CR LF line ends; a byte-order mark; NUL bytes; 256 KB of `<`; a tag name with a dash
  or a digit first; attribute with no name before `=`.
- **Source and tests**: `views-markup/src/{lex,scan,stream,lib}.rs`;
  `views-markup/tests/{markup,stream}.rs`.
- **Gaps**: no numeric entities (`&#8212;`); no fuzz target checked in (property tests only).

## V-002 Stable node IDs

- **What**: IDs never come from position. A re-parse is aligned with the previous map parent
  by parent: explicit `key` first, then a weighted longest common subsequence (identical
  complete subtree 3, same tag 1), then moved identical subtrees, then fresh IDs. IDs are
  never reused in a document's life.
- **Why it matters**: component state (text being typed, the focus, an open accordion, a
  slot's host state) hangs off `(node ID, loop instance)`.
- **Edge cases**: two identical siblings while the first is still streaming (`Val` then
  `Value {x}Val`); a duplicate `key`; a key that changes; wrapping a node in a new parent
  (ID is lost today: alignment is per parent); swapping two siblings with focus in one;
  deleting the first of N identical rows; an edit that changes only an attribute.
- **Source and tests**: `views-ir/src/{build,diff}.rs`, `views-ir/tests/ir.rs` (property
  tests: growing source keeps every node).
- **Gaps**: no cross-parent matching (wrap or unwrap drops state); loop instances are keyed
  by index unless the list is stored state, so reordering a derived list moves state.

## V-003 Incremental re-parse while streaming

- **What**: `Artifact::append` scans only the new text plus the construct the previous end
  cut off; the builder lowers only children finished since the last step. The result equals a
  full re-parse aligned with the previous map, map and patches.
- **Fallback**: unexpected parser state falls back to the full re-parse (known case: a
  duplicate `key` that rewrites a key while its tag is being written). Edits re-parse in full
  and rebuild the streaming state.
- **Edge cases**: one byte per chunk; a chunk boundary inside an entity, a quoted value, a
  nested brace, a closing tag; append after an edit; append that crosses a limit; an empty
  chunk; 2,000 nodes arriving in one chunk.
- **Source and tests**: `views-markup/src/stream.rs`, `views-ir/src/grow.rs`, `grow/`;
  `views-ir/tests/stream.rs`, `views-markup/tests/stream.rs`.
- **Gaps**: cost per append is not asserted (only equality); the fallback is silent.

## V-004 Expressions

- **What**: a small JavaScript-like formula language: literals, names (`local`, `shared`,
  `data`, `request`, loop variables, `event`), access, operators (`??`, `||`, `&&`, equality,
  comparison, `+ -`, `* / %`, unary `! -`, `? :`), calls to named functions, lambdas as
  arguments only, and `;`-separated action lists. 64 standard functions (`FUNCTIONS`).
- **Semantics**: pure and total; values are null, boolean, number, text, list, record, date;
  missing data is null and null flows through; `+` joins when either side is text;
  `date + n`, `date - date`; English formats.
- **Edge cases**: `1/0`, `0/0`, `-0`; `'a' < 1`; `null == false`; `[] == []`; deep
  `a.b.c.d` on null; `x => x => x`; a lambda capturing a loop variable; 48 nested
  parentheses; `1e309`; a string with an escaped quote; `a ? b : c ? d : e`; `??` with `||`
  without parentheses; text indexes in characters, not bytes; a name that shadows a function.
- **Source and tests**: `views-expr/src/*`; `views-expr/tests/expr.rs`.
- **Gaps**: `title`, `match` (V-088); no `let`; no spread; no template strings.

## V-005 Limits

- **What**: 2,000 nodes, depth 32, 256 KB source, 16 KB per text, 500 list items, 20,000
  expression steps, 8 ms render time per frame; parser depth 128, expression depth 48; 16
  timers, 16 waiting requests, 3 notices per list, 240 characters per notice, 8 MB per image.
- **Behaviour**: the builder cuts with `limit-*` diagnostics; the runtime returns an error
  value for list and step limits; the renderer skips the rest of a frame, shows a notice and
  sets `truncated()`.
- **Edge cases**: a limit crossed mid-stream then lifted by an edit; `repeat('x', 1e9)`
  (size checked before building); `For` over 501 items; a recursive-looking formula through
  lambdas; node 2,001 being a child of an open element.
- **Source and tests**: `views-ir/src/limits.rs`, `views-expr/src/eval.rs`,
  `views-gpui/src/pane.rs` (`FrameClock`).
- **Gaps**: no memory limit on state (`append` in a `Timer` grows `local` without bound up
  to list length; records are unbounded in width).

## V-006 State scopes and the reactive cache

- **What**: `local` (per viewer, not saved), `shared` (saved through `SharedStore`), `data`
  (host-owned, read-only), `request` (read-only). Starting values on `<View>`; when the
  document changes, new fields are added and existing values kept.
- **Cache**: each binding is cached per (node, prop, instance) with the paths it read; a
  write invalidates entries whose paths overlap. Inside `For`, the item variable maps to its
  stored path so `bind={item.done}` writes to the right place.
- **Interactions**: every control with `bind`; every action that writes.
- **Edge cases**: a starting value whose type changes in an edit; a field removed from the
  starting record; `set(shared.a.b.c, 1)` where `a` is null or a number; writing to a list
  index past its end; `bind` to a derived value (`bad-bind`); two controls bound to one path;
  a `For` over a filtered list with `bind` on the item.
- **Source and tests**: `views-runtime/src/{runtime,store}.rs`, `runtime/`;
  `views-runtime/tests/runtime.rs` (`evals` counts misses).
- **Gaps**: V-013, V-014; no derived named values (`let`/computed) so formulas repeat.

## V-007 Patches

- **What**: `insert`, `remove`, `move`, `set_prop`, `set_text`, `set_meta`. `diff` emits
  removes first (top of each removed subtree), then inserts, moves and changes in new
  document order; moves are minimal (longest increasing subsequence stays put).
  `apply(old, diff(old, new)) == new` is property-tested.
- **Consumers**: the renderer's reconciler today; a remote viewer or a recording later.
- **Edge cases**: move plus prop change on one node; remove a parent and insert a same-tag
  parent in one step; a patch list applied twice; serialization round trip.
- **Source and tests**: `views-ir/src/diff.rs`; `views-ir/tests/ir.rs`.

## V-008 Validator

- **What**: `validate(&Doc)`, `check(src) -> Report { ok, catalog, diagnostics }`. Codes:
  `root-not-view`, `missing-version`, `unknown-component`, `misplaced`, `invalid-child`,
  `bare-text`, `missing-prop`, `unknown-prop`, `bad-value`, `bad-class`, `literal-required`,
  `url-not-allowed`, `expr-syntax`, `unknown-name`, `unknown-function`, `bad-bind`,
  `bad-action`, `else-without-if`, parser and limit codes. Hints carry the nearest valid name.
- **Interactions**: the author's loop: write, read diagnostics as JSON, fix.
- **Edge cases**: a diagnostic on a node still streaming (must wait until complete); the same
  mistake 500 times (flooding); hints for a one-letter name; a prop valid on another
  component; severity when a prop is unknown but harmless.
- **Source and tests**: `views-catalog/src/validate.rs`, `validate/`;
  `views-catalog/tests/{catalog,corpus,events,fields,branches}.rs`.
- **Gaps**: no "fix" payload (a suggested replacement span); no cap on diagnostics per code.

## V-009 Authoring guide and JSON Schema

- **What**: `json_schema()` (2020-12, one definition per component, expressions as
  `{"$expr": "..."}`) and `authoring_guide(examples)` (rules, components, props, functions,
  actions, classes, tokens, limits, corpus examples). `cargo xtask guide` writes both; a test
  fails when stale.
- **Edge cases**: guide size against a model's context budget; the icon list held once
  (`$defs/icon`); a component added without an example.
- **Gaps**: no measured "can a model write it" score per component (see strategy).

## V-010 Host that denies by default

- **What**: `trait Host { data, query, call, query_begin, call_begin, open, image, slot,
  notify, confirm, dialog, time }`; every method denies; `DenyAll` is the default;
  `FixtureHost` for tests. A denied `data.<name>` is null plus `host-denied`.
- **Standing**: a list the reader did not start (`onLoad`, `onTick`) may `set`, `query`,
  `notify`, `confirm`, but `call` and `open` are refused without asking the host until a
  `confirm` the reader agreed to.
- **Edge cases**: a host that panics or blocks; `open` with a location-like target; a name
  with path separators; `call` inside `For` 500 times; a denied `notify` (drawn outside the
  view's box).
- **Source and tests**: `views-runtime/src/host.rs`, `load.rs`; `tests/load.rs`.
- **Gaps**: no per-view rate limit on host requests; no grant descriptions for a consent UI.

## V-011 Pending and error state of requests

- **What**: `Reply::Now` or `Reply::Later` with a ticket; `Runtime::settle(ticket, answer)`
  stores the value and runs the rest of the list, or records a diagnostic and drops it.
  `request.<name>.pending` and `.error` are readable; a newer request of the same kind and
  name replaces a waiting one; 16 wait at once.
- **Interactions**: press a button, see a spinner bound to `request.x.pending`, then the
  result or an error callout.
- **Edge cases**: settle a replaced ticket; settle twice; settle after the node left the
  document; a failure at once; the 17th request; `request.x` before any request (null).
- **Source and tests**: `views-runtime/src/request.rs`; `tests/request.rs`.
- **Gaps**: no timeout and no cancel (parity 5).

## V-012 Host clock

- **What**: `Runtime::tick()` asks `Host::time()` for `{ seconds, offset_minutes }`.
  `today()`, `now()`, `formatTime()` read `$clock`; without a clock the first two are null.
  All formulas of a frame see the same time; clock-dependent bindings recompute when it moves.
- **Edge cases**: midnight at the reader's offset; an offset of +14:00 or -12:00; time moving
  backwards; a clock granted after the first frame; a leap day.
- **Source and tests**: `views-expr/src/time.rs`, `views-runtime/src/clock.rs`;
  `tests/clock.rs`.

## V-013 Shared state pushed to every viewer (missing)

- **Wanted**: two viewers of one view see `shared` converge; `Runtime::sync` exists and picks
  up changes by version from one in-process store. Waits for a shared-state store (#9).
- **Edge cases to design for**: concurrent `append` to one list; `toggle` twice at once;
  offline edits; a viewer on an older document version; presence (who is looking).

## V-014 State kept per viewer between sessions (missing)

- **Wanted**: a saved per-viewer scope (a quiz's progress, a collapsed section) restored when
  the view is shown again. `local` is not saved today.
- **Edge cases**: the document changed since the save (shape migration); size cap; privacy
  (the host owns storage).

## V-015 `random()` with a host seed (missing)

- **Wanted**: shuffles and dice that are stable within a frame and across re-evaluation, and
  reproducible in tests. Formulas are pure, so the seed must come through scope like `$clock`.

## V-016 Undo of state changes (missing)

- **Wanted**: undo and redo of writes to `local` and `shared` per view, grouped per action
  list, with typing in one field coalesced.

## Not in the checklist

| ID | Feature | Mark | Note |
| --- | --- | --- | --- |
| V-101 | Create and update contract (`set_source`, `append`, `apply_edits`) | done | `docs/artifact-contract.md`; find/replace edits with unique matches |
| V-102 | Diagnostics with byte spans, line and column | done | shared by parser, limits, validator, runtime |
| V-103 | Playground: live source, diagnostics, replay as a stream | done | `views-playground` |

### V-101 Create and update contract

- **What**: `Artifact::create`, `append` (streamed text), `replace_source` and
  `apply_edits` (a list of `{find, replace}`). Edits apply in order; each `find` must occur
  exactly once in the source as it stands after the earlier edits, matched exactly,
  whitespace included. All or nothing: a failure changes nothing and names the edit's index.
- **Errors**: `not_found`, `ambiguous` (with a count), `empty`, `too_large` (past 256 KB).
- **What survives**: untouched nodes keep their IDs (V-002), so focus, typed text, scroll and
  `local` values stay; a new field in `local={{...}}` gets its starting value and existing
  values are not reset. The version rises by one per applied call.
- **Edge cases**: a `find` that crosses a tag boundary; one that matches inside a string
  literal and inside markup; an edit that makes the document invalid (applied, with
  diagnostics); an edit during a stream; a `replace` equal to its `find`; multi-byte text
  at the match boundary; 1,000 edits in one call.
- **Source and tests**: `views-ir/src/artifact.rs`, `docs/artifact-contract.md`;
  `views-ir/tests/ir.rs`.
- **Gaps**: no dry run; a failed edit does not say where the nearest match is; no limit on
  the number of edits per call.

### V-102 Diagnostics

- **What**: one `Diagnostic` shape for the parser, the limits, the validator and the
  runtime: `code`, `severity` (error or warning), `message`, a byte `span`, and from the
  validator a `node` and a `hint` when the fix is clear ("did you mean ...?"). The contract
  returns them to the model after a create or update; `ok` is false when any is an error.
- **Edge cases**: a span at the end of a partial stream; a span inside multi-byte text; the
  same problem on 500 loop rows (one diagnostic or 500?); a diagnostic whose node an edit
  removed; codes that change between catalog versions.
- **Source and tests**: `views-markup/src/lib.rs` and `views-ir/src/lib.rs`
  (`Diagnostic`), `views-catalog/src/validate.rs`; `views-catalog/tests/catalog.rs`.
- **Gaps**: line and column are computed only in the playground; no cap per code; no
  machine-applicable fix (a hint is prose); no stable list of codes in the guide.

### V-103 Playground

- **What**: a window with the source on the left, the live view on the right and the
  diagnostics underneath. Example buttons load corpus views. "Replay as a stream" feeds the
  source six bytes every 16 ms; the clock ticks every 250 ms.
- **Edge cases**: typing while a replay runs (ignored today); a view that floods notices; a
  source at the 256 KB limit; switching the system theme while open.
- **Source and tests**: `views-playground/src/app.rs`; `tests/offscreen.rs`.
- **Gaps**: no `--file`, `--replay` or `--press` arguments, no replay speed, no way to stop
  at a byte; these make the engine clips of `qa/videos.md` hard to repeat.

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Stream in | host appends text | new nodes appear in place; nothing already drawn moves or loses state | V-001 to V-003 |
| Edit | host applies find/replace | only changed nodes re-render; focus, typed text and open sections stay | V-002, V-007, V-101 |
| Write state | a control or an action | only bindings that read the path recompute, in the same frame | V-006 |
| Ask the host | `query`, `call`, `open`, `data`, image, slot | granted, denied with a diagnostic, or pending | V-010, V-011 |
| Clock moves | new frame | clock-reading bindings recompute; timers fire | V-012 |
| Limit hit | too much of anything | content is cut, a diagnostic or notice says so, no hang | V-005 |
