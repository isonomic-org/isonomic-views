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

A `TextField` or `TextArea` with `readOnly` is drawn as the library's read-only input: it
takes the focus and Tab stops on it, its text can be selected and copied, and typing changes
nothing. A `NumberInput` with `readOnly` is the same read-only input holding its number, with
its prefix and suffix and no step buttons; arrow keys do not step it. A `Select`, `Combobox`,
`DatePicker` or `TimePicker` with `readOnly` is a box shaped like the field holding what the
control would show (the chosen labels joined by commas, the day or the time) as selectable
text: Tab stops on it, a press does not open it, and nothing changes. The other inputs do not
take `readOnly` the same way: a `MonthPicker` (the month), `TagInput` (the tags joined by
commas), `ColorPicker` (the color's name), `CodeInput` (its digits, or a mark each when masked)
and `FileInput` (the file names) are such a box too. A `Checkbox`, `Switch`, `CheckboxGroup`,
`Slider`, `SegmentedControl`, `RadioGroup`, `Rating`, `Toggle` or `ToggleGroup` with
`readOnly` is drawn as it is, not dimmed, and keeps its place in Tab order, but a press, a key
or a drag changes nothing: the runtime refuses every write through its `bind` and does not
run its `onChange` (`Runtime::read_only`). A form's reset still puts back its declared value.
A read-only `Checkbox`, box of a `CheckboxGroup`, radio of a `RadioGroup` or segment of a
`SegmentedControl` carries the accessible description "Read only"; the library gives a
`Switch`, `Slider`, `Rating`, `Toggle` and `ToggleGroup` no description and no read-only
state, so assistive technology is not told. A control is disabled by its own `disabled` or by a
`Field`, `Form`, `ButtonGroup` or `SplitButton` around it that is disabled
(`Runtime::disabled`), short of a `Dialog`, `Sheet` or `Popover` in between; a disabled field
neither stops a submit nor gives the form a value, and a reorderable `For` inside a disabled
group draws no grips and does not move. A
disabled `NumberInput`, `Slider`, `Select`, `DatePicker` or `Rating` takes no press and no
key: a step button, an arrow key or a typed digit changes nothing, a select or a calendar
does not open, and `onChange` does not run. The value is still shown and follows the state.

The pane draws the same frame around `TextField`, `TextArea`, `NumberInput`, `Select`,
`Combobox`, `DatePicker`, `TimePicker`, `MonthPicker`, `TagInput`, `Slider`, `RadioGroup`,
`Checkbox`, `Switch`, `SegmentedControl`, `Rating`, `ColorPicker`, `CodeInput` and `FileInput`:
the `label` with the mark when `required` or "(optional)" when `optional`, the `description`
under the label while there is no error, and an `error` that is not null, empty or blank
under the control in its place, so a field shows one line of help or error, not two. (A
`Checkbox` or `Switch` has its label beside the box, so its help stands under it.) With
`labels="beside"` on the `Form` or `Field` around it (not reaching into a `Dialog`, `Sheet` or
`Popover`), the label and help stand in a column of
fixed width to the left of the control; with `labels="auto"` they do so while the pane is `md`
wide or wider and stand above it when narrower. The help, or the error, is the accessible
description of a `TextField`, `TextArea` or `NumberInput`, and of the group a `Field`,
`SegmentedControl`, `ColorPicker` or `CheckboxGroup` draws; the library's other controls take
no description. The component library exposes no required state, so `required` is drawn only. (The catalog gives
a `Slider` no `error`.) A `DatePicker`'s `placeholder` is drawn only while it holds no day and
is never stored.

## The invalid look

While a field's error is not null, empty or blank (its own `error`, or the one its `Form` gives it),
its control is drawn with the danger ring the component library gives a field with an error: the
library's own invalid look on `TextField`, `TextArea`, `NumberInput`, a one-choice `Select`,
`DatePicker` (one day, a range, or a day and time), `TimePicker` and `TagInput`'s input. The
library's combobox, which a `Combobox` and a `Select` with `multiple` draw, has no invalid look of
its own, so the pane draws the same ring around it; it does the same for the opener button of a
`Select`, `Combobox` or `DatePicker` in a pane that contains its popups. The ring goes when the
error does. `ViewPane::ringed` (a test hook outside the stable API) says whether the last frame drew
a field's control with it. The library does not tell assistive technology that a field is invalid;
the error is the text under the field.

## Text limit

A `TextField` or `TextArea` never holds or stores more than the text limit, `max_text`
(16 KB). Typed or pasted text past it is cut to its first 16 KB, on a character boundary,
before it is stored and before `onChange` gets it as `event`; the field then shows the cut,
and the cut is a `limit-text` warning on the field. At the limit a typed letter changes
nothing. An action that stores a longer text cuts it the same way (see
[runtime.md](runtime.md)), and a field bound to longer state that came from outside the view
shows and holds only its first 16 KB without writing the state, until the reader's first
edit writes the cut text back. A value a request stores, or a reset puts back, is not cut.

## Segmented control

A `SegmentedControl` whose value is none of its options (null, or a value that is not one of
them) draws no segment as chosen, so what it shows agrees with a `Form`, for which a required
one is then empty; the first press chooses.

## Rating

A `Rating` stores a whole number of stars from 0 to `max`. `max` is rounded and held to 1 to
10 (not a finite number: 5). A bound value is shown rounded half away from zero and held to 0
to `max` (3.5 shows 4, 2.5 shows 3, -1 shows 0, 99 shows `max`); null, a text and anything
else that is not a number show 0. What is shown is never written back; the next change starts
from it. With the focus on it, Right and Up add a star, Left and Down take one, Home sets 0,
End sets `max`, and a digit sets that many stars (more than `max` sets `max`, 0 clears it).
The pointer over a star lights the stars up to it as a preview, stores nothing and runs
nothing; they go back to the stored value when the pointer leaves. A press on a star past the
value sets that star. A press on a lit star sets one below it: a press on the current value
does not clear the rating but lowers it by one, so the one lit star pressed clears it to 0. A
disabled rating takes no press and no key.

## Text editing

`TextField` and `TextArea` are the component library's text input. The caret, the selection
by pointer and by Shift with the arrows, cut, copy, paste, undo and redo, the word and line
keys and composition by an input method are the library's; the pane keeps the input, its
focus and its text between frames and writes the state on each change.
These are tested through the pane: Shift with the arrows selects, cut puts the selection on
the clipboard, undo and redo (Cmd+Z and Cmd+Shift+Z on macOS, Ctrl+Z and Ctrl+Y elsewhere)
step through the edits, the word keys (Option or Ctrl with the arrows) and the line keys move
the caret, and typing replaces a selection. A `TextField` or `TextArea` with no `bind` keeps
what is typed in it, cut to the text limit, stores nothing and still runs `onChange`.

## Number entry

A `NumberInput` takes, while it is typed, an optional sign first, ASCII digits, commas among
the digits before the point and at most one point; commas are dropped when the text is read
(`1,000` is 1000, `-12,345.5` is -12345.5). Anything else (`1e3`, spaces, a second point,
other digit scripts) is not taken, and the field keeps what it held.

## Select

A `Select` follows its state: a value that is none of its options, null too, shows nothing
chosen, and a later value that is an option shows it. While its list is open the arrow keys
move from the chosen option; the state is put back only when it changes.

## Checkbox

`Checkbox indeterminate` draws a dash, partly checked, whatever `bind` holds, and assistive
technology is told the box is mixed. A press on it stores true. Inside a `Form`, a required
box that is indeterminate counts as off.

## Field

`Field` draws its `label` (with the mark when `required`, or "(optional)"), its help under the
label, its children top to bottom, and under them, while it is not blank, its `error` in place
of the help, as a control's are drawn. `disabled` on it disables every control inside. The
children fill its width. The label is the accessible name of a group around the children;
each control inside keeps its own name.

## Slider

`Slider range` draws two thumbs and stores `{start, end}`, each on the grid of `step`; a
missing end is the slider's own `min` or `max`, and ends that cross are shown in order. The
value beside the track reads "20 – 60". `marks` draws points on the track, numbers or records
`{value, label}`, at most 40, leaving out those outside `min` to `max`. `showValue={false}`
leaves the value out beside the track, so the track takes the room. `vertical` stands the
track upright at a fixed height (`style::vertical_slider_height`), lowest value at the bottom,
with the value under it; the arrow keys move it as they do a horizontal one. The library
reports the value to assistive technology as a number only, with no text value, and its keys
move only the last thumb of a range.

## Checkbox group

`CheckboxGroup` draws one library checkbox per option, top to bottom, each with its label and
the option's `description` under it, in a group named by the `label`. The bound list holds the
values of the ticked options in the order of the options: a press adds the option's value or
takes it out and runs `onChange` with the new list. Options with the same value tick and
untick together. Bound values that are no option (filtered out, renamed or put there by the
host) are kept, after the options' values, and tick nothing. A bound value that is not a list
ticks none, and the first press stores a list. Inside a `Form`, a required group needs an
option ticked.

## File input

A `FileInput` draws an outlined button with the upload icon ("Choose a file", or "Choose
files" with `multiple`) and, under it, the name of the file it holds, the names of the files,
or "No file chosen". The button is named by its `label` and says what is chosen, so a screen
reader hears the file. A press asks the host (`Runtime::pick_files`); files dragged over the
button ring it in the primary color, and dropped ones go to the host as the window gave them,
for the host alone. A disabled input takes neither. A host that answers later gives its answer
to `ViewPane::files_chosen` with the pick's ticket.

## Copy

After a `copy` the host allowed, the pane writes the text to the clipboard and shows the
success notification "Copied to the clipboard" (`COPIED`), which a screen reader announces. A
refused copy writes nothing.
