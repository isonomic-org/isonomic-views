# Status: parity steps 2 to 4, first parts

The entries of 29 November 2026 for the pending and error state of requests (step 2), the
actions a view runs when it is first shown, Enter to submit, `today()`, `now()` and timers
(step 3) and help text, the required mark and error text on fields (step 4), newest first,
moved out of [status.md](status.md) to keep both files under the size limit. Every deviation
from the issues is stated here.

## 2026-11-29 · Help text, required mark and error text on fields (#53)

Parity step 4a.

- `TextField`, `TextArea`, `NumberInput`, `Select` and `DatePicker` take `description`,
  `required` and `error`. `Slider` takes `description`.
- A field draws its label with a danger mark when required, and under the control the
  error in the danger color, or else the description. Text fields show the invalid ring.
- `error` is a formula: the view decides when to show it, for example only after a first
  try (`local.tried && local.name == "" ? "Enter a name." : null`).
- `NumberInput` no longer wipes text that is not yet a number while it is being typed (a
  lone minus sign, a trailing point). The bound value stays the last number.
- Corpus: new view `workspace-form`. No other screenshot changed.

Deviations from #53:
- `required` only draws the mark. Nothing is checked for the author until `Form` (4b).
- `NumberInput`, `Select` and `DatePicker` show the error text but no ring: the library's
  controls have no invalid state yet. Asked of the library.
- `Checkbox`, `Switch` and `SegmentedControl` take none of the three props yet.
- An error is not announced to assistive technology; the renderer has no such channel yet.

## 2026-11-29 · today(), now() and timers (#51)

Parity step 3b.

- The host gives the time: `Host::time()` (seconds since 1970 in UTC and the reader's
  offset). The default host gives none. `FixtureHost` holds a time that tests move.
- Formulas: `today()`, `now()`, `formatTime(t, pattern?)`, `duration(seconds)`. The runtime
  reads the clock once per frame (`Runtime::tick`), so formulas stay pure and every binding
  of a frame sees one time.
- `Timer` (`every`, `running`, `repeat`, `onTick`): draws nothing, runs while it is shown,
  fires once when late. At least 0.1 seconds apart; at most 16 at once.
- The pane waits for the next timer and then asks for a frame. Tests use no real timer.
- Corpus: new view `focus-timer`; `countdown` counts from today. The sample host's time is
  fixed, so `countdown`'s screenshots are unchanged byte for byte.

Deviations from #51:
- No `after(ms, action)`: a `Timer` with `repeat` false inside an `If` does the same without an action that
  takes an action.
- Without a host clock a `Timer` never runs and `today()` is null. A host that wants
  timers must implement `Host::time`; the chat project has been told.
- `onTick` may not `call` or `open` without a `confirm`, as in `onLoad`.
- `now()` is a number of seconds, not a date-time value; there is no such type yet.
- The playground's clock is the system's in UTC: it does not know the local offset.
- A formula with `now()` is only as fresh as the last frame; a view that shows a running
  clock needs a `Timer` to make frames.
- A screenshot cannot show a timer running, because the sample time stands still.

## 2026-11-29 · Actions when a view is first shown, and Enter to submit (#49)

Parity step 3a.

- `View` takes `onLoad`. `Runtime::load()` runs it once, when the root's opening tag has
  fully arrived, and never again for streaming or edits. The pane calls it at the start of
  each frame.
- `TextField` and `NumberInput` take `onSubmit` (Enter); `TextArea` takes it on Ctrl+Enter
  or Cmd+Enter. The value is `event`. A disabled field submits nothing.
- A list the reader did not start may not `call` or `open`: the runtime refuses both
  without asking the host, and the validator reports them in `onLoad` (`bad-action`). A
  `confirm` the reader agrees to lifts this for what follows it. The rule holds across a
  request answered later.
- Corpus: new view `open-tickets`, which loads its table by itself.

Deviations from #49:
- The limit on `call` and `open` is the runtime's own and a host cannot lift it yet. It is
  the careful choice for views written by a model; a host switch can follow if the chat
  project needs one.
- `onLoad` waits for the root's first child (or its closing tag), not for the `>` of the
  opening tag: the tree does not record that moment.
- An edit that adds or changes `onLoad` after the view has loaded does not run it.
- Not checked: that a plain Enter adds a line in a `TextArea`. The headless test types by
  setting the text, and a plain Enter there neither submitted nor changed the stored text.
- Found, not fixed: a `NumberInput` puts back the stored number whenever its text is not a
  number, so a lone minus sign cannot be typed first. To be handled with the forms step.
- `onKey`, focus, blur and hover events are still missing.

## 2026-11-29 · Pending and error state of requests (#47)

Parity step 2d; step 2 is complete.

- Runtime (`request.rs`): a host may take a `query` or `call` for later
  (`Host::query_begin`, `Host::call_begin` returning `Reply::Later`) and answer through
  `Runtime::settle(ticket, answer)`. Hosts that only implement `query` and `call` are
  unchanged. The read-only `request` scope gives `request.NAME.pending` and
  `request.NAME.error` for the latest request of each name.
- The actions after a request wait for its answer. A newer request of the same name
  replaces one still waiting. At most 16 wait at once.
- Renderer: `ViewPane::settle` passes the answer on, shows what the waiting actions asked
  for and draws the view again.
- Validator and guide know the `request` scope; it cannot be bound or written.
- Corpus: new view `sales-report`, shot while its request waits; `order-search` uses the
  scope instead of a flag of its own.

Deviations from #47:
- **Behaviour change:** a failed `query` or `call` now runs none of the actions after it.
  Before, the rest of the list ran even when the host refused, so a view could say "sent"
  when nothing was sent.
- State is per request name, not per call site: two buttons that run the same query share
  one `pending` and one `error`.
- No timeout and no way for the view to cancel; the host decides when to give up.
- The playground's host answers at once, so pending is only seen in tests and screenshots.
