# Status

What is built, newest first. Every deviation from the kickoff brief is stated here.

## 2026-12-05 · `title`, `match`, `copy` and a menu test for `Else`

The third batch from `FEATURES.md`: items 88 (text functions, now done) and 86 (`copy`, now
partial), and two follow-ups from the last batch. The checklist now reads 61 done, 11
partial, 28 missing.

- `title(text)`: each word's first letter in upper case and the rest in lower case; a word is
  a run of letters, digits and apostrophes, so "o'neil-smith" is "O'neil-Smith".
- `match(text, pattern)`: the first part of the text a pattern matches, or null. The pattern
  language (`views-expr/src/pattern.rs`) has classes, `\d \w \s`, anchors, groups, `|` and
  greedy or lazy repeats with counts. It compiles to a list of steps and runs every position
  of the pattern at once, so `(a|aa)*(a|aa)*b` is linear; the work is charged to the step
  budget. A pattern over 256 characters, a count over 100 or a compiled pattern over 2,048
  steps is a function error, and so is any pattern that does not parse.
- `copy(text)`: a new action. It asks `Host::copy`, which denies by default, and gives
  `Effect::Copy`; the renderer writes the text to the clipboard. `FixtureHost` allows it and
  records the text in `copied`. A denial is a diagnostic and the rest of the list runs; empty
  text is an error. The validator knows the action's arity.
- Menu: `tests/menu.rs` opens a menu whose only item comes from an `If`/`Else when`/`Else`
  chain and checks, for each branch, that the first and last item are the branch's item.
- Docs: `MenuItem`'s catalog doc and a comment in the validator now name `Else` beside `If`
  and `For`.
- Corpus: new view `contact-cleanup` (names in title case, a phone number and a reference
  picked out of free text with `match`, a copy button per row). No other screenshot changed.

Deviations:
- `match` gives the matched text only: no captures, look-around or back-references, and no
  case-insensitive flag. `[A-Za-z]` covers what a flag would.
- `download` and print are not in this batch, so item 86 stays partial.
- Local builds again used an export of the library at `UI_REF` inside `target/`, with a
  temporary path and a temporary workspace `exclude`; the committed manifests are unchanged.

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

Deviations from the brief in #53:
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

Deviations from the brief in #51:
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

Deviations from the brief in #49:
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

Deviations from the brief in #47:
- **Behaviour change:** a failed `query` or `call` now runs none of the actions after it.
  Before, the rest of the list ran even when the host refused, so a view could say "sent"
  when nothing was sent.
- State is per request name, not per call site: two buttons that run the same query share
  one `pending` and one `error`.
- No timeout and no way for the view to cancel; the host decides when to give up.
- The playground's host answers at once, so pending is only seen in tests and screenshots.

## 2026-11-29 · Component library pin 5c64ff5 (#45)

`UI_REF` moves from `a209149` to `5c64ff5`. Two limits of text selection recorded below are
gone: a copy has one line break after a `Markdown` block, not an empty line, and a drag
straight down the blank edge beside the text selects the lines it passes. The selection test
covers both. No screenshot changed (all 120 compared byte for byte).
## 2026-11-29 · Popover and Menu (#43)

Parity step 2c.

- Catalog: `Menu` (a button that opens a menu) with `MenuItem` children (`label`, `icon`,
  `tone`, `checked`, `disabled`, `onClick`) and `Divider` between them; items may stand in
  `If` and `For`. `Popover` (a button that opens a panel of view content) with an optional
  `bind`. Both take `label`, `icon`, `variant`, `size`, `disabled` and `align`.
- Validator: a `MenuItem` outside a `Menu`, anything else inside one, a `Popover` inside a
  `Popover` and a `Dialog` inside a `Popover` are reported.
- Renderer (`menu.rs`): the library's dropdown menu and popover on the library's button, so
  cursors, hover, pressed state, arrow keys, Enter and Escape are the library's. Choosing an
  item runs its actions with the loop variables of its row. A popover's content is built by
  the pane while it is open and keeps its component state.
- New corpus views `file-actions` and `order-filters`, shot with the popup open.

Deviations from the brief in #43:
- Neither asks the host: like a `Select`'s list, the popup belongs to its button. `Dialog`,
  `notify` and `confirm`, which cover the window, still do.
- The button is described by props (`label`, `icon`, ...), not given as a child element.
- A menu's items are read when its button is drawn; a menu that is open does not change
  until it is opened again.
- No submenus, keyboard shortcut hints or context (right-press) menus yet.

## 2026-11-29 · Dialog bound to state (#41)

Parity step 2b.

- Catalog: `Dialog` with a required `bind`, `title`, `description`, `size`, `dismissible` and
  `onClose`. A `Dialog` inside a `Dialog` is `misplaced`.
- Runtime: `Host::dialog` denies by default; `Runtime::open_dialog` asks it, and a refusal
  writes `false` back and leaves a diagnostic.
- Renderer (`dialog.rs`): the library's dialog on the window, filled by the pane with the
  node's content. The reader closing it writes `false` and runs `onClose`. State of the
  content is kept while it is open, also in a loop. A node that is edited away or falls out
  of the tree closes its dialog.
- New corpus view `task-dialog`.

Deviations from the brief in #41:
- The window can only close its newest dialog. Closing a dialog closes the ones the pane
  opened above it, and if the host opened a dialog of its own above the view's, that one is
  closed instead. Closing one by identity needs a change in the library.
- A `Dialog` inside the content of another is not opened at all (the validator rejects it).
- The description is drawn as the first line of the content, not in the dialog's header.

## 2026-11-29 · Markdown joins the text selection

`UI_REF` moves from `881f9dc` to `a209149`. The library can now number text from outside by
where it paints, together with its own text views.

- Renderer (`select.rs`): `Selectable` registers from paint in paint order, and no longer
  carries the renderer's own count; `ViewPane` drops its reading counter.
- `Markdown` is selectable again and takes its place between the text around it: one drag
  runs through `Text`, `Markdown` and `Text`, and copy gives them in that order.
- No screenshot changed with the new library commit (all 114 compared byte for byte).

This removes the deviation recorded under "Selecting and copying text (#34)" below. What is
left: the library ends a Markdown block with its own line break, so a copy has an empty line
after it.

## 2026-11-29 · Notify and confirm actions (#38)

Parity step 2a, the first part of overlays and feedback.

- Runtime: `notify(text, tone?)` and `confirm(text | {title, text, ok, cancel, tone})`.
  `confirm` holds the rest of the action list until `Runtime::answer`; the list keeps its loop
  variables and `event`. `Host::notify` and `Host::confirm` deny by default; a refused
  `confirm` runs nothing after it. At most 3 notifications per list, 240 characters each, one
  open question per view.
- Validator (`validate/actions.rs`): both actions, a tone constant outside the list
  (`bad-value`), an unknown field of `confirm`, and a `confirm` that nothing follows
  (warning). Every action's argument count is now checked (`bad-action`).
- Renderer (`overlay.rs`): a notification in the window's list; the question as an alert
  dialog. Enter agrees; Cancel, Escape or any other close declines.
- Screenshots can be taken after a press with the window at a fixed height
  (`<name>.drag`). New corpus views `team-members` and `profile-saved`.

Deviations from the brief in #38:
- The caps are constants in `views-runtime` (`MAX_NOTICES`, `MAX_NOTICE_CHARS`,
  `MAX_LABEL_CHARS`), not fields of `Limits`, so the stored form of `Limits` is unchanged.
- The library's alert dialog does not close on a press outside it, so that way of declining
  does not exist.
- A notification past the cap is dropped without a diagnostic.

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
