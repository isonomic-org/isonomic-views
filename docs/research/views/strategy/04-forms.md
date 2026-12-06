# Strategy: forms (V-034 to V-052)

References: [../references/04-forms.md](../references/04-forms.md). Tests:
[../qa/04-forms.md](../qa/04-forms.md).

## What the references change

The component library at `UI_REF` already has a combobox, a time field and picker, a code
input, a colour picker and a file drop zone (R-04-41, R-04-43, R-04-47, R-04-49). The work
in this group is therefore mostly here: catalog entries, `bind` plumbing, validator rules,
corpus views and tests. Two items need the library first: the invalid ring on number, select
and date controls (V-048) and keys on `Rating` (V-043).

## Order

1. Harden the shipped controls (V-034 to V-046): commit semantics, composition, tests.
2. `Form` with rules (V-047), step 4b of `docs/parity.md`.
3. Invalid ring (V-048) once the library has the state.
4. Multi-select, combobox, tag input (V-049).
5. Time and range (V-050).
6. Code input, palette picker, file (V-051, V-052).

## One binding helper for every control

Every control repeats the same five steps: read the bound value, push it into the widget if
it differs, subscribe to the widget's change, write the bind, run `onChange`. Put that in one
place (`widgets.rs` has most of it) with a small trait per value type (text, number, boolean,
date, list). New controls then cost a catalog entry, a mapping and a test, and cannot get
the order of "write, then `onChange`, then redraw" wrong. Keep rule 5: the helper names
library types only through `ui`.

## V-034 Text field and text area

- **State the reconcile rule** (R-04-03): the widget's text is the truth while it has the
  focus and the bound value equals what the widget last wrote; an outside write (an action,
  another viewer, a `Timer`) replaces the text and puts the caret at the end, unless the new
  value equals the current text. Test it; it is the two-way problem every reference solves
  explicitly.
- **Composition**: while an input method is composing, write nothing to state and run no
  `onChange` or `onSubmit`; commit on composition end (R-04-32).
- **Paste over the limit**: cut at 16 KB on a character boundary, show the field's error
  slot with "Text was cut" for that frame's diagnostics; never drop silently.
- **Add**: `maxLength` (count in characters, shown as `12 / 80` when `counter` is set);
  `onBlur` and `onFocus` arrive with V-082.

## V-035 Number input

- **Adopt commit semantics** (R-04-05): while focused the text is free; on Enter, blur or a
  step, parse, clamp to `min` and `max`, snap to `step` relative to `min`, and write. Text
  that is not a number reverts to the last value on blur. An empty field writes null.
  `onChange` fires on each valid parse while typing; add `onCommit` for the committed value.
- **Step arithmetic** in decimal: derive the number of decimals from `step` and round after
  each step so 0.1 steps never show `0.30000000000000004` (R-04-08).
- **Guard props**: `min > max` is `bad-value`; `step <= 0` is `bad-value`; at run time fall
  back to no clamping and step 1.
- **Locale digits and separators** wait for V-090; until then accept `1,000` by stripping
  group separators and state it.

## V-036 to V-040 Checkbox, switch, slider, select, segmented, date

- **Checkbox**: add `indeterminate` (a formula) for "some rows selected" (needed by table
  selection, V-070). Add `required` to `Checkbox` and `Switch`.
- **Slider**: add `onCommit` on release (R-04-11) so a `query` runs once per drag; add
  `showValue` (a value label) and `marks`. A range slider (two thumbs, a list value) is a
  later prop, `range`.
- **Select**: options take `disabled` and `group`; a bound value not among the options shows
  the placeholder and leaves state alone. State that the entity is rebuilt only when the
  options' values change, not their order of evaluation.
- **Segmented control**: overflow rule: shrink labels with truncation, never wrap; over 6
  options is a validator hint to use `Select`.
- **Date picker**: add `min`, `max` (dates), `disabled` dates by formula later; accept text
  in ISO form as the bound value and write a date; week start from V-090.

## V-041 Field furniture

- **Reserve the line**: keep one line of space under a field that has `error` bound, so
  help swapping to an error does not move the page (state it in the catalog: the space is
  kept when `error` is an expression).
- **Converge** `field.rs` on the library's labelled field (R-04-24) when its API covers
  required marks and error text, so the renderer stops drawing its own.
- **Accessibility wiring** (V-094): label is the name, description and error are the
  description, `required` and invalid are states.

## V-042 to V-046

- **RadioGroup**: key radios by option value, not index, so reordered options keep focus.
- **Rating**: library change for arrow keys, Home, End and digits (R-04-28); `readOnly`;
  clicking the current value clears to 0 only when `clearable` is set.
- **TextField type**: add `url` and `tel` (hints only); validator warning
  `secret-in-shared` for a password field bound to `shared`.
- **isEmail**: document the exact rule and its limits in the function table; null input
  gives null.
- **Submit**: Enter during composition never submits; key repeat submits once per press.

## V-047 Form

- **Shape**:

  ```xml
  <Form bind={local.signup} onSubmit={call("signup", local.signup)}>
    <TextField name="email" label="Email" required email />
    <NumberInput name="seats" label="Seats" min={1} max={500} required />
    <Button submit>Sign up</Button>
    <Button reset variant="ghost">Clear</Button>
  </Form>
  ```

  A field with `name` inside a `Form` binds to `<form bind>.<name>`; an explicit `bind` still
  wins. Rules are props on the field: `required`, `min`, `max`, `minLength`, `maxLength`,
  `email`, `pattern` (a name from a fixed list: digits, letters, slug), and `rule` (a
  formula giving an error text or null, with `value` in scope).
- **Timing** (R-04-33): nothing is shown before the first submit attempt or before a field
  is left; after that a field re-validates on change. On a failed submit, focus moves to the
  first invalid field and `onSubmit` does not run.
- **Readable state**: `form.valid`, `form.dirty`, `form.submitted`, `form.errors.<name>`
  inside the form, through a scope name like `event`. The submit button is disabled while
  the form's request is pending (V-011).
- **Where**: rules are evaluated in views-runtime (pure, on state); the renderer only draws
  `error`. The validator checks rule props against the control's value type.
- **Messages**: default English texts per rule, overridable per field (`requiredMessage`) and
  later localised (V-090).
- **Keep**: `error` as a formula keeps working outside and inside a `Form`.

## V-045 `isEmail()`, `endsWith()`

- **Keep** rule 4: both stay in views-expr with no new dependency.
- Write the rule in `docs/spec/expressions.md` as a list a test mirrors row for row; add
  the two limits every reference has (R-04-50): 64 characters before the `@`, 254 in all.
- Null in gives null out for both functions, like the other text functions (strategy
  V-004 decides the table); a non-text value is tested by its text form, as today.
- Do not add options. A stricter check is the host's job after submit (`call`).

## V-048 Invalid ring

- Library change first: an invalid state on the number input, select and date picker, as
  text fields have. Then pass it from `field.rs`. Record it as a finding for the library.
- The change there is small (R-04-52): the number input forwards to the input it wraps;
  the date picker forwards to its date field; only the select needs a new look, which is
  the input's border and ring colours on its trigger.
- Here: one `invalid` flag computed once per field in `field.rs` (as `field_error` does
  now) and handed to whichever control the field wraps, so a new control cannot forget it
  (R-04-54). Order of rings: focus wins while focused, danger otherwise, none when disabled.
- Until the library changes, nothing in this repository should fake a ring with its own
  border (rule 6 and rule 5).

## V-049 Multi-select, combobox, tag input

- `Select multiple` stores a list; chips for up to three, then "N selected"; `max`.
- `Combobox`: `options` or `onSearch` (a `query` with the typed text as `event`, results
  into a path) with `request.NAME.pending` driving the list's spinner; `allowCustom`.
  Debounce by host time, not a real timer: the runtime starts the query when the text has
  been stable for `debounce` seconds at a tick.
- `TagInput`: a list of texts; Enter and comma add, Backspace on empty removes the last,
  paste splits on commas and line breaks, duplicates refused, `max`.
- All three map to library components (R-04-41) through the binding helper.

## V-050 Time and range

- `TimePicker` stores minutes since midnight (a number) so it needs no new value type;
  `step`; 12 or 24 hour display by locale. `DatePicker range` stores `{start, end}`; presets
  as a list prop. A `datetime` value type is deferred until zones by name exist (V-090).

## V-051, V-052

- `ColorPicker` offers the palette tokens only and stores the token name; never a hex value
  (rule 6).
- `CodeInput length={6}` stores text; digits by default; paste fills; `onComplete`.
- `FilePicker`: `Host::pick_file(request)` denies by default; state holds `{name, size,
  kind, handle}` where `handle` is opaque and only meaningful to `call`. A view never sees
  bytes or a path. Drop is the same request with the host's own drop handling.

## Risks

- A `Form` that owns timing can fight an author's own `error` formulas; the rule "explicit
  `error` wins over a rule's message" must be tested.
- Debounce and commit events tempt real timers. All waiting is by host time at a tick.
