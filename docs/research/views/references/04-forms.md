# References: forms (V-034 to V-052)

Paths checked against each repository's default branch on 6 December 2026; `isonomic-ui`
paths are in the sibling checkout at `UI_REF`.

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-04-01 | V-034 | isonomic-ui | `crates/base/src/input/mod.rs`, `crates/base/src/input/input/mod.rs` | The input entity our fields wrap: text, caret, selection, composition, undo. |
| R-04-02 | V-034 | adobe/react-spectrum | `packages/react-aria/src/textfield/useTextField.ts`, `packages/react-aria/src/label/useField.ts` | A text field's wiring to its label, description and error message, and which one is announced when. |
| R-04-03 | V-034 | emilk/egui | `crates/egui/src/widgets/text_edit/builder.rs` | A native text edit bound to application state every frame: how typed text and outside writes are reconciled, the same two-way problem as `bind`. |
| R-04-04 | V-034 | iced-rs/iced | `widget/src/text_input.rs` | A controlled text input in Rust: value in, message out, cursor state kept in the widget tree. |
| R-04-05 | V-035 | adobe/react-spectrum | `packages/react-aria/src/numberfield/useNumberField.ts`, `packages/@internationalized/number/src/NumberParser.ts` | The fullest number field: partial input allowed while typing ("-", "1."), commit on blur and Enter, clamp and snap to step, locale digits and separators, wheel and arrow stepping. |
| R-04-06 | V-035 | mui/base-ui | `packages/react/src/number-field/root/NumberFieldRoot.tsx` | Step buttons with press-and-hold acceleration and scrubbing; snapping rules for `step` with a `min` offset. |
| R-04-07 | V-035 | isonomic-ui | `crates/base/src/number_input.rs`, `crates/extra/src/amount_stepper.rs` | The library's number input and stepper. |
| R-04-08 | V-035 | emilk/egui | `crates/egui/src/widgets/drag_value.rs` | A number that is dragged or typed, with range clamping and decimals derived from the step. |
| R-04-09 | V-036 | radix-ui/primitives | `packages/react/checkbox/src/checkbox.tsx`, `packages/react/switch/src/switch.tsx` | Checkbox with an indeterminate state and form reset handling; switch as a distinct role. |
| R-04-10 | V-036 | isonomic-ui | `crates/base/src/checkbox.rs`, `crates/base/src/switch.rs` | The library's controls and their pressable states. |
| R-04-11 | V-037 | radix-ui/primitives | `packages/react/slider/src/slider.tsx` | Keys (arrows, Page keys, Home, End), `onValueChange` while dragging against `onValueCommit` on release, several thumbs, inverted and vertical. |
| R-04-12 | V-037 | adobe/react-spectrum | `packages/react-aria/src/slider/useSlider.ts`, `packages/react-aria/src/slider/useSliderThumb.ts` | Track clicks move the nearest thumb; pointer capture so a drag survives leaving the control. |
| R-04-13 | V-037 | isonomic-ui | `crates/base/src/slider.rs` | The library's slider entity. |
| R-04-14 | V-038 | radix-ui/primitives | `packages/react/select/src/select.tsx` | Typeahead, positioning of the open list over the trigger, scroll buttons, groups and disabled items. |
| R-04-15 | V-038 | adobe/react-spectrum | `packages/react-aria/src/select/useSelect.ts`, `packages/react-aria/src/selection/useTypeSelect.ts` | Typing to jump with a timeout buffer; arrow keys changing the value without opening. |
| R-04-16 | V-038 | isonomic-ui | `crates/base/src/select.rs`, `crates/extra/src/described_dropdown.rs` | The library's select and a variant with a description per option. |
| R-04-17 | V-039 | radix-ui/primitives | `packages/react/toggle-group/src/toggle-group.tsx`, `packages/react/roving-focus/src/roving-focus-group.tsx` | One tab stop for the group and arrows inside it (roving focus), with wrap and direction. |
| R-04-18 | V-039 | isonomic-ui | `crates/base/src/toggle_group.rs` | The library's toggle group behind `SegmentedControl`. |
| R-04-19 | V-040 | gpbl/react-day-picker | `packages/react-day-picker/src/DayPicker.tsx`, `packages/react-day-picker/src/useCalendar.ts` | Month grids with locale week starts, disabled days, keyboard movement by day, week, month and year. |
| R-04-20 | V-040 | adobe/react-spectrum | `packages/react-aria/src/datepicker/useDatePicker.ts`, `packages/react-aria/src/datepicker/useDateField.ts`, `packages/@internationalized/date/src/CalendarDate.ts` | A date typed segment by segment (day, month, year each a spin button) with a calendar popover, on a timezone-free calendar date type like ours. |
| R-04-21 | V-040 | isonomic-ui | `crates/base/src/date_picker.rs`, `crates/base/src/date_field.rs`, `crates/base/src/calendar.rs` | The library's picker, segmented field and calendar. |
| R-04-22 | V-041 | radix-ui/primitives | `packages/react/form/src/form.tsx`, `packages/react/label/src/label.tsx` | Field, label, control and message parts; messages matched to validity states; clicking a label focuses its control. |
| R-04-23 | V-041 | mui/base-ui | `packages/react/src/field/root/FieldRoot.tsx` | Field state as data attributes (touched, dirty, invalid, filled, focused) that style the label, control and message together. |
| R-04-24 | V-041 | isonomic-ui | `crates/extra/src/labelled_field.rs`, `crates/component/src/form/field.rs` | The library's labelled field and form field; `field.rs` in the renderer duplicates part of this. |
| R-04-25 | V-042 | radix-ui/primitives | `packages/react/radio-group/src/radio-group.tsx` | Arrow keys move and select, one tab stop, orientation, required and disabled items. |
| R-04-26 | V-042 | adobe/react-spectrum | `packages/react-aria/src/radio/useRadioGroup.ts` | Group label, description and error wiring; focus lands on the selected radio. |
| R-04-27 | V-042 | isonomic-ui | `crates/base/src/radio_group.rs`, `crates/base/src/radio.rs` | The library's radio group used by `widgets/pick.rs`. |
| R-04-28 | V-043 | ant-design/ant-design | `components/rate/index.tsx` | Rating with keyboard (arrows), clearing by clicking the current value, half steps, read-only display. |
| R-04-29 | V-043 | isonomic-ui | `crates/component/src/rating.rs` | The library's rating; it needs keys and registered stars (V-093). |
| R-04-30 | V-044 | radix-ui/primitives | `packages/react/password-toggle-field/src/password-toggle-field.tsx` | Show and hide with the caret kept, the toggle named for assistive technology, and re-masking on form submit. |
| R-04-31 | V-044 | adobe/react-spectrum | `packages/react-aria/src/searchfield/useSearchField.ts` | Search field: Escape clears, Enter submits, a clear button that is not a tab stop. |
| R-04-32 | V-046 | adobe/react-spectrum | `packages/react-aria/src/interactions/useKeyboard.ts` | Key handling that ignores Enter during composition. |
| R-04-33 | V-047 | react-hook-form/react-hook-form | `src/logic/validateField.ts`, `src/logic/createFormControl.ts` | Built-in rules (required, min, max, minLength, maxLength, pattern), validation modes (on submit, on blur, on change, then re-validate on change), dirty and touched, focus on the first error. |
| R-04-34 | V-047 | TanStack/form | `packages/form-core/src/FormApi.ts`, `packages/form-core/src/FieldApi.ts` | Form and field state as plain data with per-event validators and async validation with debounce. |
| R-04-35 | V-047 | rjsf-team/react-jsonschema-form | `packages/core/src/components/Form.tsx` | A whole form generated from a schema, with an error list and live validation switches. |
| R-04-36 | V-047 | colinhacks/zod | `packages/zod/src/v4/core/checks.ts` | The rule vocabulary and its messages. |
| R-04-37 | V-047 | isonomic-ui | `crates/component/src/form/form.rs`, `crates/extra/src/form_card.rs` | The library's form container. |
| R-04-38 | V-049 | downshift-js/downshift | `src/hooks/useCombobox/index.ts`, `src/hooks/useMultipleSelection/index.js` | Combobox and multiple selection as state reducers: every key and click is a named state change, which makes the behaviour table explicit. |
| R-04-39 | V-049 | adobe/react-spectrum | `packages/react-aria/src/combobox/useComboBox.ts`, `packages/react-aria/src/tag/useTagGroup.ts` | Combobox with async loading states and custom values; tag groups with keyboard removal. |
| R-04-40 | V-049 | pacocoursey/cmdk | `cmdk/src/index.tsx`, `cmdk/src/command-score.ts` | Filtering and ranking a list as the reader types. |
| R-04-41 | V-049 | isonomic-ui | `crates/base/src/combobox.rs`, `crates/component/src/typeahead.rs`, `crates/component/src/tag.rs` | The library has a combobox and typeahead: V-049 is mostly catalog and mapping work. |
| R-04-42 | V-050 | adobe/react-spectrum | `packages/react-aria/src/datepicker/useDateRangePicker.ts`, `packages/react-aria/src/calendar/useRangeCalendar.ts` | Range selection with a hover preview, anchor and focus dates, and unavailable dates inside a range. |
| R-04-43 | V-050 | isonomic-ui | `crates/base/src/time_field.rs`, `crates/component/src/time/time_picker.rs`, `crates/extra/src/period_picker.rs` | The library's time field, time picker and period picker. |
| R-04-44 | V-051 | omgovich/react-colorful | `src/components/common/Interactive.tsx` | A pointer and keyboard surface for a picker. Ours picks from a palette, so only the interaction applies. |
| R-04-45 | V-051 | guilhermerodz/input-otp | `packages/input-otp/src/input.tsx` | One real input drawn as N boxes: paste, selection and autofill work because it is a single field. |
| R-04-46 | V-051 | radix-ui/primitives | `packages/react/one-time-password-field/src/one-time-password-field.tsx` | The other design: N inputs with paste spreading and auto-advance. |
| R-04-47 | V-051 | isonomic-ui | `crates/base/src/otp_input.rs`, `crates/base/src/color_picker.rs` | The library's code input and colour picker. |
| R-04-48 | V-052 | react-dropzone/react-dropzone | `src/index.tsx` | A drop target with accept rules, rejections and keyboard access; the file dialog is the browser's, as ours is the host's. |
| R-04-49 | V-052 | isonomic-ui | `crates/extra/src/file_dropzone.rs`, `crates/component/src/attachment.rs` | The library's drop zone and attachment row. |
| R-04-50 | V-045 | validatorjs/validator.js | `src/lib/isEmail.js` | Every question an email rule must answer, as options: display names, a required top-level label, addresses by number, length limits, a list of refused hosts. |
| R-04-51 | V-045 | colinhacks/zod | `packages/zod/src/v4/core/regexes.ts` | Several named email patterns side by side (a practical default, the one browsers use, a strict one, one for other scripts): the default is deliberately not the standard's grammar. |
| R-04-52 | V-048 | isonomic-ui | `crates/component/src/input/input.rs`, `crates/component/src/input/number_input.rs`, `crates/component/src/time/date_field.rs`, `crates/component/src/select.rs` | Where the invalid state exists (input, date field), where it is one line away (the number input wraps the input) and where it is absent (select). |
| R-04-53 | V-048 | radix-ui/primitives | `packages/react/form/src/form.tsx` | Validity lives on the field; the label, the control and the message each get an invalid mark from it, and the control gets the state assistive technology reads. |
| R-04-54 | V-048 | mui/base-ui | `packages/react/src/field/root/FieldRoot.tsx`, `packages/react/src/field/control/FieldControl.tsx` | Any control placed in a field takes the field's invalid, touched and dirty states with no code per control. |
| R-04-55 | V-048 | adobe/react-spectrum | `packages/react-aria-components/src/FieldError.tsx` | The error text is tied to the control as its described-by text and appears with the invalid state, never one without the other. |

## Reading notes

- **Partial input** (R-04-05): the number field keeps what the reader typed until blur or
  Enter and only then parses, clamps and snaps. Our rule ("leave the text alone while it has
  the focus and is not a number") is the first half; the second half (snap to step on commit,
  revert on invalid) should be stated.
- **Change versus commit** (R-04-11): sliders and number fields have two events. `onChange`
  fires during a drag; a commit event on release is what a `query` should hang off.
- **Validation timing** (R-04-33): the pattern readers find least annoying is "validate on
  submit first, then on change". `Form` should own that so authors stop writing
  `local.tried`.
- **Library coverage**: R-04-41, R-04-43, R-04-47 and R-04-49 show the component library
  already holds combobox, time, code input, colour and file drop. The missing work in this
  group is catalog entries, bindings and tests.
- **An email rule is a product choice** (R-04-50, R-04-51): no reference checks the
  standard's grammar by default. Ours should be written down as the rule it is (one `@`,
  a dotted domain, no spaces) with the length limits added, not grown towards the standard.
- **Invalid belongs to the field** (R-04-53 to R-04-55): the references set it once on the
  wrapper and every control inside shows it. `field.rs` already knows the error; the
  missing piece is three controls in the library that can show a ring (R-04-52).
