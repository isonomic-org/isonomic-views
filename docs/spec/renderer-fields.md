# Renderer: what the form controls do

Part of the [renderer](renderer.md) spec.

## Changes

A control's `onChange` runs after the bound value was written, so its actions read the new
value in state, and `event` is that value: the text of a `TextField` or `TextArea`, the number
a `NumberInput` stores (after `min` and `max`), true or false for a `Switch`, the number of a
`Slider`, the option value of a `Select` or `SegmentedControl`, and the date of a
`DatePicker`. It runs once per changed value: typing that leaves the text as it was,
confirming the option already chosen in a `Select`, pressing the segment already chosen and
picking the day already shown run nothing. An option is the one chosen when it equals the
bound value or is written alike (the option 2 and the text "2"; null and "" count as the
same too), the same test that decides which option is shown as chosen. A write by an action,
or by another control bound to the same path, runs nothing.

## Steps and limits

A `NumberInput` steps by its `step` on a press of its up or down button and on the Up and
Down keys while it has the focus; a `step` that is not a positive finite number is 1, as on a
slider. The pane does the step, not the input, so the result is held to `min` and `max` and
goes through `onChange` like a typed number. A value that is no number steps from 0. When the
step is written exactly in ten decimals or fewer, the sum is rounded to the step's decimals,
or to the value's when it has more (ten at most): three steps of 0.1 from 0 store 0.3, 0.25
steps to 0.35, and a value with binary noise in it (0.1 + 0.2) steps to 0.4. A finer step
(`1e-11`) is added as it is, with no rounding. The field shows at most ten decimals, so such
a value is stored as it is but shown rounded ("0"), and Enter stores what is shown.

A `Slider`'s `step` that is not a positive finite number is 1. Its values are `min` plus
whole steps, or `max`: the component library's slider holds 32-bit numbers, and the pane puts
each value it sends back on that grid in 64 bits, rounded to the decimals of the step and
`min` when both are written exactly in ten decimals or fewer (0.3, not 0.30000001192092896;
`min={1 / 3}` with a step of 1 gives 1/3 + 1). A bound value off the grid moves by a step and
then onto the nearest grid value (0.23 and Right, with a step of 0.1 from 0, is 0.3); a bound
value outside the range is shown at the nearer end without being written. A 32-bit number
keeps about seven significant digits, so when a bound is more than about ten million times
the step (`max={100000000}` with a step of 1) the thumb cannot land on every step; such a
value is set by a `NumberInput` instead.

## Disabled, help and error

A disabled `NumberInput`, `Slider`, `Select`, `DatePicker` or `Rating` takes no press and no
key: a step button, an arrow key or a typed digit changes nothing, a select or a calendar
does not open, and `onChange` does not run. The value is still shown and follows the state.

The pane draws the same frame around `TextField`, `TextArea`, `NumberInput`, `Select`,
`Combobox`, `DatePicker`, `TimePicker`, `MonthPicker`, `TagInput`, `Slider`, `RadioGroup`,
`Checkbox`, `Switch`, `SegmentedControl`, `Rating`, `ColorPicker` and `CodeInput`:
`description` under the control while there is no error, and an `error` that is not null,
empty or blank in its place, so a field shows one line under it, not two. (The catalog gives
a `Slider` no `error`.) A `DatePicker`'s `placeholder` is drawn only while it holds no day and
is never stored.

## Text editing

`TextField` and `TextArea` are the component library's text input. The caret, the selection
by pointer and by Shift with the arrows, cut, copy, paste, undo and redo, the word and line
keys and composition by an input method are the library's; the pane keeps the input, its
focus and its text between frames and writes the state on each change.
