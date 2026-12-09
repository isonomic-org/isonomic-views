# Renderer: what the form controls do

Part of the [renderer](renderer.md) spec.

## Changes

A control's `onChange` runs after the bound value was written, so its actions read the new
value in state, and `event` is that value: the text of a `TextField` or `TextArea`, the number
a `NumberInput` stores (after `min` and `max`), true or false for a `Switch`, the number of a
`Slider`, the option value of a `Select` or `SegmentedControl`, and the date of a
`DatePicker`. It runs once per changed value: typing that leaves the text as it was,
confirming the option already chosen in a `Select`, pressing the segment already chosen and
picking the day already shown run nothing. A write by an action or by another control is not
the reader's change and runs nothing.

## Steps and limits

A `NumberInput` steps by its `step` (1 by default) on a press of its up or down button and on
the Up and Down keys while it has the focus; the pane does the step, not the input, so the
result is held to `min` and `max` and goes through `onChange` like a typed number. The sum is
rounded to the decimals of the step and of the value, so three steps of 0.1 from 0 store 0.3.
A `Slider`'s `step` that is not a positive number is 1; its value is stored with the decimals
of its step and bounds (0.3, not the 32-bit 0.30000001), and a bound value outside the range
is shown at the nearer end without being written.

## Disabled, help and error

A disabled `NumberInput`, `Slider`, `Select`, `DatePicker` or `Rating` takes no press and no
key: a step button, an arrow key or a typed digit changes nothing, a select or a calendar
does not open, and `onChange` does not run. The value is still shown and follows the state.

`description` is drawn under the control while there is no error. An `error` that is not
null, empty or blank is drawn in its place, so a field shows one line under it, not two;
this holds for every control that takes them (`NumberInput`, `Switch`, `SegmentedControl`,
`RadioGroup`, `TimePicker`, `TagInput`, `ColorPicker` and the text fields). A
`DatePicker`'s `placeholder` is drawn only while it holds no day and is never stored.

## Text editing

`TextField` and `TextArea` are the component library's text input. The caret, the selection
by pointer and by Shift with the arrows, cut, copy, paste, undo and redo, the word and line
keys and composition by an input method are the library's; the pane keeps the input, its
focus and its text between frames and writes the state on each change.
