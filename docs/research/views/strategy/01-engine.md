# Strategy: engine (V-001 to V-016)

How to harden what exists and build what is missing, in order. Each entry names the rule from
`CLAUDE.md` it must keep, the files it touches, and how to tell it is done. References are in
[../references/01-engine.md](../references/01-engine.md); tests in
[../qa/01-engine.md](../qa/01-engine.md).

## Order

1. V-001, V-002, V-003: fuzzing and cost bounds (no behaviour change).
2. V-005, V-010: flood limits on host requests and notices.
3. V-008: fix payloads and a cap per code.
4. V-004: specify null and error results per operator.
5. V-016, V-015, V-014: undo, random, saved scope (each a small runtime addition).
6. V-013: shared state, when the store exists.

## V-001 Parser that never fails

- **Keep**: rule 1 (never fails, no panics), rule 9 (small files).
- **Harden**:
  1. Add a fuzz target per entry point (`parse`, `Stream::push` with split points) under
     `crates/views-markup/fuzz`, excluded from the workspace so the headless allow-list is
     unchanged. Seed it with the corpus. The property is the existing one: no panic, a tree
     for every input, and `stream(chunks) == parse(whole)` at every step.
  2. Turn the "at the end of the input" table in `docs/spec/markup.md` into a table test
     with one row per scanner state in `scan.rs`; add an exhaustiveness check (a `match` with
     no wildcard over the state enum in the test helper) so a new state cannot ship without
     a row. This is the lesson of R-01-01 and R-01-05.
  3. Add numeric entities (`&#NNN;`, `&#xHH;`) with a bound on the value; an invalid one
     stays literal with a `bad-entity` warning.
  4. Normalise CR LF and strip a leading byte-order mark in the lexer; state it in the spec.
- **Do not**: add a recovery that guesses intent (auto-closing by tag knowledge). The parser
  knows no catalog; that separation keeps it total and small.
- **Done when**: 24 hours of fuzzing find nothing; the table test covers every state.

## V-002 Stable IDs

- **Keep**: rule 2.
- **Harden**:
  1. **Wrap and unwrap**: when a parent's children fail to match, try matching an unmatched
     old child against the single child of an unmatched new element (and the reverse) by
     fingerprint. This keeps field state when a model wraps a field in a `Row` or a `Card`
     during an update, the most common structural edit. Bound the search to direct
     grandchildren so cost stays linear.
  2. **Keyed loop instances**: let `For` take `key={item.id}` and key instance state by that
     value instead of the index (R-01-13, R-01-26). Needed by sorting (V-070), reordering
     (V-083) and virtualization (V-111). Without `key`, a stored list still keys by stored
     path as today.
  3. Emit an `unkeyed-list` hint from the validator when a `For` over a derived list
     (`filter`, `sortBy`) contains a control with state.
- **Risk**: a wrong match hands one field's text to another. Prefer a fresh ID whenever two
  candidates tie; test with identical siblings.
- **Done when**: the wrap property test passes: for every corpus view and every element E,
  wrapping E in `<Col>` keeps the IDs of E and its subtree.

## V-003 Incremental re-parse

- **Harden**:
  1. Assert cost, not only equality: count bytes scanned and nodes lowered per `append` in a
     debug counter and test that a 256 KB document fed in 64-byte chunks scans at most
     `2 x total + chunks x longest construct` bytes.
  2. Count fallbacks (`Artifact::fallbacks()`) and expose them in `cargo xtask report`; a
     corpus replay must report zero apart from the known duplicate-key case.
- **Done when**: both counters are in the report and guarded by tests.

## V-004 Expressions

- **Keep**: rule 4 (views-expr depends on nothing here), pure and total.
- **Do**:
  1. Write the operator table in `docs/spec/expressions.md`: for each operator, the result
     for null, for an error value, for mixed types (R-01-19 is the model). Then add one table
     test that is the spec.
  2. Decide and state the truthiness of `0`, `""`, `[]`, `{}` and null once; `If when`, `&&`,
     `||`, `!`, `? :`, `filter` and `count` must agree.
  3. Add `let`-free reuse through a `View` prop instead of syntax: `derive={{ total:
     sum(shared.rows, r => r.price) }}` evaluated lazily and cached like any binding, read as
     `derive.total`. It removes repeated formulas, the main source of step-limit hits.
- **Do not**: add statements, assignment, loops, user functions or regular expressions
  without a bound (V-088 handles `match`).

## V-005 Limits

- **Add**:
  1. A state size limit: total bytes of `local` plus `shared` (default 1 MB), checked on
     write; over the limit the write is refused with a `limit-state` diagnostic.
  2. Host request budget per view: at most N `query` or `call` starts per 10 seconds of host
     time (default 20), counted in the runtime from `Host::time`; over budget is a refusal
     with a diagnostic. Without a clock, a count per action list only.
  3. A decoded-pixel cap for images (V-028).
- **Keep**: every limit cuts or refuses and says so; none panics; all are fields of `Limits`
  so a host can lower them.

## V-006 State and the reactive cache

- **Harden**:
  1. Equality cut-off (R-01-25): when a write stores a value equal to the old one, do not
     invalidate. Typing the same character over a selection, or a `Timer` setting an
     unchanged value, then costs nothing.
  2. A cache size bound: entries are per (node, prop, instance); instances that were not
     rendered are already dropped. Assert that the entry count never exceeds
     nodes x props x live instances in a test.
  3. Starting-value migration rule, stated in the spec: when an edit changes a starting
     value's type, the stored value is replaced; when only the value changes, the stored
     value is kept. Emit a `state-reset` info diagnostic on replacement.
- **Add later**: `derive` (see V-004).

## V-007 Patches

- **Do**: version the serialized patch format (`{"v": 1, "ops": [...]}`) before anything
  outside the process reads it; add inverse patches (`invert(doc, patches)`) so a host can
  step a stream backwards in a replay (R-01-30).

## V-008 Validator

- **Do**:
  1. A `fix` on diagnostics where one exists: `{ span, replace }` (rename a prop to the
     nearest name, wrap a stray inline tag in `<Text>`, drop an unknown class). The chat
     runtime can apply fixes without a model round trip, or show them to the model.
  2. A cap per code (default 10) with a final "and N more" diagnostic, so one mistake
     repeated 500 times does not flood a model's context.
  3. Hold diagnostics for nodes that are not complete while streaming (some are held today;
     make it a rule tested per code).
  4. New warnings found by this sweep: `unkeyed-list` (V-002), `secret-in-shared` (a
     password field bound to `shared`, V-044), `image-without-box` (V-028), `icon-button-
     without-label` (V-094), `heading-skip` (V-094).
- **Keep**: codes are stable strings; a code is never renamed, only added.

## V-009 Guide and schema

- **Do**: measure the guide. Add `cargo xtask guide --stats` printing bytes per section, and
  a test that fails when the guide passes a budget (start at 48 KB; it is 44 KB today). When
  the catalog grows (groups 4 to 8 add about 25 components), split the guide into a core
  guide and per-category sections a host can include on demand, as R-01-34 does per catalog.
- **Add**: an authoring score. A fixed set of prompts per component, written once, with the
  expected `check()` result; run by the chat project's evaluation, not here (rule 8 forbids
  network in tests). This repository only stores the prompts and the checker.

## V-010 Host

- **Keep**: rule 7. Every new capability in this sweep (`copy`, `download`, file, print,
  export, saved scope, random seed, locale) is a `Host` method that denies by default.
- **Do**: add a `Grant` description to each method's request (`what`, `why` text from the
  view's `title`) so a host can show a consent prompt; add the request budget (V-005).
- **Do not**: add a "trusted view" switch. Standing comes only from a reader's action.

## V-011 Requests

- **Add**: `timeout` on `query` and `call` as an optional last argument in seconds, counted
  from host time (no real timer in the runtime); on expiry the request fails with
  `request.NAME.error = "timeout"` and a late answer is ignored like a replaced one. Add
  `cancel(name)` as an action. Both need only `request.rs`.

## V-012 Clock

- **Harden**: clamp time moving backwards (a frame never sees an earlier time than the last;
  timers do not re-fire); document it. Add the zone name to `Time` when V-090 lands.

## V-013 Shared state (missing, P3)

- **Wait for** the shared-state store (#9). **Prepare**: make every write to `shared` an
  operation value (`Set`, `Toggle`, `Append`, `Remove`) passed to `SharedStore::apply`
  rather than a whole-tree write, so a convergent store (R-01-39, R-01-40) can merge
  concurrent appends. `toggle` should be sent as "set to the value I computed", not "flip",
  so two viewers toggling at once converge on one state.

## V-014 Saved per-viewer scope (missing)

- **Do**: a fourth writable scope, `saved`, with starting values on `<View saved={{...}}>`,
  stored through `Host::load_saved` and `Host::store_saved` (deny by default: then it
  behaves as `local`). Version by a hash of the starting record's shape; on mismatch keep
  fields whose type still matches (R-01-41). Size-capped by the state limit.

## V-015 `random()` (missing)

- **Do**: `Host::seed()` gives a number once per runtime; the runtime puts it in scope as
  `$seed`. `random(key?)` is a pure hash of `(seed, node ID, instance, key)`, so it is stable
  across frames and re-evaluation and differs per call site. `shuffle(list, key?)` on the
  same basis. Re-rolling is `set(local.roll, local.roll + 1)` with `random(local.roll)`.
  Fixture hosts give a fixed seed, so screenshots are stable.

## V-016 Undo (missing)

- **Do**: record inverse operations per action list in the runtime (R-01-42); `undo()` and
  `redo()` actions and `Runtime::can_undo`; typing coalesces per field until focus leaves or
  0.5 s of host time passes; host requests are not undone, only state. Use the library's
  grouping rules (R-01-43). `shared` undo must be per viewer (undo my writes only) once
  V-013 lands.

## Not in the checklist

- **V-101 create and update**: add a dry-run (`check_edits`) that reports which edits would
  not match or match more than once, so the chat runtime can retry before applying.
- **V-102 diagnostics**: move line and column into a `LineIndex` in views-markup (R-01-56)
  so the contract, the playground and tests agree, counting characters; cap repeats at 20
  per code with one "and N more" entry; list every code with its meaning in the generated
  guide and fail the guide test on a code with no entry; where a hint is a plain
  replacement, carry it as `{find, replace}` so the model can send it back unchanged.
- **V-101 errors**: `not_found` carries the line of the closest match and the first
  differing character (R-01-53); a limit of 100 edits per call (`too_many`).
- **V-103 playground**: add `--file <view>`, `--replay` and `--press x,y` arguments
  (the idea of R-01-60, as arguments) so a clip is one command; add a speed control and a "stop at byte N" scrubber to the replay;
  it is the main tool for recording the streaming videos in `qa/videos.md`.
