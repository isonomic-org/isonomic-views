# Status: form controls, second part

The entries of 6 and 7 December 2026 (`Form` with rules, select several and the combobox,
time of day, a range of days and typed tags), newest first, moved out of
[status.md](status.md) to keep both files under the size limit. Every deviation from the
issues is stated here.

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
