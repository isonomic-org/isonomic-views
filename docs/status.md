# Status

What is built, newest first. Every deviation from the issues is stated here.

## 2026-12-08 · Key presses, hover and focus

Parity step 3, last part; FEATURES.md item 82.

- `onKey` and `keys` on the `View`: `onKey` runs when the reader presses a key while the view
  or a control in it has the focus, with the key's name as `event`. A name lists the held
  modifiers in the order `ctrl`, `alt`, `shift`, `meta`, then the key, joined by `+`:
  "ctrl+k", "shift+enter", "escape", "?". Letters are lower case, and a capital is `shift`
  with its letter ("A" is "shift+a"). Any other character is named by what Shift makes it
  type, without `shift`, whatever else is held: Shift and `/` is "?", Ctrl, Shift and `/` is "ctrl+?", and
  "shift+/" in `keys` names no key. Alt never changes the name: a press is named by its key
  and modifiers, not by what Option or AltGr makes it type, so Option and `/` is "alt+/"
  though it types `÷`, and Option, Shift and `/` is "alt+?". When the platform gives the key
  unshifted and the typed character says nothing (none, or Alt is held), the name uses the
  character Shift types on that key on the US layout. Common spellings are read too ("Esc",
  "cmd+Enter", "ArrowUp"). With `keys` only the keys it lists run `onKey`;
  without it every key does except one that types a character. A key that types never runs
  it while a control in the view has the focus, so typing in a field stays typing. The key
  still goes on to the control. A press on the view's background gives the view the focus.
- `onHover` on `Card`, `Row`, `Col` and `Button`: `event` is true when the pointer comes
  over it and false when it leaves. The pointer passing over is no press, so `onHover`
  follows the `onLoad` rule: `call` and `open` need a `confirm` before them (the validator
  says `bad-action`, the runtime refuses them).
- `onFocus` and `onBlur` on `TextField`, `TextArea` and `NumberInput`, with the field's value
  as `event`. A disabled field runs neither.
- Only text in `keys` names a key: `keys={[1]}` runs on no key, and the validator reports it.
  A list from a formula is not checked: its entries that name no key run on no key.
- A disabled `Button` runs no `onHover`, as a disabled field runs no `onFocus`.
- The validator reports a written key no press is named, such as "alt+÷" (with a hint to
  write the key, "alt+/") or "shift+/". A list from a formula is read up to its 32nd entry.
- The validator reports a written key that names no key, a list of more than 32 keys
  (`bad-value`) and `keys` with no `onKey` beside it (`missing-prop`, a warning).
- `ColorPicker`: an empty `colors` list, `colors={[]}`, is reported (`bad-value`): it offers
  nothing to pick. A name that is no palette color is reported once, as before.
- New tests pin a `CodeInput` bound to a number (it is read as its digits, so it has no
  leading zeros), a bound code with a letter in the UI, and day-and-time stamps written with
  a space.

Deviations:
- On Linux the platform reports AltGr with no Alt and gives the character AltGr types as the
  key, so AltGr and `8` on a German layout is "[" there and "ctrl+alt+8" elsewhere.
- `onKey` is on the root only, and it cannot stop a key from reaching the control. There are
  no key events on single controls, and no double click.
- `onHover` is on the four components above only.

## 2026-12-07 · A palette color and a one-time code

Parity step 4, FEATURES.md item 51.

- `ColorPicker`: a row of the library's color swatches. It stores the name of the color
  ("blue", "chart-2"), never a raw color, so the value can go straight to any prop that
  takes a palette color. `colors` picks which palette names it offers and in what order
  (default blue, green, red, yellow, magenta, cyan and gray); a name outside the palette
  is left out at run time, and the validator reports it when the list is written as
  constants (`bad-value`). A value that is not one of the offered names, such as a raw
  color, shows no swatch picked, and a `Form` treats it as empty.
- `CodeInput`: the library's one-time code boxes. It stores the digits typed as text, so
  leading zeros stay; `length` is 1 to 12 (default 6, a part is dropped, the validator
  reports a constant outside that range or one that is no number), `groups` splits the boxes and `masked` hides
  the digits. `onComplete` runs with the code when the last digit is typed. A bound value
  shows its leading digits.
- Both are fields of a `Form`: `required` on either. A code with fewer than `length`
  digits says "Enter all 6 digits.", one with more says "Enter only 6 digits.", and one
  with anything but digits says "Use digits only." A reset puts both back.
- A `DatePicker` value whose time is not a time of day, such as "2027-03-14T25:00", is no
  longer read as that whole day: a `Form` treats it as empty, and the picker shows none.
- The hint for a `TimePicker` limit that is no time names both clocks; a month grid whose
  host day is out of range opens on `min` or `max` instead of the first year.
- Corpus: new views `label-colors` and `sign-in-code`.

Deviations:
- The library's full color picker also takes any color by hex or sliders, so it is not
  used: a view stores palette names only. The swatches have no arrow keys; Tab moves
  between them.
- Neither field shows an invalid ring yet (FEATURES.md 48): the error text under the field
  is shown as on the other fields. The code boxes take no paste.

## 2026-12-07 · A month, and a day with a time of day

Parity step 4, FEATURES.md item 50: the two pickers that were still missing.

- `MonthPicker`: a button shows the month ("March 2027") and opens a grid of the twelve
  months with a button for the year before and one for the year after. It stores text like
  "2027-03", so two months compare with `<` and `>`. `min` and `max` (a month, or a date in
  one) switch off the months outside them and the years with no month left; a picker that
  is not `required` has a button that clears it. The grid opens on the year of the month
  it holds, or else on this year.
- `DatePicker` takes `time`: the calendar stays open after a day is pressed and has a field
  for the time of day. It stores text like "2027-03-14T09:30"; `hours="12"` shows AM and
  PM, and the stored text stays the same. A second press on the day that is picked closes
  the calendar.
- Both are fields of a `Form`. A month before `min` says "Pick March 2026 or later."; a
  day with a time is checked to the minute ("Pick 2027-03-14 09:00 or later."), where a
  limit without a time stands for its whole day.
- `formatTime` reads the text a picker stores, "09:30" or "2027-03-14T09:30", and shows it
  as written, in no time zone. `date("2027-03")` is the first day of that month, so
  `formatDate(local.month, "MMMM yyyy")` shows a month. Before, `date("2027-03")` was null.
- The limits of a `TimePicker` are read as an author writes them: "09:00", "9am",
  "5:30 PM". A `min` or `max` written as a constant that reads as no time is now an error
  of the validator (`bad-value`), as is one on a `MonthPicker` that is no month; before, a
  wrong limit was skipped without a word. A computed limit that reads as nothing is still
  no limit.
- `max` on a `TagInput` is a whole number: the validator reports a constant with a part
  (2.5) or below zero. At run time a part is dropped and a negative number is no limit.
- Corpus: new views `report-schedule` and `billing-month` (shot with the grid open).
- This file had grown to its size limit: the entries of 29 November are now in
  status-parity-3.md and those of 4 December in status-forms-1.md.

Deviations:
- The month picker is built from the library's popover and buttons; the library has no
  month picker of its own. It has no arrow keys for moving between months.
- `time` with `range` picks days only (the library's range edits no times); the validator
  warns when both are written.
- A day with a time is text, not a value of its own kind: `daysBetween` and `addDays` read
  its day and drop the time. There are no functions that add hours or minutes to it.
- `min` and `max` grey out days in the calendar, not times: a time outside them on the
  first or the last day is caught by the `Form`.
- No invalid ring on the `DatePicker` or the `MonthPicker` (FEATURES.md 48 stands).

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

## Form controls, first part (4 December 2026)

Radio groups, ratings, field types, help on every control, the cursor audit, `Else`, four
text functions and that day's review fixes are in [status-forms-1.md](status-forms-1.md).

## Parity steps 2 to 4, first parts (29 November 2026)

Pending and error state of requests, `onLoad` and Enter to submit, `today()`, `now()` and
timers, and help text, the required mark and error text on fields are in
[status-parity-3.md](status-parity-3.md).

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
