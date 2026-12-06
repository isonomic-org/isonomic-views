# QA plan: engine, part 2 (V-008 to V-016)

Part 1 is [01-engine.md](01-engine.md). Conventions: [README.md](README.md).

## V-008 Validator

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-008-01 | U | Every corpus view through `check`. | `ok` is true; no error diagnostics. |
| Q-008-02 | U | One minimal view per code: `root-not-view`, `missing-version`, `unknown-component`, `misplaced`, `invalid-child`, `bare-text`, `missing-prop`, `unknown-prop`, `bad-value`, `bad-class`, `literal-required`, `url-not-allowed`, `expr-syntax`, `unknown-name`, `unknown-function`, `bad-bind`, `bad-action`, `else-without-if`. | Exactly that code, with a span covering the offending token only, the node ID, a severity and a message that names the thing. |
| Q-008-03 | U | Near misses: `<Buton>`, `varient="primary"`, `tone="sucess"`, `class="gap-7"`, `icon="trash-2"`, `currancy(1)`. | A hint with the nearest valid name (`Button`, `variant`, `success`, `gap-6` or `gap-8`, `trash-can`, `currency`). |
| Q-008-04 | U | A one-letter unknown name (`<X>`), and a name far from everything. | No misleading hint. |
| Q-008-05 | U | `class="p-[13px]"`, `class="text-[#f00]"`, `class="hover:bg-muted"`, `class="md:gap-2"`, `class="m-2"`, `class="pl-2"`. | `bad-class` each, with a hint where a token equivalent exists (`gap` for margin, `px` for `pl`). |
| Q-008-06 | U | `<Image asset="https://x/y.png">`, `asset="data:image/png;base64,AA"`, `asset="/etc/passwd"`, `asset="../a"`, `asset="C:\\a"`, `<Slot name="http://x">`. | `url-not-allowed` each. |
| Q-008-07 | U | `version={"0.1"}`, `<For as={x}>`, `<Slot name={local.n}>`. | `literal-required`. |
| Q-008-08 | U | The same unknown prop on 500 elements. | Today: 500 diagnostics. Wanted: capped with an "and N more". |
| Q-008-09 | U | Validate a prefix of a view cut inside an element's attributes. | No `missing-prop` for a node that is not complete. |
| Q-008-10 | U | Serialize a `Report` to JSON and back; check field names. | `code`, `severity`, `message`, `span`, `node`, optional `hint`; stable across runs (sorted by span). |
| Q-008-11 | U | `onLoad={call("x")}`, `onLoad={confirm("ok?"); call("x")}`, `onTick={open("y")}`, `onClick={confirm("sure?")}`. | `bad-action`; ok; `bad-action`; a warning that nothing follows the `confirm`. |
| Q-008-12 | U | `notify("x", "loud")`, `set(local.a)`, `set(1, 2)`, `toggle(data.x)`, `frobnicate()`. | `bad-value`; `bad-action` (arity); `bad-action` (path); `bad-action`; `bad-action` with a hint. |

## V-009 Authoring guide and JSON Schema

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-009-01 | U | Run `cargo xtask guide`; compare with the checked expectation. | The staleness test passes; a change in the catalog without regeneration fails it. |
| Q-009-02 | U | Every component in the catalog. | Appears in the guide with every prop and an example; the example passes `check`. |
| Q-009-03 | U | Every function in `FUNCTIONS` and every action. | Appears in the guide with its signature. |
| Q-009-04 | U | Validate the tree form of every corpus view against `json_schema()` with a 2020-12 validator (a dev-dependency of the catalog tests only). | Valid. |
| Q-009-05 | U | The schema's `$defs/icon` and `$defs/inline`. | Each list appears once; lengths equal `icons().len()` and `INLINE_TAGS.len()`. |
| Q-009-06 | U | Guide size. | Under the budget (strategy V-009); the test prints bytes per section. |
| Q-009-07 | M | Give the guide alone to a model with ten prompts ("a tip calculator", "a table of orders with a status badge", ...). | Each result passes `check` with no errors. Record the failures by code. |

## V-010 Host that denies by default

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-010-01 | U | With `DenyAll`: read `data.x`; run `query`, `call`, `open`, `notify`, `confirm`; show an `Image`, a `Slot`, a `Dialog`; call `tick`. | Each is refused: null, `Effect::Host { ok: false }` or nothing shown, a `host-denied` diagnostic on the node; `today()` is null; no panic. |
| Q-010-02 | U | `onLoad={call("pay")}`. | Refused without asking the host (the fixture host records no call). |
| Q-010-03 | U | `onLoad={confirm("Pay?"); call("pay")}`; answer yes. | The host is asked for `pay` once. Answer no: never asked. |
| Q-010-04 | U | `onTick={open("doc:x")}`. | Refused without asking. |
| Q-010-05 | U | `onClick={open("doc:x")}`; `onSubmit={call("save", {v: event})}`. | The host is asked (reader-started). |
| Q-010-06 | U | `onLoad={query("a", local.x); call("b")}` with `Reply::Later`; settle `a`. | `b` is still refused after the settle (standing is kept with the held list). |
| Q-010-07 | U | `open("https://example.test")`, `open("javascript:alert(1)")`, `open("file:///x")`. | Passed to the host as text for the host to judge, or refused, as documented; never opened by the engine. |
| Q-010-08 | U | `For each={range(500)}` with `onClick={call("x")}` on each row's button; press one. | One request. |
| Q-010-09 | U | A `Timer every={0.1} onTick={query("poll", local.rows)}` for 60 s of fixture time. | Today: 600 requests. Wanted: the request budget refuses beyond the cap with one diagnostic. |
| Q-010-10 | U | `cargo xtask deps`. | The five headless crates have no network, file or process crates in their closure. |

## V-011 Pending and error state of requests

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-011-01 | U | `query("orders", local.rows)` with `Reply::Now([..])`. | Value stored; later actions ran; `request.orders.pending` false, `.error` null. |
| Q-011-02 | U | Same with `Reply::Later`. | `Effect::Waiting`; `pending` true; later actions not run; `Runtime::waiting()` lists one. |
| Q-011-03 | U | Settle with a value. | Stored; later actions ran with the original `event` and loop variables; `pending` false. |
| Q-011-04 | U | Settle with a failure. | Diagnostic; later actions dropped; `error` is the message; `pending` false. |
| Q-011-05 | U | Start `orders` twice; settle the first ticket, then the second. | The first answer is ignored; the second is stored. |
| Q-011-06 | U | Settle a ticket twice; settle an unknown ticket. | Ignored; no panic. |
| Q-011-07 | U | Start 17 different requests. | 16 wait; the 17th is refused with a diagnostic. |
| Q-011-08 | U | `request.never.pending`. | null. |
| Q-011-09 | U | A binding reads `request.orders.pending`; start and settle. | It recomputes exactly twice. |
| Q-011-10 | UI | `corpus/sales-report.view`: press the build button with the fixture host holding the answer. | Spinner and skeleton show; the button is disabled while pending; settling shows the report; a failure shows the callout with the message. |
| Q-011-11 | U | Remove the node that started a request, then settle. | The value is stored (state outlives nodes) and no action panics; documented. |

## V-012 Host clock

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-012-01 | U | No clock: `today()`, `now()`, `formatTime(now())`. | null each. |
| Q-012-02 | U | Clock at 2026-03-01T23:30:00Z with offsets -720, 0, +60, +840. | `today()` is 1 March or 2 March as the offset says. |
| Q-012-03 | U | Two bindings read `now()` in one frame. | Equal values. |
| Q-012-04 | U | Move the clock by one second; tick. | Clock-reading bindings recompute; others do not. |
| Q-012-05 | U | Move the clock backwards by an hour. | No panic; timers do not fire in a burst; documented. |
| Q-012-06 | U | Clock granted from the second frame on. | Values go from null to dates; bindings recompute. |
| Q-012-07 | U | 29 February 2028; 31 December 23:59:59 at +14:00. | Correct dates. |

## V-013 to V-016 (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-013-01 | U | Two runtimes on one convergent store; both `append(shared.items, x)` before syncing. | Wanted: both items present on both, same order. |
| Q-013-02 | U | Both `toggle(shared.on)` from false before syncing. | Wanted: both end on the same value. |
| Q-013-03 | UI | Two panes on one view; drag a slider in one. | Wanted: the other follows within a frame of the sync. |
| Q-014-01 | U | `saved={{ step: 1 }}`; set to 3; drop the runtime; make a new one with the same host. | Wanted: `saved.step` is 3. With `DenyAll`: 1, no diagnostic beyond the first denial. |
| Q-014-02 | U | Saved `{step: 3}`; document now starts `saved={{ step: "a", done: false }}`. | Wanted: `step` resets (type changed), `done` is false. |
| Q-015-01 | U | `random()` read in two frames, two bindings, two loop instances. | Wanted: stable per call site across frames; different between sites and instances; in [0, 1). |
| Q-015-02 | U | Two runtimes with the same seed; with different seeds. | Wanted: equal; different. |
| Q-015-03 | U | No seed from the host. | Wanted: null. |
| Q-016-01 | U | `set(local.a, 1); set(local.b, 2)` in one list; `undo()`. | Wanted: both restored in one step; `redo()` reapplies both. |
| Q-016-02 | UI | Type "hello" in a field; undo with focus outside the field. | Wanted: the whole word goes in one step. |
| Q-016-03 | U | A `query` then `set`; undo. | Wanted: state restored; no request is "undone" or re-sent. |

## V-101 to V-103 Create and update, diagnostics, playground

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-101-01 | U | `apply_edits` with one edit whose `find` occurs once. | Applied; untouched nodes keep their IDs; `local` and `shared` values kept; the version rises by one. |
| Q-101-02 | U | A `find` that occurs zero times; twice; an empty `find`; a `replace` that takes the source past 256 KB. | `not_found`, `ambiguous` with a count, `empty`, `too_large`; each names the edit's index; nothing changed. |
| Q-101-03 | U | Three edits where the second fails. | All or nothing: the first is not applied. |
| Q-101-04 | U | Two edits where the second's `find` exists only after the first is applied. | Both apply (edits apply in order). |
| Q-101-05 | U | A `find` that differs from the source only in whitespace. | `not_found` (the match is exact). |
| Q-101-06 | U | `replace_source` with a rewritten view sharing half its nodes. | Matching nodes keep IDs; the rest are fresh. |
| Q-101-07 | U | An edit that adds a field to `local={{...}}`; one that changes an existing starting value. | The new field has its starting value; the existing stored value is not reset. |
| Q-101-08 | U | A `find` that crosses a tag boundary; one that occurs once in markup and once inside a string literal. | Applied (text is text); `ambiguous` with a count of 2. |
| Q-101-09 | U | An edit while a stream is half way; a `replace` equal to its `find`. | As documented; no patches and no version change. |
| Q-101-10 | U | A `find` that differs from the source by one space. | Wanted: `not_found` with the line of the closest match and the first differing character. |
| Q-101-11 | U | 101 edits in one call; `check_edits` with one bad edit. | Wanted: `too_many`; the same error `apply_edits` would give, with nothing changed. |
| Q-102-01 | U | Every diagnostic from parser, limits, validator and runtime on one broken view. | Each has a byte span inside the source; spans of multi-byte text fall on character boundaries; sorted by span. |
| Q-102-02 | UI | The playground's line and column for a diagnostic on line 3 after a line of multi-byte text. | Counts characters, not bytes, in the column (or as documented). |
| Q-102-03 | U | The same wrong prop on 500 loop rows. | Wanted: at most 20 diagnostics for the code and one "and N more". |
| Q-102-04 | U | Every code the engine can emit against the generated guide. | Wanted: each has an entry; the test fails on a code with none. |
| Q-102-05 | U | A hint that is a plain replacement (`maxx` to `max`). | Wanted: carried as `{find, replace}`; applying it clears the diagnostic. |
| Q-102-06 | U | A diagnostic at the end of a half-streamed tag; the same view complete. | The span stays inside the source at every prefix; streaming-only codes are gone at the end. |
| Q-103-01 | M | Playground: load each example; type in the source; watch the view and the diagnostics. | The view follows every keystroke; diagnostics show line, column, code, message and hint; at most 40 listed. |
| Q-103-02 | M | "Replay as a stream" on each example. | Six characters every 16 ms; the button reads "Streaming" and is disabled until the end; source edits made during a replay are ignored; loading an example stops it. |
| Q-103-03 | M | Type in the source during a replay; let a view call `notify` from a `Timer` at 0.1 s. | Today: typing is ignored until the replay ends. The window stays responsive under the flood. |
| Q-103-04 | UI | `views-playground --file corpus/todo-list.view --replay --press 200,120`. | Wanted: opens on that view, replays it, presses the point; exits non-zero on a missing file. |

## Decisions needed

- Q-001-11: which duplicate attribute wins. Q-001-17: a partial entity at the end of input.
- Q-004-02 to Q-004-05: the operator table for null, errors and mixed types.
- Q-006-06 to Q-006-08: starting-value type changes; writes through non-records; writes past
  a list's end.
- Q-010-07: whether `open` filters targets before the host sees them.
- Q-011-11: what a settle does when its node is gone.
