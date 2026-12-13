# Status: 13 December 2026, seeded rules, fields, dialogs, text, timers and charts

Entries of 13 December 2026 after 1.0.0: seeded random-sequence rules, `Field` and the two-thumb
slider, diagnostics and content rules, dialog footers and collapsed notifications, empty text,
streamed Markdown and `Kbd`, timer phase and open targets, and charts at their edges, newest
first, moved out of [status.md](status.md) to keep both under 20 KB.

## 2026-12-13 · Charts at their edges, legend toggles and values under the pointer; checked tone words (#208)

- Chart records: a record no series has a number for is left out (for a scatter chart, also one
  whose `x` is not a number). A pie keeps its first series, draws a slice below zero as nothing,
  and past twelve slices folds the rest into one "Other". What was left out, and a series field
  no record has, is one `bad-value` warning per chart (`Runtime::checked_found`, kept like the
  other run-time checks). A chart with no records left, or a pie that adds up to nothing, draws
  its box with "No data". The runtime does the work (`tidy`, `chart_is_empty`, `sizes_of`,
  `nearest`).
- Past twelve records, a single-series chart labels six of them along x, so long runs on a
  narrow pane do not overlap.
- Scatter: the new `size` prop names a field that scales each dot's area between a small and a
  large dot. Dots are slightly see-through so overlaps show.
- On canvas charts (several series, stacked, scatter), the pointer draws a crosshair, a dot on
  each series and a box with the label and each series' value. On a scatter chart it shows the
  `x`, `y` and `size` of the dot within reach.
- Legend entries are toggle buttons named "<series>, shown/hidden". A press hides the series (or
  a pie's slice), dims the entry and turns its swatch into an outline, and the axis fits what is
  left. The state is the renderer's, per chart instance. With every series hidden, the chart
  says how to show them again.
- A tone or palette word from an expression that is outside its list draws its fallback
  (neutral, or `chart-1`) with a `bad-value` warning naming the word. This covers Badge,
  Callout, Stat, Progress, ProgressRing, Icon and the chart `color`.
- `Progress`: NaN (`0 / 0`) and text that is not a number are unknown, so the bar moves and no
  number shows. Infinities clamp like other values. The value of a `Stat`, and the percent
  beside a `Progress` label, use tabular figures.
- Spec: new `docs/spec/renderer-charts.md`; `renderer.md`, `ir.md` and the `bad-value`
  description are updated. Catalog digest updated. New corpus view `chart-edges`.

- Charts: data at its edges, scatter with an optional size, a legend that hides and shows
  series, and values under the pointer on canvas charts. Single-series charts keep the library's
  own tooltip.
- Tone and palette words from expressions are checked at run time. A theme switch with a dialog
  or a notice open is tested.
- Not done here: hovering a library-drawn pie does not move the slice out. Neighbouring chart
  series in the light theme (`chart-3` and `chart-4`) are close in hue and lightness. That
  palette belongs to the component library's theme.

## 2026-12-13 · Timer phase, open target kinds, composing Enter, finished streams, layer and tidy checks (#207)

- **Timer phase.** A new `every` seen while a `Timer` runs starts a fresh period from that frame
  and keeps the run count; writing the same value keeps the phase; an `every` that is no longer
  a positive number stops the timer in that frame. A resume after `running={false}` starts a
  fresh period and counts from 1 (as before, now stated). `docs/spec/runtime-time.md` and the
  `Timer` guide entry say both rules.
- **Open targets.** `open(target)` still hands the host the text unchanged, and now with its
  kind: `doc:<id>` (document), `<source>:<id>` (record), an `http`, `https` or `mailto` address,
  or other. New `Host::open_target(&OpenTarget)` defaults to `Host::open`, so existing hosts are
  unchanged; a host may refuse by kind. `target_kind` is public. The validator warns
  (`bad-value`) on a literal target of kind other. Table in `docs/spec/runtime-requests.md`; the
  guide's action line names the three forms.
- **Enter while composing.** In text fields, text areas, number and tag fields, Enter while an
  input method has marked text only commits it and submits nothing. The pane no longer
  overwrites a field's text while it composes (marked text is not in the state yet, and a redraw
  used to wipe it).
- **Updates during a stream.** `docs/spec/ir.md` states the contract: an update applies to the
  text received so far (a `find` in text still to come is `not_found` and changes nothing),
  later chunks continue from the edited text. New `Artifact::finish()` says a stream has ended
  without re-sending it, so diagnostics stop waiting for nodes still arriving.
- **Layers.** `cargo xtask deps` now checks that each headless crate depends (normal, build or
  dev) only on those before it: `views-expr` < `views-markup` < `views-ir` < `views-runtime` <
  `views-catalog`. So `views-expr` depends on none (rule 4).
- **Tidy.** New `cargo xtask tidy`, also run by `deps` in CI: every text file, the branch name
  and the pull request's title and text are read for a private key, an access key or token, a
  twelve-digit account number, a storage address or a path into a home folder. Rules are data
  with a reason; a finding names the place and the rule, never the text.

## 2026-12-13 · Empty text takes no space, streamed Markdown never shows raw syntax, and Kbd reads keystrokes (#206)

- A `Text` or `Heading` with no text (no children, only spaces, only expressions that give
  nothing) draws nothing and takes no line and no gap. It keeps its node ID and shows when its
  text comes.
- New `views_runtime::markdown::settle(text, complete)`. While a `Markdown` node is not
  complete, the pane draws a settled copy of its body: an open fence, `**`, `*`, `__`, `_`, `~~`
  or code span is closed; an opener with nothing after it, an open image, a table row that is
  not whole yet and a table with no separator row yet are held back; an open link shows its
  words. Only the last block is touched, and only by closers or by holding back its end. A
  complete body is drawn as written. Settling is idempotent.
- `Kbd` reads keystrokes separated by spaces and keys separated by `-` or `+`, ignoring spaces
  around a separator. `ctrl--` is control and minus, `-` alone is minus, and `cmd-k cmd-s` is
  two keystrokes. Backspace, delete, tab and the arrows get symbols, and other names get a
  capital first letter. The shortcut is one element with the label role, named in words
  ("Control Shift P").
- A `Badge` in a row narrower than its text shrinks, stays on one line and ends in an ellipsis.
- The rules are in the new `docs/spec/renderer-text.md`, linked from `renderer.md` and
  `spec.md`. The `Kbd` catalog entry says how keys are written. The guide digest is updated. The
  `keyboard-shortcuts` corpus view adds a sequence and the minus key; both themes were checked
  by eye.

- Text and inline content: empty text takes no space; words around an empty expression or tag
  keep one space; long words, emoji, combining marks and mixed scripts are tested. Streamed
  `Markdown` never shows raw syntax (`settle`). `Kbd` parses keystrokes (minus key, spaces,
  sequences), shows symbols and is named in words; a long `Badge` is cut with an ellipsis.

## 2026-12-13 · Dialog footers, repeated notifications collapse, danger questions start on Cancel (#199)

- `DialogFooter` (child of `Dialog`) holds the dialog's buttons. The window dialog passes it to
  the library footer; the contained dialog draws it below the scrolling body, so it stays in
  sight however long the content is. `corpus/task-dialog.view` uses it.
- `notify` with the same text and tone while that notification is still showing collapses into
  one notification with a count ("Saved (3)") and restarts its time, in both popup modes.
- A contained danger `ask` puts focus on Cancel, so Enter does not confirm a destructive action
  by accident.
- Screenshots and headless runs always use reduced motion, so frames do not depend on timing.
- Spec: runtime question limits (240 characters for the text, 40 for labels) are written down
  and tested; renderer-overlays and renderer-tools describe the above.

- DialogFooter added; repeated notifications collapse; contained danger questions focus Cancel
  (window dialogs keep the library's focus); headless output uses reduced motion.

## 2026-12-13 · Fixes on diagnostics, content rules, a short guide, and the guide as a required check (#198)

- `Diagnostic::fixes`: a list of `views_ir::Fix { span, replace }`, written as `"fixes"` in JSON
  and left out when empty. Offered only where the repair is certain: a misspelt tag (renamed at
  both ends), prop, option, tone, palette color, icon, function or action with one near name,
  and bare text wrapped in `<Text>`. `check` and `validate_artifact` attach them; `with_fixes`
  adds them to the output of `validate`. `apply_fixes` applies a set from the end backwards;
  `Fix::as_edit` gives a find-and-replace `Edit` that matches once.
- Content rules, all warnings: `icon-button-without-label`, `heading-skip`, `secret-in-shared`
  in every check, and `field-without-label` from `content_rules(&Doc)`, which a host adds when
  it wants every field labelled (the catalog's own examples, the corpus and many views name a
  search field by its placeholder alone, so the default check leaves it out). New codes in
  `CODES`, the guide and `docs/spec/ir.md`.
- `authoring_guide_short()`: every rule, component with its props as `name:type`, function and
  action signature, class pattern, token, limit and code of the long guide, without
  descriptions, the icon list or examples (16.8 KB). `SHORT_GUIDE_BUDGET` is 24 KB and
  `GUIDE_BUDGET` (the long form with the corpus examples, 74 KB today) 96 KB; a test of the
  xtask crate holds both. `cargo xtask guide` writes `authoring-guide-short.txt` too.
- Under CI, `cargo xtask guide` writes the generated files and fails when
  `docs/generated.sha256` does not match; `guide` is added to the xtask steps of the required
  checks.
- The pane runs the validator once per version of its artifact and keeps the report until the
  source changes; the playground no longer validates the whole view on every frame.
- Specs: `catalog.md` (generated artifacts, validator), new `catalog-fixes.md`, `ir.md` (codes).

## 2026-12-13 · A Field wrapper, and a slider with two thumbs, marks and a hidden value (#202)

- New component `Field` (`label`, `description`, `required`, `error`, any children). It draws
  the label with the required mark, its children top to bottom across the width, and under them
  the help or, while it is not blank, the error, exactly as a control's are drawn. The label is
  the accessible name of a group around the children; each control inside keeps its own name.
- Inside a `Form` a `Field`'s own `error` stops a submit like a control's does. `required` on a
  `Field` only draws the mark; the controls inside are checked as anywhere in the form. A
  `Field` holds no value, so it adds nothing to the submit's `event` and a reset passes over it.
- `Slider range` draws two thumbs and stores `{start, end}` on the step grid (a missing end is
  the slider's own `min` or `max`; crossed ends are shown in order). `marks` draws points on the
  track, numbers or `{value, label}` records, at most 40, inside the range. `showValue={false}`
  leaves out the value beside the track. The slider code moved to `widgets/slide.rs`.
- Catalog, authoring guide, `docs/spec/catalog.md`, `docs/spec/runtime.md` and
  `docs/spec/renderer-fields.md` describe both; the catalog digest moved.
- Corpus: `paint-calculator` groups its three measures in a `Field`, and `meeting-cost` labels
  points on its minutes slider.

- Added: `Field`, a label, help and error around any content, whose error stops a `Form`'s
  submit.
- Added: `Slider range`, `marks` and `showValue`.

## 2026-12-13 · Seeded random-sequence rules, and a formula's error goes with the formula (#217)

- `crates/views-runtime/tests/seeded/mod.rs`: a small seeded generator (no new dependency) and a
  runner. A failure prints `rule <name> failed at seed 0x...` and the command that replays it.
  `VIEWS_SEED=<n>` runs only that seed, `VIEWS_ITERATIONS=<n>` sets the count (the defaults take
  about a second per file), `VIEWS_SEED_BASE=<n>` moves to fresh seeds. Seeds of past failures
  stay in each rule's regression list and run first.
- `seeded_markup.rs`:
  - **stream**: a corpus view, whole or broken by random cuts, inserts, copies and replacements,
    streamed in chunks of random sizes (mostly short, sometimes one byte, sometimes long) under
    default or tight limits, ends in the same map as parsing it whole, IDs included. The one
    exception is the documented one (`docs/spec/ir.md`): a second `key` in a tag rewrites the
    node's key while it streams, so only that case compares the map without IDs. Its seed is
    kept so the case stays covered.
  - **undo**: quiet edits (a new sibling line, a changed `label`, `title` or `placeholder`),
    taken by replace or by find-and-replace, keep every other node's ID, tag and parent; undoing
    them one by one gives back each step's map, IDs included.
- `seeded_runtime.rs`:
  - **patches**: the opening tag stays put while the body streams in random chunks and takes
    random cuts, inserts, copies, find-and-replace edits and cuts back to a prefix. A runtime
    that took every patch equals a fresh load of the final source: the map, `local`, `shared`,
    every bound value and the diagnostics. Three things are left out of the comparison by
    design, each with a comment: a denied `data` name stays after its last read, the whole
    `data` scope shows the names asked before, and `expr-eval` errors follow the last evaluation
    in any row.
  - **form**: random input on a form with a text field, an email field, a number, a select, a
    checkbox, tags, a date and a shared text area: any text, numbers, NaN, long text, lists,
    wrong kinds of value, clears, submits and resets. Nothing panics. A submit goes through
    exactly when no field stops it and hands over the fields' values. A reset puts back every
    starting value (shared too, with `resetShared`), forgets the stop and runs `onReset` once.
  - **synced**: two to four `SyncedStore` copies make writes while hearing random parts of the
    others' writes, then hear everything shuffled, repeated and in batches. Each holds the same
    value and the same writes as a copy that heard them all in stamp order.
- `.github/workflows/nightly-rules.yml`: runs both files at `VIEWS_ITERATIONS=10000` every night
  (and by hand, and on a pull request that changes it). The seed base is the run number, so each
  night tries new seeds. It uses no secret and builds no UI.

Bugs found and fixed:

The **patches** rule found that the error of a formula could outlive the formula, or the text it
was about, in four ways. Each was seen through `Runtime::apply` and through `set_doc`:

1. An edit removed a broken prop (`<Card x={.on} />` to `<Card />`), made it literal, or cut the
source back to before the prop ended. `expr-syntax` stayed on the view until the node itself
went (seed `0x0c4f33c9a4bf2a55`). Such an error also kept its node's old span while the node
grew or moved.
2. After that fix, the same text written back was not reported again: the value cache still held
it (seed `0xbfa72df71fcb216e`, found by the first nightly run on this pull request).
3. In an open node, a broken formula edited into one not yet finished kept the old text's error
(seed `0xb5dfb9d3d07fc0bd`).
4. A cut that opened a complete node again left the error its unfinished formula had while
complete. The text was the same, so the cache answered (seed `0x635130f12da0cc2f`).

Fixes, in `views-runtime`:

- An `expr-syntax` or `expr-eval` error of a prop the node no longer has as a formula is
  dropped, and the node's parsed formulas and cached values are forgotten.
- An error drawn over the node's whole span takes the node's new span.
- A formula that does not parse is never answered from the value cache. Whether it is reported
  depends on whether its node is complete.
- A held-back formula drops any error it had.

`apply` still looks only at the nodes the patches touch. `docs/spec/expressions.md` says all
this. Each seed is in the rule's regression list, and each case has a direct test in
`formula_gone.rs`.

- QA plan, step 2: five seeded random-sequence rules, replayable by seed, run nightly at 10,000
  seeds each. They found that a formula's error could outlive the formula: after an edit or a
  cut, when the formula was held back again, or with a stale span. When the same text came back,
  it was not reported again. All of this is fixed for patches and for whole maps.
