# Runtime: forms

Part of the runtime spec ([runtime.md](runtime.md)), kept on its own page for size.

`form.rs` and `rules.rs`. The fields of a `Form` are the `TextField`, `TextArea`,
`NumberInput`, `Select`, `Combobox`, `DatePicker`, `TimePicker`, `MonthPicker`, `TagInput`,
`RadioGroup`, `SegmentedControl`, `Rating`, `Slider`, `CodeInput`, `ColorPicker`,
`FileInput`, `Checkbox`, `Switch` and `CheckboxGroup` nodes (`is_form_field`), and each `Field` (only its `error` counts), it shows now: `If`, `Else` and `For` are followed, and a
`Form`, `Dialog`, `Popover` or `Menu` inside it is not entered: each of those is a surface
or a group of its own, and the renderer and the validator draw the same line.
A field in a `Tab` that is not selected or in a closed `Section` still belongs to its form: which
tab or section is open is the renderer's state, and a form checks all of its steps.

`Runtime::field_problem(field, frame)` gives the first rule a field breaks (`Problem`), and
`Problem::text()` the line shown for it:

| Rule | Broken when | Line |
| --- | --- | --- |
| `required` | the value is null, blank text or an empty list; a `Checkbox` or `Switch` that is off; a `Rating` of 0; a `CheckboxGroup` whose list holds no option's value | This field is required. |
| `minLength` on `TextField`, `TextArea` | fewer characters | Use at least N characters. |
| `maxLength` on `TextField`, `TextArea` | more characters | Use at most N characters. |
| `min` on `NumberInput` | a smaller number | Enter N or more. |
| `max` on `NumberInput` | a larger number | Enter N or less. |
| `type="email"` on `TextField` | not shaped like an address (as `isEmail`) | Enter an email address. |
| `min` on `TimePicker`, `DatePicker`, `MonthPicker` | an earlier time; a day, or the first day of a range, before it; an earlier month | Pick T or later. |
| `max` on `TimePicker`, `DatePicker`, `MonthPicker` | a later time; a day, or the last day of a range, after it; a later month | Pick T or earlier. |

For `required`, a `TimePicker` that holds text that is no time of day holds nothing, and so
does a `DatePicker` that holds neither a day nor a first and a last day. A time is
`"HH:MM"` on the 24-hour clock (`parse_time`; seconds after it are read and dropped), and
a day is a date in the years 1 to 9999 or text that reads as one (`day_of`, `span_of`).
The limits of a `TimePicker` are read on either clock (`views_expr::parse_clock`: `"09:00"`,
`"9am"`, `"5:30 PM"`); the line names them on the 24-hour clock.

A `DatePicker` with `time` holds text like `"2027-03-14T09:30"` (`moment_of`: the day and,
where there is one, the minutes since midnight). Such a value is checked to the minute: a
`min` without a time stands for the start of its day and a `max` without one for its end,
and the line names a limit as it is written (`Pick 2027-03-14 09:00 or later.`). A value
without a time is checked by days. A `MonthPicker` holds text like `"2027-03"`
(`month_of`, which also takes the month a day lies in); the line names the month in words
(`Pick March 2026 or later.`), and for `required` text that is no month holds nothing.

`Runtime::today()` is the reader's day at the last frame, the day `today()` gives.

A field that holds nothing and is not required breaks no rule. Lengths count characters,
not bytes. A limit that is not a finite number (or a negative length) is no rule.

`pattern` on a `TextField` or a `TextArea` names a shape from a fixed list (`PATTERNS`):
`digits`, `letters` (any script), `alphanumeric`, `slug` (lowercase ASCII letters and digits
in runs joined by single dashes) or `phone` (7 to 15 digits, perhaps after `+`, with spaces,
dashes, dots or brackets between). Each is checked in one pass over the trimmed text, so no
text makes a check slow; there is no expression language to backtrack. A name not on the
list asks for nothing (the validator calls it a `bad-value`). It is checked after the
lengths and before the address of an `email` field; its line is `pattern_text` ("Use digits
only.").

`Runtime::field_line(id, frame)` is the line of the first broken rule: the field's own words
for that rule in its `messages` record, keyed by the prop that sets the rule (`required`,
`minLength`, `maxLength`, `min` and `max`, also for times and days, `type` for the address,
`length` for every rule of a `CodeInput`, `pattern`), or else the standard line. Words that
are null or blank give the standard line. Only the line changes: the rule is the same.

A field is disabled by its own `disabled` or by a `Field` or `Form` around it that is
disabled (`Runtime::disabled`), short of a `Dialog`, `Sheet` or `Popover` in between, whose
content stands on its own.

`Runtime::submit(form, frame)` runs `onSubmit` unless the form is disabled or a field that
is not disabled stops it: one that breaks a rule, or one whose `error` is not blank. `event` in it is
`Runtime::form_values`: a record of each field's value that is not disabled, under the last
part of the path it is bound to (`local.email` gives `email`, `row.qty` gives `qty`); when
two fields end in the same name the first in document order keeps it. A bind path that ends
in a list index (`local.tags.0`) gives that index as text (`"0"`) for its key. While a
request that the form's `onSubmit` started waits for its answer (`form_pending`), a submit
does nothing. A request that is never answered keeps the form pending until it stops
waiting another way: `cancel(name)`, the host timeout, a newer request of the same name, or
the form leaving the view. A disabled form neither submits nor resets.
`form_first_problem` names the first field in document order that stops a submit. A stopped form is remembered
(`form_stopped`) until a submit goes through or the form is reset; while it is, the
renderer shows each field's broken rule. `Runtime::reset` sets every field bound to `local`
state to the value the view declared at that path, forgets the stop and runs `onReset`;
with `resetShared` on the form it also sets every field bound to `shared` state to the
value the view declared, each a write the store may refuse. Without it shared state is
left alone. A read-only or disabled field is reset too: the reset is the one write that
reaches a read-only control. A
key the declared state or a declared list row lacks resets to null; a field of a list row
the view did not declare (one added later) is left as it is. A form of more than 500 fields
(`Limits::max_form_fields`) is never submitted: the try stops it like a field would, and
`Runtime::form_note` then gives the line that says why ("This form has too many fields, so
it cannot be submitted.") until a reset.

Inside a `Form` a formula reads `form` (see `form_scope.rs`): `valid` (no field would stop
a submit now), `dirty` (a bound field differs from what the view declared) and `errors` (the
line of each field that would stop a submit). It is never cached; a field's `error` that
reads it gets null. Outside a form `form` is an unknown name.
