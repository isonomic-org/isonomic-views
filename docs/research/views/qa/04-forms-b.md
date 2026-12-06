# QA plan: forms, part 2 (V-041 to V-052)

Part 1 is [04-forms.md](04-forms.md), which also holds the common cases C1 to C13 that apply
to `RadioGroup` and `Rating`. Conventions: [README.md](README.md).

## V-041 Label, help text, required mark, error text

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-041-01 | UI | For each of `TextField`, `TextArea`, `NumberInput`, `Select`, `DatePicker`, `SegmentedControl`, `RadioGroup`, `Rating`: `label`, `description`, `required`. | `ViewPane::field` reports the label, the mark and the description; the mark is in the danger colour after the label. |
| Q-041-02 | UI | Add `error="Too short"`. | The error replaces the description, in the danger colour; text fields show the invalid ring. |
| Q-041-03 | UI | `error=""`, `error={null}`, `error={local.missing}`. | No error; the description shows. |
| Q-041-04 | UI | `error={local.tried && local.name == "" ? "Enter a name." : null}`; press the submit button that sets `tried`; then type a letter. | The error appears on the press and goes on the first character, in the same frame. |
| Q-041-05 | UI | An error of 300 characters under a 200 px field. | Wraps; nothing overlaps the next field. |
| Q-041-06 | UI | Measure the field's height with help, then with an error of the same line count. | Equal: nothing below moves. Record the jump when line counts differ. |
| Q-041-07 | UI | `Checkbox` and `Switch` with `description` and `error`. | The line under the label; the label stays beside the box. |
| Q-041-08 | UI | `Slider` with `description`; with `error` (not taken). | Description shows; `error` is `unknown-prop`. |
| Q-041-09 | U | `required` on `Checkbox`. | `unknown-prop` today (recorded as a gap). |
| Q-041-10 | UI | `NumberInput`, `Select`, `DatePicker` with an error. | Today: error text but no ring (V-048). Wanted: the ring. |
| Q-041-11 | S | `corpus/workspace-form.view`, `account-signup.view`, `event-signup.view` in both themes. | Looked at: marks, help and errors line up across fields in a column and in a row. |
| Q-041-12 | UI | Click a field's label. | Focus goes to its control (wanted; record today's behaviour). |

## V-042 RadioGroup

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-042-01 | UI | Options as texts; as records with `description`. | One radio per option; the help line under its radio; choosing stores the text or the `value`. |
| Q-042-02 | UI | Arrow down, up, right, left; Home; End; Tab. | Arrows move and select, wrapping; Tab leaves the group; one tab stop, on the chosen radio. |
| Q-042-03 | UI | `direction="horizontal"` with six options in a narrow column. | Wraps or scrolls as documented; no overlap. |
| Q-042-04 | UI | Element IDs. | Radio `i` is the group's ID plus the index; the help is `help` inside it (as `tests/cursors.rs` expects). |
| Q-042-05 | UI | Options reorder by an action while the second is focused. | Today: focus stays on index 1. Wanted: follows the value. |
| Q-042-06 | UI | Duplicate values; one option; no options. | No panic; documented choice; an empty group draws its label and nothing else. |
| Q-042-07 | UI | Click a radio's help line. | Chooses that radio (or not: record and decide). |

## V-043 Rating

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-043-01 | UI | Click the fourth star of five. | State is 4; four stars filled. |
| Q-043-02 | UI | Hover the second star while 4 is set; leave. | Preview shows 2; leaving restores 4; state never changed. |
| Q-043-03 | UI | Click the fourth star again. | Documented: stays 4 or clears to 0. |
| Q-043-04 | UI | `max={10}`, `max={1}`, `max={0}`, `max={11}`, `max={2.5}`, `max="NaN"`. | 10; 1; then the documented fallbacks; a non-finite `max` draws five. Constants outside 1 to 10 are `bad-value`. |
| Q-043-05 | UI | Bound value 3.5, -1, 99, null, `"3"`. | Draws the nearest whole number inside 0 to `max`; state untouched until a click. |
| Q-043-06 | UI | Focus the rating; arrow right, arrow left, Home, End, digit `3`. | Today: nothing (recorded gap). Wanted: plus one, minus one, 0, `max`, 3. |
| Q-043-07 | UI | `disabled`. | No hover preview; no change; arrow cursor. |

## V-044 TextField type

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-044-01 | UI | `type="password"`: type `secret`. | Dots; state is `secret`. |
| Q-044-02 | UI | Press the show button; redraw ten frames; press again. | Shown until pressed again; the state of the button holds between frames. |
| Q-044-03 | UI | `type={local.t}` going `password` to `text` to `password`. | Masked, unmasked, masked; the reader's show choice is reset only on such a change. |
| Q-044-04 | UI | A password field in a `For` row; the row leaves the page (an `If`) and returns. | Masked afresh. |
| Q-044-05 | UI | Select all in a masked field and copy. | The clipboard does not receive the password. |
| Q-044-06 | UI | Drag a text selection across the page over a password field. | The page selection never includes the field's text. |
| Q-044-07 | UI | `type="search"`: type, press Escape; press Escape again. | Cleared; state empty; `onChange` ran once; the second Escape goes to the container (closes a popover, for example). |
| Q-044-08 | UI | `type="email"`: type `not an address`. | Accepted; no error by itself. |
| Q-044-09 | U | `type="number"`, `type={1}`. | `bad-value` with a hint (`NumberInput`). |
| Q-044-10 | U | A password field with `bind={shared.pw}`. | Wanted: a `secret-in-shared` warning. |

## V-045 `isEmail()` and `endsWith()`

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-045-01 | U | True for `a@b.co`, `first.last+tag@sub.example.org`. | true. |
| Q-045-02 | U | False for `a@b`, `a b@c.de`, `@b.co`, `a@.co`, `a@b..co`, `a@b.co.`, `a@@b.co`, empty text, text with a line break. | false. |
| Q-045-03 | U | `isEmail(null)`, `isEmail(5)`. | null or false as documented. |
| Q-045-04 | U | `endsWith("report.pdf", ".pdf")`, `endsWith("a", "")`, `endsWith("", "a")`, `endsWith(null, "a")`, a suffix longer than the text, a multi-byte suffix. | true, true, false, null, false, correct by characters. |
| Q-045-05 | U | `" a@b.co "` (spaces around); a 65-character name; a 255-character address; `a@-b.co`. | Today: true, true, true, true. Wanted: true (trimmed), false, false, as documented. |
| Q-045-06 | U | The rule list in `docs/spec/expressions.md` against the test table. | Wanted: one test row per rule; the test fails when a rule has none. |

## V-046 Submit on Enter

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-046-01 | UI | `TextField onSubmit={append(shared.items, {t: event}); set(local.t, "")}` bound to `local.t`: type `milk`, Enter. | One item added with `milk`; the field is empty; focus and caret stay. |
| Q-046-02 | UI | Enter in an empty field. | `onSubmit` runs with `""` (the view decides); recorded. |
| Q-046-03 | UI | `NumberInput min={1} max={5}`: type `9`, Enter. | `event` is 5. |
| Q-046-04 | UI | `TextArea`: Enter; Ctrl+Enter; Cmd+Enter. | A line break; submit; submit. |
| Q-046-05 | UI | A disabled field. | Nothing. |
| Q-046-06 | UI | Enter while an input method is composing. | No submit. |
| Q-046-07 | UI | Hold Enter for a second. | One submit per key press, or repeats as documented. |
| Q-046-08 | UI | `onSubmit={call("save", {v: event})}` on `DenyAll`. | The host is asked (reader-started) and refuses with a diagnostic. |
| Q-046-09 | UI | `onSubmit` with `confirm` then `set`; agree. | `event` still holds the submitted value after the question. |

## V-047 Form (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-047-01 | UI | A form with two required fields; press submit with both empty. | Wanted: `onSubmit` does not run; both errors show; focus on the first. |
| Q-047-02 | UI | Before any submit, type in a field and delete it. | Wanted: no error until the field is left or a submit is tried. |
| Q-047-03 | UI | After a failed submit, fix a field. | Wanted: its error clears on the keystroke that fixes it. |
| Q-047-04 | UI | Enter in any single-line field. | Wanted: submits the form. |
| Q-047-05 | UI | `reset`. | Wanted: values back to the starting record; errors and `submitted` cleared. |
| Q-047-06 | U | Rules `min`, `max`, `minLength`, `maxLength`, `email`, `pattern`, `rule` at their boundaries and with null. | Wanted: null passes every rule except `required`. |
| Q-047-07 | UI | `onSubmit` with a pending `call`. | Wanted: the submit button is disabled and shows progress until settled; a second Enter does nothing. |
| Q-047-08 | UI | A field with both a rule and an explicit `error` formula. | Wanted: the explicit `error` wins. |
| Q-047-09 | U | A `Form` inside a `Form`; a field with `name` outside a `Form`. | Wanted: `misplaced`; a warning. |

## V-048 to V-052 (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-048-01 | UI | `NumberInput`, `Select`, `DatePicker` with an error. | Wanted: the danger ring, same token as text fields. |
| Q-048-02 | UI | The same three with the error cleared by the next keystroke or choice. | Wanted: the ring goes in the same frame as the error text. |
| Q-048-03 | UI | An invalid `NumberInput`, focused; then blurred; then disabled. | Wanted: focus ring; danger ring; no ring. |
| Q-048-04 | UI | An invalid `Select` and `DatePicker` with the popup open. | Wanted: the ring is on the trigger only; the popup has none; choosing a valid value clears it. |
| Q-048-05 | UI | `Checkbox`, `Switch`, `Slider`, `RadioGroup`, `Rating` with an error. | Error text under the control; a ring or none as documented. |
| Q-048-06 | UI | Set whole, streamed, and after an unrelated edit, each with one invalid field of each kind. | Wanted: the same rings in all three. |
| Q-048-07 | S | A form with every control invalid, both themes. | Wanted: one danger colour throughout; looked at. |
| Q-049-01 | UI | `Select multiple`: choose three, then remove one from its chip with the pointer and with Backspace. | Wanted: state is a list in choice order; the popup stays open while choosing. |
| Q-049-02 | UI | `Combobox`: type `be`. | Wanted: options filter; arrows move; Enter picks; Escape restores the old value. |
| Q-049-03 | UI | `Combobox onSearch` with a held answer. | Wanted: a spinner in the list; a newer keystroke replaces the pending request; results for an old text never show. |
| Q-049-04 | UI | `TagInput`: type `a,b` Enter; paste `c, d\ne`; Backspace on empty; add a duplicate. | Wanted: `[a, b]`; five tags; four; refused. |
| Q-050-01 | UI | `TimePicker step={15}`: type `9:07`, blur. | Wanted: 9:00 or 9:15 as documented; stored as minutes. |
| Q-050-02 | UI | `DatePicker range`: click the 3rd, hover the 9th, click the 9th; then click the 1st. | Wanted: preview 3 to 9; stored `{start, end}`; a new click starts a new range. |
| Q-051-01 | UI | `ColorPicker`: pick `green`. | Wanted: state is the token name; no hex anywhere. |
| Q-051-02 | UI | `CodeInput length={6}`: paste `123456`; paste `12-34-56`; type and Backspace. | Wanted: filled; digits kept; Backspace moves back. |
| Q-052-01 | UI | `FilePicker` on `DenyAll`; on a fixture host that grants `{name, size, kind, handle}`. | Wanted: a denied notice; state holds the record; no path and no bytes in state. |

## Decisions needed

- Q-042-07, Q-043-03, Q-046-02, Q-046-07, Q-045-03, Q-045-05 (a hyphen at the start of a
  domain label), Q-048-05 (a ring on controls that are not boxes).
