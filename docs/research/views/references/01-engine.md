# References: engine (V-001 to V-016)

Where other codebases build the same thing. Every path was checked against the repository's
default branch on 6 December 2026; `isonomic-ui` paths are in the sibling checkout at `UI_REF`.
Read the code for the idea; copy nothing (licences differ, and this engine's rules differ).

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-01-01 | V-001 | fb55/htmlparser2 | `src/Tokenizer.ts` | A hand-written state machine over a buffer that grows: every state has a defined behaviour at the end of the input, and `write` resumes from the saved state. The model for "held back" constructs. |
| R-01-02 | V-001 | inikulin/parse5 | `packages/parse5/lib/tokenizer/index.ts`, `packages/parse5/lib/parser/open-element-stack.ts` | The standard's error recovery, in code: a stack of open elements, and a closing tag that pops everything above its match. Our "closes everything above it" rule is the simple form of this. |
| R-01-03 | V-001 | vuejs/core | `packages/compiler-core/src/tokenizer.ts`, `packages/compiler-core/src/parser.ts` | A template tokenizer with attribute and interpolation states and error codes with positions; how `{{ }}` delimiters are matched inside attribute values. |
| R-01-04 | V-001 | sveltejs/svelte | `packages/svelte/src/compiler/phases/1-parse/index.js` | A recovering "loose" parse mode for editors: unclosed tags are closed and the tree is still returned with errors attached. |
| R-01-05 | V-001 | vercel/ai | `packages/ai/src/util/fix-json.ts`, `packages/ai/src/util/parse-partial-json.ts` | The same problem for JSON: a state machine that completes any prefix of a streamed object. Shows which constructs are shown and which are dropped at the cut. |
| R-01-06 | V-001 | thetarnav/streaming-markdown | `smd.js` | A streaming Markdown parser that only ever appends to its output: tokens open, grow and close, nothing is re-rendered. The proof that "paint while it streams" needs an append-only scanner. |
| R-01-07 | V-001 | rust-lang/rust-analyzer | `crates/parser/src/parser.rs`, `crates/parser/src/event.rs` | A parser that never fails: events, error nodes and markers; every input gives a tree. |
| R-01-08 | V-001 | zesterer/chumsky | `src/recovery.rs` | Named recovery strategies (skip until, nested delimiters). The vocabulary for describing our recoveries in the spec. |
| R-01-09 | V-001 | DioxusLabs/dioxus | `packages/rsx/src/element.rs`, `packages/rsx/src/partial_closure.rs` | Markup-like syntax in Rust parsed tolerantly so that half-typed input still yields a tree for tooling. |
| R-01-10 | V-002 | facebook/react | `packages/react-reconciler/src/ReactChildFiber.js` | Keyed child reconciliation: match by key, then by position and type; what state is kept and lost. Our aligner goes further (subsequence, not position). |
| R-01-11 | V-002 | preactjs/preact | `src/diff/children.js` | The same in 400 lines, with the "skew" search for moved unkeyed children: a cheap partial answer to insertions without keys. |
| R-01-12 | V-002 | vuejs/core | `packages/runtime-core/src/renderer.ts` | `patchKeyedChildren`: common prefix and suffix, then a longest increasing subsequence for minimal moves. Our move rule is the same idea. |
| R-01-13 | V-002 | sveltejs/svelte | `packages/svelte/src/internal/client/dom/blocks/each.js` | Keyed each-block reconciliation with item state carried by key. The model for keyed `For` instances (strategy V-080). |
| R-01-14 | V-002 | emilk/egui | `crates/egui/src/id.rs`, `crates/egui/src/memory/mod.rs` | The opposite choice: IDs hashed from position and label, with state lost when the layout shifts. The failure this engine's rule 2 exists to avoid. |
| R-01-15 | V-002 | iced-rs/iced | `widget/src/keyed/column.rs` | Keyed children in a native Rust UI: widget state follows the key across inserts and removes. |
| R-01-16 | V-003 | rust-lang/rust-analyzer | `crates/syntax/src/parsing/reparsing.rs` | Incremental re-parse: re-lex one token or re-parse one block, fall back to a full parse when the edit does not fit. Same shape as `Artifact::append` and its fallback. |
| R-01-17 | V-003 | facebook/react | `packages/react-client/src/ReactFlightClient.js`, `packages/react-server/src/ReactFizzServer.js` | Streaming a UI tree in chunks with placeholders that resolve later; how partial rows are buffered until whole. |
| R-01-18 | V-004 | TomFrost/Jexl | `lib/Lexer.js`, `lib/evaluator/Evaluator.js`, `lib/evaluator/handlers.js` | A small expression language with named functions ("transforms") and no statements. Closest in size and intent to views-expr. |
| R-01-19 | V-004 | google/cel-spec | `doc/langdef.md` | A written definition of a pure, total, non-Turing-complete expression language: null handling, overflow as errors, evaluation cost. The reference for stating our semantics. |
| R-01-20 | V-004 | cel-rust/cel-rust | `cel/src/functions.rs`, `cel/src/objects.rs`, `cel/src/context.rs` | The same language in Rust: value enum, function table, variable context. |
| R-01-21 | V-004 | handsontable/hyperformula | `hyperformula/src/parser/FormulaParser.ts`, `hyperformula/src/interpreter/Interpreter.ts` | A formula engine with error values that flow through operators instead of throwing; a large, tested standard library to compare names and edge cases against. |
| R-01-22 | V-005 | rhaiscript/rhai | `src/api/limits.rs`, `src/eval/data_check.rs` | Operation, depth, string and array size limits in an embedded Rust interpreter, checked before allocation. Same rule as "checked before the text is built". |
| R-01-23 | V-006 | vuejs/core | `packages/reactivity/src/effect.ts`, `packages/reactivity/src/dep.ts`, `packages/reactivity/src/computed.ts` | Dependency tracking by property path with version counters; computed values that are dirty-checked, not recomputed eagerly. |
| R-01-24 | V-006 | solidjs/solid | `packages/signals/src/core/core.ts`, `packages/signals/src/core/scheduler.ts` | Fine-grained signals: a write marks only its readers; batching and glitch-free ordering. The benchmark for "exactly one binding re-evaluates". |
| R-01-25 | V-006 | sveltejs/svelte | `packages/svelte/src/internal/client/reactivity/sources.js`, `packages/svelte/src/internal/client/reactivity/deriveds.js` | Sources and deriveds with lazy re-evaluation and equality cut-off (a derived that computes the same value does not wake its readers). |
| R-01-26 | V-006 | leptos-rs/leptos | `reactive_graph/src/computed/memo.rs`, `reactive_stores/src/lib.rs`, `reactive_stores/src/keyed.rs` | Rust signals and stores: field-level subscriptions on nested records and keyed list fields. The closest Rust match for path-overlap invalidation. |
| R-01-27 | V-006 | slint-ui/slint | `internal/core/properties.rs`, `internal/compiler/passes/binding_analysis.rs` | Property bindings in a declarative UI language: dependency lists, dirty flags, and a compile-time pass that finds binding loops. |
| R-01-28 | V-006 | handsontable/hyperformula | `hyperformula/src/DependencyGraph/DependencyGraph.ts` | A dependency graph over cells and ranges with precise invalidation, the spreadsheet form of our cache. |
| R-01-29 | V-007 | Starcounter-Jack/JSON-Patch | `src/core.ts`, `src/duplex.ts` | The standard patch vocabulary (add, remove, replace, move) with apply, validate and compare. A serialization target if patches leave the process. |
| R-01-30 | V-007 | immerjs/immer | `src/plugins/patches.ts` | Patches and inverse patches generated from a change: the basis for undo (V-016). |
| R-01-31 | V-007 | DioxusLabs/dioxus | `packages/vdom/src/mutations.rs`, `packages/vdom/src/diff/mod.rs` | A Rust virtual tree whose diff is a list of mutations that any renderer replays, the same split as views-ir and views-gpui. |
| R-01-32 | V-008 | colinhacks/zod | `packages/zod/src/v4/core/errors.ts`, `packages/zod/src/v4/core/checks.ts` | Machine-readable issues: a code, a path, expected and received. The shape of a diagnostic a model can act on. |
| R-01-33 | V-008 | eclipsesource/jsonforms | `packages/core/src/reducers/core.ts`, `packages/core/src/testers/testers.ts` | Validating a UI description against a schema and attaching errors to the control they belong to. |
| R-01-34 | V-009 | google/A2UI | `catalogs/basic/v1/basic_catalog_implementation_guide.md`, `specification/proposals/express/a2ui_express.md` | A catalog of components for model-written UI, with a per-catalog guide, and a proposal for a compact text syntax to cut tokens. The nearest public project to this engine's contract. |
| R-01-35 | V-009 | microsoft/AdaptiveCards | `schemas/src/AdaptiveCard.json`, `schemas/src/actions/Action.Execute.json` | A versioned JSON Schema per element and action, with host-defined capabilities and fallback. How versions and unknown elements are handled. |
| R-01-36 | V-010 | microsoft/AdaptiveCards | `schemas/src/actions/Action.OpenUrl.json`, `schemas/src/actions/Action.Submit.json` | Declarative actions that the host carries out or refuses; the card itself has no authority. |
| R-01-37 | V-010 | vercel/ai | `packages/rsc/src/stream-ui/stream-ui.tsx` | Model-driven UI where tools are the only way out to the world; compare who may start a tool call (the model) with our standing rule (the reader). |
| R-01-38 | V-011 | vercel/ai | `packages/ai/src/generate-object/stream-object.ts` | Pending, partial and error states of a streamed result as first-class values a UI reads. |
| R-01-39 | V-013 | yjs/yjs | `src/utils/Doc.js`, `src/utils/UndoManager.js` | Shared maps and lists that converge, with an update protocol and per-origin undo. A candidate behind `SharedStore`. |
| R-01-40 | V-013 | automerge/automerge | `rust/automerge/src/automerge.rs`, `rust/automerge/src/sync.rs`, `rust/automerge/src/transaction.rs` | The same in Rust: a JSON-like document with history, transactions and a sync protocol; lists that merge concurrent appends. |
| R-01-41 | V-014 | pmndrs/zustand | `src/middleware/persist.ts` | Saving part of a state tree with a version and a migrate step: the rules a saved per-viewer scope needs. |
| R-01-42 | V-016 | immerjs/immer | `src/core/immerClass.ts` | `produceWithPatches`: one change yields forward and inverse patches, grouped per call. |
| R-01-43 | V-016 | isonomic-ui | `crates/base/src/undo_history.rs`, `crates/component/src/history.rs` | The library's own undo stack with grouping; use its grouping rules so undo in a view feels like undo in a field. |
| R-01-44 | V-006 | emilk/egui | `crates/egui/src/context.rs` | Immediate-mode contrast: no dependency graph, everything recomputed each frame. The baseline our cache must beat on a 2,000-node view (V-097). |
| R-01-45 | V-012 | tokio-rs/tokio | `tokio/src/time/clock.rs` | Time read through one handle that a test can pause and advance by hand: the shape of `Host::time` with the fixture's `advance`. |
| R-01-46 | V-012 | sinonjs/fake-timers | `src/fake-timers-src.js` | A fake clock that also owns the timers: advancing fires due timers in order, and a jump of the clock is a defined case (QA case Q-012-05). |
| R-01-47 | V-012 | zed-industries/zed | `crates/gpui/src/executor.rs` | The framework's test executor moves time forward explicitly, so renderer tests need no real timer (rule 8). |
| R-01-48 | V-012 | google/cel-spec | `doc/langdef.md` | A total expression language with no ambient clock: the current time is a value the embedder passes in, as `$clock` is here. |
| R-01-49 | V-015 | rust-random/rand | `src/rngs/small.rs`, `src/seq/slice.rs` | A small generator built from a seed, and shuffle and choose over a slice written against any generator. |
| R-01-50 | V-015 | davidbau/seedrandom | `seedrandom.js` | A text seed gives a repeatable stream; the generator is a value, not global state. |
| R-01-51 | V-015 | vega/vega | `packages/vega-statistics/src/lcg.js`, `packages/vega-statistics/src/random.js` | A declarative language whose random source can be replaced by a seeded one so a specification renders the same twice. |
| R-01-52 | V-015 | d3/d3-random | `src/lcg.js` | A linear congruential source of a few lines: enough for dice and shuffles, cheap to port and to test. |
| R-01-53 | V-101 | Aider-AI/aider | `aider/coders/editblock_coder.py` | Search and replace blocks written by a model: what goes wrong (no match, several matches, whitespace drift) and the error text sent back so the model can retry. |
| R-01-54 | V-101 | google/diff-match-patch | `javascript/diff_match_patch_uncompressed.js` | The contrast: patches applied by approximate match. It lands edits when the text has drifted, and sometimes in the wrong place, which is why matching here stays exact. |
| R-01-55 | V-101 | rust-lang/rust-analyzer | `crates/ide-db/src/text_edit.rs` | A list of edits as one value: ordered, checked not to overlap, applied together or not at all. |
| R-01-56 | V-102 | rust-lang/rust-analyzer | `lib/line-index/src/lib.rs`, `crates/ide-diagnostics/src/lib.rs` | Byte offset to line and column with the column counted in more than one unit; diagnostics that carry a code, a severity, a range and fixes a tool can apply. |
| R-01-57 | V-102 | brendanzab/codespan | `codespan-reporting/src/diagnostic.rs` | The data model: severity, code, message, labelled spans, notes. |
| R-01-58 | V-102 | zesterer/ariadne | `src/lib.rs` | Reports with several labelled spans and a choice between byte and character indexing. |
| R-01-59 | V-103 | vuejs/repl | `src/Repl.vue`, `src/output/Preview.vue` | Source beside a live preview that survives errors and shows them over the last good render. |
| R-01-60 | V-103 | rust-lang/rust-playground | `ui/frontend/Playground.tsx` | A playground that takes its code and settings from the address, so a case can be shared and reopened as it was. |

## Reading notes

- **Append-only scanners** (R-01-01, R-01-05, R-01-06) agree on one rule: a construct cut by
  the end of the input is either shown as far as it is unambiguous or held back whole, and
  that choice is made per state, not per input. Our table in `docs/spec/markup.md` is that
  rule; it should stay a table with one row per scanner state so a new state cannot be
  forgotten.
- **Keys versus alignment** (R-01-10 to R-01-13): every web library keys by position unless
  the author gives a key. A model rarely writes keys, so alignment by content is the right
  default here; the web libraries' prefix, suffix and longest-increasing-subsequence steps
  are still the cheapest way to compute moves.
- **Error values** (R-01-19, R-01-21): both define which errors are values that flow and
  which stop evaluation. Ours all flow as null or as an error value; the spec should list
  each operator's result for null and for an error the way R-01-19 does.
- **Catalog contracts** (R-01-34, R-01-35): both carry JSON, not markup. Markup costs fewer
  tokens and streams more naturally, which R-01-34's own compact-syntax proposal concedes.
- **Time and chance come from the host** (R-01-45 to R-01-52): every reference that tests
  time or randomness reads it through a handle the test controls. `$clock` does this for
  time; a `$seed` beside it does the same for `random()`.
- **Exact edits with good errors** (R-01-53 to R-01-55): tools that let a model write
  search and replace text report most failures as "no match" from whitespace drift. Staying
  exact is right for state safety; the missing half is an error that shows the nearest
  lines so the retry succeeds.
- **Diagnostics are data** (R-01-56 to R-01-58): spans, codes and fixes are structured;
  line and column are derived by one index, not by each consumer.
