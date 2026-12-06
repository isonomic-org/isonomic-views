# QA plan: forms, part 1 (V-034 to V-040)

Part 2 (V-041 to V-052) is [04-forms-b.md](04-forms-b.md). Conventions: [README.md](README.md).
Every UI case runs three ways in (whole, streamed, after an unrelated edit) unless it says
otherwise.

## Common cases for every control with `bind`

Run each of these for `TextField`, `TextArea`, `NumberInput`, `Checkbox`, `Switch`, `Slider`,
`Select`, `SegmentedControl`, `RadioGroup`, `Rating` and `DatePicker`. The case ID takes the
control's feature number (for example Q-037-C3 for the slider).

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| C1 | UI | Bind to `local.v` with a starting value; draw. | The control shows the value. |
| C2 | UI | Change it as a reader would. | State holds the new value; `onChange` ran once with the value as `event`, after the write; a `Text` reading the path shows it in the same frame. |
| C3 | UI | Set the path from a button's action. | The control shows the new value next frame; `onChange` did not run. |
| C4 | UI | No `bind`. | The control works for the reader and `onChange` receives values; nothing is written. |
| C5 | UI | `disabled`. | No change on click or key; the arrow cursor; not a Tab stop; `disabled={local.off}` flipping while focused drops the focus cleanly. |
| C6 | UI | Inside `For each={shared.rows}` with `bind={item.v}`; change row 2. | `shared.rows.1.v` changes; other rows untouched; their bindings not re-evaluated. |
| C7 | UI | Two instances bound to one path. | Both show the same value after either changes. |
| C8 | UI | State holds a value of the wrong type (text for a number, a number for a boolean, a record). | The control shows its empty or default look; no panic; no write until the reader acts. |
| C9 | UI | The control is inside an `If` that turns false while it has the focus. | Focus leaves; no stale write next frame; turning the `If` back gives a fresh control with the bound value. |
| C10 | UI | An unrelated edit while the control is focused and half-used (text typed, popup open, thumb held). | Focus, text, caret and the popup survive. |
| C11 | UI | Stream the view so the control's opening tag arrives one attribute per chunk. | The control appears once its tag is whole enough per the parser's rule; props arriving later apply without resetting its value. |
| C12 | UI | Cursor and states. | Hand when enabled, arrow when disabled, text cursor in text fields; hover and pressed looks; focus ring on keyboard focus only. |
| C13 | S | Light and dark, each state: empty, filled, focused, disabled, with error. | Looked at; tokens only. |

## V-034 Text field and text area

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-034-01 | UI | Type `hello`. | State is `hello`; five `onChange` runs with `h`, `he`, ... |
| Q-034-02 | UI | Place the caret in the middle of `hello`, type `X`. | `heXllo`; the caret after `X`. |
| Q-034-03 | UI | Select all, cut, paste twice, undo twice, redo once. | Text and state agree after every step. |
| Q-034-04 | UI | Double click a word; triple click; shift plus arrows; word and line movement keys. | Selection as the platform does it. |
| Q-034-05 | UI | With the caret mid-text, an action sets the path to another value. | The text is replaced; the caret is at the end (or as documented); no crash on a caret past the end. |
| Q-034-06 | UI | An action sets the path to the value the field already shows. | Nothing moves; the caret stays. |
| Q-034-07 | UI | `onChange={set(local.v, upper(event))}`. | The field shows upper case; no loop; the caret stays where typing left it. |
| Q-034-08 | UI | Paste text with line breaks into a `TextField`. | Breaks become spaces (or as documented); one line. |
| Q-034-09 | UI | Paste 1 MB. | Cut at 16 KB on a character boundary; no hang; a visible sign that it was cut. |
| Q-034-10 | UI | Type an emoji family and a letter with a combining accent; press Backspace once each. | One visible character removed per press. |
| Q-034-11 | UI | Type right-to-left text, then digits. | The caret and selection move visually correctly; state holds logical order. |
| Q-034-12 | UI | Compose a character with an input method (start, update, commit). | No state write and no `onChange` during composition; one write at commit. |
| Q-034-13 | UI | `placeholder` with empty, null and absent state. | Shown in all three; gone on the first character. |
| Q-034-14 | UI | `TextArea rows={4}`: type six lines. | The area scrolls or grows as documented; Enter adds a line; state has the breaks. |
| Q-034-15 | UI | Type in field A while field B streams in below it. | A keeps focus and caret; no dropped key. |
| Q-034-16 | UI | Tab from the field before it, Shift+Tab back. | Focus order follows the document. |
| Q-034-17 | UI | A `Timer` writes the bound path every second while the reader types. | Documented winner; no interleaved text. |

## V-035 Number input

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-035-01 | UI | Type `42`. | State is the number 42 (not text). |
| Q-035-02 | UI | Type `-`. | The field shows `-`; state unchanged; then `5` gives -5. |
| Q-035-03 | UI | Type `1.`, then `5`. | The dot is not eaten; state 1.5. |
| Q-035-04 | UI | Type `abc`, blur. | The text reverts to the last number; state unchanged. |
| Q-035-05 | UI | `min={0} max={10}`: type `50`, press Enter. | Held to 10; `onSubmit` gets 10. Record what blur does. |
| Q-035-06 | UI | Press the up button at 10 with `max={10}`; the down button at 0 with `min={0}`. | No change; the button looks disabled or does nothing. |
| Q-035-07 | UI | `step={0.1}`: press up ten times from 0. | Shows 1, never `0.9999999999999999`. |
| Q-035-08 | UI | Arrow up and down keys in the field; hold a step button. | Steps by `step`; holding repeats. |
| Q-035-09 | UI | `prefix="$"`, `suffix="%"`. | Drawn; not part of the value; not selectable as value text. |
| Q-035-10 | UI | State holds 12345.678 with no `step`. | Shown without grouping surprises; typing `1,000` gives 1000 or is refused, as documented. |
| Q-035-11 | UI | Clear the field. | State is null (or as documented); a `Text` reading it shows blank, not `null`. |
| Q-035-12 | U | `min={10} max={1}`, `step={0}`, `step={-1}`. | `bad-value`; at run time no panic. |
| Q-035-13 | UI | State arrives outside the range (`min={0}`, value -5). | Shown as -5 until the reader commits; then held. |
| Q-035-14 | UI | Type `1e3`, `.5`, `+5`, `٥`, `1 000`. | Each parsed or refused as documented. |
| Q-035-15 | UI | Very large value `1e21`; 17 significant digits. | No overflow of the box; no precision surprise beyond what a float gives. |

## V-036 Checkbox and switch

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-036-01 | UI | Click the box; click the label; press Space with focus. | Each toggles once. |
| Q-036-02 | UI | Press, drag off, release. | No toggle. |
| Q-036-03 | UI | Bound value null. | Off; a click writes true. |
| Q-036-04 | UI | A label of 200 characters in a 240 px column. | Wraps; the box stays on the first line. |
| Q-036-05 | UI | `description` and `error` together; `error` null. | Error shows in the danger colour when present, else the description. |
| Q-036-06 | UI | `TODO`: toggle a row's checkbox. | The count of done items updates in the same frame. |
| Q-036-07 | UI | `Switch` with Enter and Space. | Space toggles; Enter as the library does (record it). |

## V-037 Slider

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-037-01 | UI | Drag the thumb from 25 to 100 in `CALC`. | `shared.seats` follows; the `Stat` updates every frame of the drag; `Runtime::evals` rises only by the bindings that read it. |
| Q-037-02 | UI | Click the track at 75 percent. | The value jumps there, snapped to `step`. |
| Q-037-03 | UI | Arrow right, arrow left, Page up, Home, End. | Plus step, minus step, a larger step, `min`, `max`. |
| Q-037-04 | UI | Drag past the right end and release outside the pane. | Value is `max`; the drag ends cleanly; no stuck pressed state. |
| Q-037-05 | UI | `min={5} max={5}`; `step={50}` on 0 to 100; value 33 with `step={10}`. | No division by zero; thumbs sit at valid places; 33 shown as is until moved. |
| Q-037-06 | UI | `onChange={query("q", {n: event}, local.r)}`; drag across 50 values. | Today: one request per change, each replacing the last (V-011). Wanted: `onCommit` gives one. |
| Q-037-07 | UI | Value from state outside `min..max`. | Thumb at the end; state untouched until moved. |
| Q-037-08 | UI | Slider inside a `ScrollArea`: wheel over it. | The area scrolls; the value does not change. |

## V-038 Select

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-038-01 | UI | Click, choose the second option. | Stored (`value` for record options, the text for text options); popup closes; focus back on the field. |
| Q-038-02 | UI | Open with Space, Enter, arrow down; move with arrows; Enter; Escape. | Opens; moves; picks; Escape leaves the value alone. |
| Q-038-03 | UI | Open, type `pr`. | The highlight jumps to the first option starting with "pr". |
| Q-038-04 | UI | Press outside while open. | Closes; no change; the press does not also activate what was under it (or as the library does: record). |
| Q-038-05 | UI | Bound value not among the options; null. | Placeholder shown; state unchanged. |
| Q-038-06 | UI | `options={local.opts}`; an action appends an option while the popup is open. | No crash; the list updates or the popup closes; state kept. |
| Q-038-07 | UI | 500 options. | Opens within a frame budget; scrolls; typeahead works. |
| Q-038-08 | UI | Options `["a", "a"]`; `[{label: "A", value: 1}, {label: "B", value: 1}]`; `[]`. | No panic; the documented choice; an empty list shows an empty popup or stays closed. |
| Q-038-09 | UI | The field at the bottom edge of the window; inside a `Dialog`; inside a `ScrollArea`. | The popup flips or shifts to stay in the window; draws above the dialog; is not clipped by the scroll area. |
| Q-038-10 | UI | Unrelated edit while the popup is open. | The popup stays open (the entity is rebuilt only when options change). |

## V-039 Segmented control

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-039-01 | UI | Click each segment. | One chosen at a time; state follows. |
| Q-039-02 | UI | Arrow keys; Tab. | Arrows move the choice inside; Tab leaves the group (one tab stop). |
| Q-039-03 | UI | Eight long options in a 300 px column. | The documented overflow (truncate, scroll or shrink); no overlap. |
| Q-039-04 | UI | Value not among the options. | Nothing chosen; first arrow key chooses the first. |

## V-040 Date picker

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-040-01 | UI | Open; pick the 15th. | State is a date value; `formatDate` of it shows the 15th; popup closes. |
| Q-040-02 | UI | Arrow keys in the calendar; Page up and down. | Day, week and month movement; focus stays in the grid across months. |
| Q-040-03 | UI | Fixture clock on 29 February 2028. | Today is marked; February has 29 days. |
| Q-040-04 | UI | No clock. | No today mark; opens on the bound date or a fixed month; no crash. |
| Q-040-05 | UI | Bound value is the text `2026-03-01`; is `"soon"`; is null. | Shown as a date or empty, as documented; a pick writes a date. |
| Q-040-06 | UI | Escape with the calendar open; press outside. | Closes; value unchanged. |
| Q-040-07 | UI | Clock moves past midnight while open. | The today mark moves on the next frame. |

## Decisions needed

- C4: what a control without `bind` shows after the frame of a change.
- Q-034-05, Q-034-17: caret and winner on outside writes.
- Q-035-05, Q-035-10, Q-035-11, Q-035-14: commit on blur, group separators, empty value,
  accepted spellings.
- Q-038-04: whether an outside press is swallowed.
