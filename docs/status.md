# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-07 · Time of day, a range of days and typed tags

Parity step 4, FEATURES.md items 49 (the tag input) and 50.

- `TimePicker`: a time of day, typed or chosen from a column of hours and one of minutes.
  It stores text on the 24-hour clock ("09:30"), so two times compare with `<` and `>`.
  `step` lists every so many minutes, `hours="12"` shows AM and PM (the stored text stays
  the same), and it takes the invalid ring while it has an error.
- `DatePicker` takes `range`: two presses in a calendar of two months pick a first and a
  last day, stored as the record `{start, end}` of two dates; the first press alone stores
  nothing yet, and clearing stores null. `min` and `max` grey out the days outside them, with
  or without `range`. A picker that is not `required` has a button that clears it, and
  `disabled` now reaches the picker.
- `TagInput`: Enter, a comma or leaving the field adds what is typed as a tag; each tag has
  a button that removes it. It stores the list of texts. A tag that is there already is
  not added twice, `max` is the most the list takes (at that number the box stops taking
  text), and Enter in an empty box submits the form around it.
- All three are fields of a `Form`. New rules: a `TimePicker` before `min` or after `max`
  says "Pick 09:00 or later." / "Pick 17:00 or earlier."; a `DatePicker` does the same with
  days, and a range must lie inside both. `required` holds for text that is no time, a
  value that is neither a day nor a first and a last day, and an empty list of tags.
- A `Select multiple` or a `Combobox` whose options change keeps its dropdown: a list that
  is open stays open and shows the new options. Before, it was built again and closed.
- The text a `Combobox` shows when no option matches is now a label assistive technology
  reads.
- A date far outside any calendar (billions of years out) no longer overflows when it is
  written as text; a picker treats it as no day.
- Corpus: new view `room-booking`.

Deviations:
- A `TimePicker` that holds no time shows 00:00 and stores nothing until the reader changes
  it; the library's picker has no empty state. A view declares the time to start from.
- `min` and `max` on a `TimePicker` are checked by the `Form` only; the columns still list
  every hour.
- No date with a time and no month picker (docs/parity.md).
- No invalid ring on the `DatePicker` (FEATURES.md 48 stands); the `TimePicker` and the
  `TagInput` have it.
- Tags sit in a row above the text box, not inside it.

## 2026-12-07 · Select several, and a combobox

Parity step 4, FEATURES.md item 49 (multi-select and combobox; the tag input is not in it).

- `Select` takes `multiple`: the dropdown stays open, each option is ticked or cleared, and
  the bound value is the list of chosen values in the order they were chosen. `onChange`
  gets that list as `event`.
- `Combobox`: a select for a long list. Its dropdown has a search box that narrows the
  options as the reader types, and `empty` is what it says when none matches. One value, or
  a list with `multiple`. It takes `label`, `description`, `required`, `error`,
  `placeholder`, `disabled` and `onChange` like a `Select`.
- Both are fields of a `Form`: a required one with an empty list (or no value) stops the
  submit and says "This field is required.", and a reset puts the declared list back.
- A held value that is not among the options is kept when the reader ticks another one.
- Enter in a `NumberInput` that is empty, or holds text that is not a number, now does what
  Enter in an empty text field does: inside a `Form`, and without an `onSubmit` of its own,
  it stores null and submits the form, so a required number field stops the submit and
  shows its line. Before, nothing happened.
- Corpus: new view `trip-request`, shot with its list of days open.
- Docs: deviations are listed against issue numbers throughout.

Deviations:
- No tag input: the component library exports none through the crate this repository uses.
- The trigger of a list that takes several shows the chosen labels in one line, cut to fit,
  not one chip per value.
- No invalid ring on either control (FEATURES.md 48 stands).
- A `Combobox` that stores one value has no button to clear it; `required` aside, a view
  can offer a "None" option.

## 2026-12-06 · Form with one submit, a reset and rules (#55)

Parity step 4b, FEATURES.md item 47.

- `Form` (`onSubmit`, `onReset`) lays fields out in a column. `Button` takes `type`: inside
  a form, submit and reset act on it after `onClick`. Enter in a field without its own
  `onSubmit` submits the form (Ctrl+Enter or Cmd+Enter in a `TextArea`).
- A submit first checks every field the form shows, through `If`, `Else` and `For`:
  `required` (on every control; a `Checkbox` or `Switch` must be on, a `Rating` above 0),
  `minLength` and `maxLength` on `TextField` and `TextArea` (new props, in characters),
  `min` and `max` on `NumberInput`, and the shape of an address in `TextField type="email"`.
  A field whose own `error` is not empty stops the submit too. Disabled fields are skipped.
- After a stopped submit each field that breaks a rule shows a standard line under it
  ("This field is required.", "Use at least 2 characters.", "Enter 1 or more.", "Enter an
  email address.") until it is put right, so a view needs no `tried` flag in state.
- A reset puts fields bound to `local` state back to the declared values and forgets the
  stop.
- What stands in a `Dialog`, `Popover` or `Menu` inside a form is not the form's: its fields
  are neither checked nor reset nor given a line, and a submit or reset button there gets
  the validator's warning. The runtime, the renderer and the validator agree on this.
- A form of more than 500 fields is not submitted; after the try it says so in a line under
  its fields (`Runtime::form_note`).
- The rules live in the runtime (`rules.rs`: `Runtime::field_problem`, `Problem`), the check
  and the reset in `form.rs`; both are tested without a window.
- `Checkbox` and `Switch` take `required`; the mark stands after their label.
- The validator reports a form inside a form, and a submit or reset button outside one.
- Corpus: new view `invite-teammate`, shot after a press on its submit button.

Deviations from #55:
- A field in a tab that is not selected, or in a closed accordion section, is checked and
  reset with its form, though its line is seen only once that tab or section is opened.
- #55 left rules beyond `required` and `error` out; FEATURES.md 47 asks for them, so
  lengths, ranges and the email shape are in.
- The screenshots show the form after a stopped submit only; before it a form looks like
  any column of fields.
- `onSubmit` gets no `event`: actions read the fields' state.
- A reset leaves fields bound to shared state alone, and also the fields of a list row
  added after the view loaded: the view declared no value for them, so they keep what they
  hold. A key that a declared row or the declared state lacks resets to null.
- The standard lines are English and cannot be changed; a view that wants its own words
  writes them in `error`, which is shown at once and not only after a try.
- A field with its own `onSubmit` does not submit the form on Enter.
- Outside a `Form` the rules check nothing.
- Fields in a tab or an accordion panel that is not open are checked too: the form follows
  `If`, `Else` and `For` only.
- A `SegmentedControl` bound to null draws its first option as chosen, yet a required one
  still counts as empty until the reader picks.
- `views-expr` now exports `is_email`, so the runtime's rule and `isEmail()` are one check.

## 2026-12-04 · Review fixes: masks, star counts, padding sizes, radio IDs

- A password field in a row that is hidden and shown again stays masked: the pane now forgets
  a field's mask when it drops the field's input, so the new input is masked afresh.
- `Rating` ignores a `max` or a value that is not a finite number (`max="NaN"` panicked in
  `clamp`); it falls back to five stars and zero.
- `padStart` and `padEnd` count the bytes of the pad they would build, from the characters
  taken from `fill`, with saturating arithmetic: `padStart("x", 10000000000000000000, "ab")`
  is a size error instead of an overflow, and a long fill no longer counts as `need` copies of
  itself, so `padStart("a", 40000, "xyz")` fits the text limit.
- Each radio's help line has the element ID `help` under its radio, which the group numbers
  by index, so every part of a radio group has its own ID.

## 2026-12-04 · Cursor audit, `Else` and four text functions

The second batch from `FEATURES.md`: items 93 (cursors, hover and pressed states), 81 (`else`)
and part of 88 (text functions). The checklist now reads 60 done, 11 partial, 29 missing.

- Cursors: the new headless test `tests/cursors.rs` reads each element's cursor from the
  library's snapshots. Every control a reader presses shows the pointing hand: button, link,
  checkbox, switch, each segment, radio and tab, the accordion header, the menu and popover
  buttons, and the link that opens clamped text. Disabled button, checkbox, switch and radios
  show the arrow.
- A link inside a sentence: the paragraph's element is now registered for lookup and asks for
  the hand while one of its links is under the pointer. `ViewPane::link_look(link)` gives
  `LinkLook::Rest`, `Hover` or `Pressed`, the same three steps the drawing uses. The test
  walks the pointer onto the link, presses, releases (the link runs), and drags off a pressed
  link (it goes back to rest and the release runs nothing).
- `Else`: shows its children when the `If` right before it is hidden; with `when` it is an
  else-if and a further `Else` may follow. Works in the page and among a menu's items. The
  validator reports an `Else` that follows nothing as `else-without-if`. The runtime gives the
  chain (`Runtime::branch`, `Chain`), so the renderer and the menu share it.
- Formulas: `indexOf(text_or_list, x)` (-1 when absent), `padStart` and `padEnd(text, length,
  fill?)`, `repeat(text, n)`. All count in characters, and a result longer than the text limit
  is a size error, raised before the text is built.
- Corpus: new view `invoice-status` (an `If`/`Else when`/`Else` chain, invoice numbers padded
  with `padStart`, leader dots with `padEnd`). No other screenshot changed.

Deviations:
- No `Switch`/`Case`: an `Else when` chain does the same job with one fewer tag.
- A rating's stars and a date picker's field are not registered for lookup by the library, so
  the cursor test cannot check them; the library's source makes both `pressable`.
- The I-beam over selectable text is set while the text paints and is not in any snapshot, so
  it is not checked.
- Local builds again used an export of the library at `UI_REF` inside `target/`, with a
  temporary path and a temporary workspace `exclude`; the committed manifests are unchanged.

## 2026-12-04 · Radio groups, ratings, field types and help on every control

Parity step 4, the next parts after 4a: `RadioGroup`, field types and rating. `Form` with
rules (4b) is not in this batch.

- `RadioGroup`: one value from `options` (texts, or records with `label`, `value` and
  `description`), `direction` vertical or horizontal, with `label`, `description`,
  `required`, `error`, `disabled` and `onChange`. Pressing a radio or the arrow keys choose.
- `Rating`: a row of `max` stars (1 to 10, default 5) storing a whole number; pressing the
  last lit star lowers it by one.
- `TextField type`: `password` (masked, with a show/hide button), `email` (an address for
  autofill and assistive technology), `search` (a search icon, Escape clears).
- `SegmentedControl` takes `label`, `description`, `required` and `error`; `Checkbox` and
  `Switch` take `description` and `error`, drawn under the box.
- Formulas: `isEmail(text)` (a shape check, no lookup) and `endsWith(text, suffix)`.
- Every new control is the library's own, with the pointing hand, a hover and a pressed look
  and the focus ring.
- Corpus: new view `account-signup`. No other screenshot changed: a field with no help or
  error is drawn as before.
- `FEATURES.md`: a checklist of 100 features, each marked done, partial or missing.

Deviations:
- No `Form` yet, so `required` still only draws the mark and `type="email"` checks nothing;
  a view writes `error={!isEmail(local.mail) ? "..." : null}`.
- `Checkbox` and `Switch` take no `required`: the mark would have to sit inside the library's
  label. Asked of nobody yet; noted here.
- `Rating` has no keyboard control: the library's stars take the pointer only. The rating
  color is the library's.
- The rating test presses the stars by position, because the library does not register them
  for lookup by ID. Radios are found by ID.
- A plain Tab press did not move the focus in the headless window; the test moves it with the
  window's focus-next instead.
- Local builds here used an export of the library at `UI_REF` inside `target/`, with a
  temporary path; the committed manifests are unchanged.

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

## Parity step 2 (29 November 2026)

Notify and confirm, `Dialog`, `Popover` and `Menu`, Markdown in the text selection and the
library pin of that day are in [status-parity-2.md](status-parity-2.md).

## Parity step 1 and the takeover (25 to 29 November 2026)

Line clamp, text selection, images, inline text, the gap list, the full icon set, `Slot` and
the takeover entries are in [status-parity-1.md](status-parity-1.md).

## Milestone 1 (14 and 15 November 2026)

The build log of those two days (the shared CI workflow, UI tests on the main thread,
incremental streaming, the move to Isonomic UI) is in
[status-milestone-1.md](status-milestone-1.md).

## Milestone 0 (14 November 2026)

The entries for Milestone 0, with their deviations, are in
[status-milestone-0.md](status-milestone-0.md).
