# Features: forms (V-034 to V-052)

Controls that write state through `bind`, the field furniture around them, and the form-level
pieces that do not exist yet. Renderer: `views-gpui/src/{field,widgets,dates}.rs`,
`widgets/{choice,pick}.rs`; catalog: `components/{input_display,choice}.rs`. Spec:
`docs/spec/renderer.md` ("The keyed reconciler"), `docs/spec/catalog.md`.

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-034 | Text field and text area with `bind` | done | P0 |
| V-035 | Number input | done | P0 |
| V-036 | Checkbox and switch | done | P0 |
| V-037 | Slider | done | P0 |
| V-038 | Select | done | P0 |
| V-039 | Segmented control | done | P0 |
| V-040 | Date picker | done | P0 |
| V-041 | Label, help text, required mark, error text | done | P0 |
| V-042 | `RadioGroup` | done | P0 |
| V-043 | `Rating` | done | P0 |
| V-044 | `TextField type` | done | P0 |
| V-045 | `isEmail()`, `endsWith()` | done | P0 |
| V-046 | Submit on Enter | done | P0 |
| V-047 | `Form` | missing | P1 |
| V-048 | Invalid ring on number, select, date | missing | P1 |
| V-049 | Multi-select, combobox, tag input | missing | P1 |
| V-050 | Time picker, date range | missing | P1 |
| V-051 | Color picker, one-time code | missing | P3 |
| V-052 | File through the host | missing | P3 |

## Common to every control

- **Two-way flow**: the bound value flows in every render (the widget is updated only when it
  differs); a reader's change flows out through `Runtime::write_bind`, then `onChange` with
  the new value as `event`, then the pane redraws. Dependent bindings update in the same
  frame.
- **Identity**: widget state (text, cursor, focus, open popup) is keyed by
  `(node ID, loop instance)` and survives streaming and unrelated edits.
- **Common edge cases**: no `bind` (the control keeps its own value for the frame only?);
  `bind` to a path that does not exist yet (created on first write); `bind` inside `For` over
  a stored list (writes to the item) and over a derived list (`bad-bind`); `disabled` by
  expression flipping while focused; two controls on one path; a value of the wrong type in
  state (text in a number field); the control leaving through `If` while focused; the bound
  value changed by a `Timer` while the reader types.
- **Keyboard (expected everywhere)**: Tab and Shift+Tab move focus in document order; Space
  or Enter activates; Escape closes a popup; the focus ring shows only for keyboard focus.

## V-034 Text field and text area

- **What**: `TextField` (one line; `placeholder`, `type`, `disabled`, `onChange`,
  `onSubmit`); `TextArea` (`rows`, default 3).
- **Interactions**: click to place the caret; type; select by drag, double click, shift plus
  arrows; cut, copy, paste; undo and redo inside the field; word and line movement keys; an
  input method (composition) for scripts that need one.
- **Edge cases**: pasting 1 MB (text limit 16 KB); pasting line breaks into one line; state
  set from an action while the caret is mid-text (caret position after); emoji and joined
  characters under backspace; right-to-left text; `onChange` that sets the same path
  (no loop); a field that streams in while the reader is typing in another.
- **Tests**: `views-gpui/tests/{forms,live,events}.rs`.

## V-035 Number input

- **What**: `min`, `max`, `step` (default 1), `prefix`, `suffix`, step buttons, `onSubmit`.
  While focused with text that is not a number, the text is left alone so a lone minus sign
  can be typed. Enter holds the number to `min` and `max` first.
- **Edge cases**: `1e3`, `1,000`, `١٢٣`, `.5`, `-0`, `1.`; `min > max`; `step` 0 or
  negative; 0.1 + 0.2 stepping drift; a value outside the range arriving from state; empty
  field (null or 0?); arrow keys step; holding a step button; very large numbers; blur with
  invalid text (reverts to the last number).

## V-036 Checkbox and switch

- **What**: a label beside the box, `description` and `error` under it. `Checkbox` in a
  `For` binds to `item.done`.
- **Edge cases**: bound value null (off) or a non-boolean; clicking the label toggles; a
  long label wraps and the box stays on the first line; no indeterminate state.

## V-037 Slider

- **What**: `min` (0), `max` (100), `step` (1), `label`, `description`. Moving it updates
  every dependent binding in the same frame; a test asserts exactly one binding re-evaluates.
- **Interactions**: drag the thumb; click the track; arrow keys by `step`, Page keys by a
  larger step, Home and End to the ends.
- **Edge cases**: `min == max`; `step` larger than the range; a value off the step grid;
  drag released outside the pane; `onChange` rate while dragging (every frame); no value
  label, ticks or range (two thumbs).

## V-038 Select

- **What**: `options` (texts or `{label, value}`), `placeholder`; the select entity is
  rebuilt only when the options change.
- **Interactions**: open by click, Space, Enter or arrow; arrows move; typing jumps to a
  match; Enter picks; Escape closes without change; a press outside closes.
- **Edge cases**: the bound value not among the options; options changing while open; 500
  options; duplicate values; an empty list; a popup near the pane's bottom edge (flips);
  inside a `Dialog` or `ScrollArea` (not clipped); no option groups, no disabled options.

## V-039 Segmented control

- **What**: `options`, one chosen; `label`, `description`, `required`, `error`.
- **Edge cases**: too many options for the width (overflow rule); arrow keys move the
  choice; a value not among the options (nothing chosen).

## V-040 Date picker

- **What**: stores a date value; a field that opens a calendar.
- **Interactions**: open; move by day, week, month; pick; type a date; clear.
- **Edge cases**: a bound value that is text, not a date; first day of the week (locale,
  V-090); `min` and `max` dates (not offered); 29 February; today's mark needs the host clock
  (V-012); the field is not observable for the cursor test (V-093).

## V-041 Label, help, required, error

- **What**: `field.rs` draws the label (with a danger mark when `required`), the control,
  then `error` in the danger colour or else `description` in the muted colour. Text fields
  take the invalid ring while there is an error. `required` checks nothing; a view writes its
  own rule as a formula in `error`. `ViewPane::field` exposes what was drawn.
- **Edge cases**: `error=""` and `error={null}` (nothing wrong); error text that wraps; the
  layout jumping when help swaps to error of a different height; a label with no control
  name for assistive technology (V-094); `required` on `Checkbox` and `Switch` (not taken).
- **Tests**: `views-catalog/tests/fields.rs`, `views-gpui/tests/forms.rs`.

## V-042 RadioGroup

- **What**: one value from `options` (texts or `{label, value, description}`), `direction`
  vertical (default) or horizontal. The library's control: hand, hover, pressed, focus ring;
  arrow keys move the choice. Each radio's element ID is its index.
- **Edge cases**: duplicate values; an option list that changes order (IDs are by index);
  horizontal overflow; one option; help lines of different heights.

## V-043 Rating

- **What**: a whole number 0 to `max` (1 to 10, default 5); a `max` that is not finite draws
  five stars.
- **Interactions**: hover previews; click sets; clicking the current value clears it?
  (to decide); **no keyboard yet** (arrows, Home, End, digits are wanted).
- **Edge cases**: a bound value of 3.5, -1, 99; `max` changing below the value; read-only
  display use.

## V-044 TextField type

- **What**: `password` (masked, with a show/hide button whose state holds between frames and
  is masked afresh when the row returns), `email` (a hint for autofill and assistive
  technology; checks nothing), `search` (leading icon, Escape clears).
- **Edge cases**: `type` switching by expression while text is typed; copying from a masked
  field (must give nothing); selection (V-025) never includes field text; a password in
  `shared` state (a validator warning is wanted).

## V-045 `isEmail()`, `endsWith()`

- **What**: `isEmail(text)`: `name@domain.tld`, no spaces. Used in `error` rules.
- **The rule today** (`views-expr/src/stdlib.rs`): the text is trimmed; it must have no
  whitespace, exactly one `@`, a non-empty part before it, and after it at least two
  dot-separated labels, none empty, the last at least two characters. So `a@b.co` passes,
  `a@b.c` and `a@b` fail, and `" a@b.co "` passes because of the trim.
- **`endsWith(text, suffix)`**: plain suffix test on the text form of both values; listed
  with `startsWith` and `contains` in the functions table.
- **Edge cases**: `a@b`, `a@b.c`, `a b@c.de`, `a@b..c`, trailing dot, international
  domains, a plus tag, null (null or false?); a name longer than 64 characters; quotes and
  brackets in the name; a domain label that starts with a hyphen; a number or a list passed
  in (its text form is tested); an empty suffix.
- **Source and tests**: `stdlib.rs`, `functions.rs`; `views-expr/tests/expr.rs`.
- **Gaps**: no length limits; null is tested as empty text rather than passed through; the
  rule is not written in `docs/spec/expressions.md`.

## V-046 Submit on Enter

- **What**: Enter in `TextField` and `NumberInput`, Ctrl+Enter or Cmd+Enter in `TextArea`,
  stores the value and runs `onSubmit` with it as `event`. A disabled field submits nothing.
- **Edge cases**: Enter while an input method is composing (must not submit); Enter held
  down (repeat); `onSubmit` that clears the field (the caret stays, focus stays); a `call` in
  `onSubmit` (reader-started, allowed).

## V-047 Form (missing)

- **Wanted**: `Form` wraps fields; one `onSubmit`; Enter in any field submits; rules run for
  the author (`required`, `min`, `max`, `minLength`, `maxLength`, `pattern` from a fixed
  list, `email`); errors show after the first submit attempt or after a field is left;
  `reset`; a submit button that reflects pending (V-011); focus moves to the first invalid
  field; `form.valid`, `form.dirty`, `form.errors` readable in formulas.

## V-048 Invalid ring on number, select, date (missing)

- **Wanted**: the same danger ring text fields show. The library has no invalid state on
  those three controls; this is a library change first.
- **Today**: `TextField` and `TextArea` pass `invalid` to the library's input when the
  field's `error` formula gives text; `NumberInput`, `Select` and `DatePicker` show the
  error text under the control (V-041) and no ring, so the control itself looks valid.
- **In the library at `UI_REF`**: the text input, the text area and the date field have an
  invalid state; the number input is built on the text input but does not expose it; the
  select, the combobox and the date picker have none (R-04-52).
- **Edge cases**: the ring and the focus ring at once (which wins); the ring on a disabled
  control; an error that appears while the popup of a `Select` or `DatePicker` is open; the
  ring on the stepper buttons of a number input; `Checkbox`, `Switch`, `Slider`,
  `RadioGroup` and `Rating` with an error (text only today: is a ring wanted there?).

## V-049 Multi-select, combobox, tag input (missing)

- **Wanted**: `Select multiple` (a list value, chips, a count when many), `Combobox` (type to
  filter, optional free text, async options through `query` with pending state), `TagInput`
  (free tokens; Enter and comma add, Backspace removes the last, paste splits).

## V-050 Time picker, date range (missing)

- **Wanted**: `TimePicker` (hours and minutes, 12 or 24 hour by locale, step), a `range` mode
  on `DatePicker` (two dates, hover preview, presets), date and time together, month picker.

## V-051 Color picker, one-time code (missing)

- **Wanted**: `ColorPicker` choosing from the token palette only (never a raw colour);
  `CodeInput` of N boxes with paste spreading across them and auto-advance.

## V-052 File through the host (missing)

- **Wanted**: `FilePicker` that asks the host to choose a file and stores a host handle
  (name, size, kind), never a path or bytes; drop onto it; the host denies by default.

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Type | keys in a field | state updates each change; `onChange` runs; dependents redraw | V-034, V-035 |
| Submit | Enter (or Ctrl/Cmd+Enter) | value stored, `onSubmit` runs | V-046 |
| Step | step buttons, arrow keys | number moves by `step`, held to the range | V-035 |
| Toggle | click or Space | boolean flips | V-036 |
| Drag | slider thumb | number follows, same-frame updates | V-037 |
| Pick | select, segmented, radio, rating, date | value stored, popup closes | V-038 to V-043 |
| Reveal | press the eye on a password | text shows until pressed again | V-044 |
| Clear | Escape in a search field | text emptied | V-044 |
| See an error | `error` formula yields text | danger text replaces help; ring on text fields | V-041 |
