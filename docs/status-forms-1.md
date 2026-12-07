# Status: form controls, first part

The entries of 4 December 2026 (radio groups, ratings, field types, help on every control,
the cursor audit, `Else` and four text functions, and the review fixes of that day), newest
first, moved out of [status.md](status.md) to keep both files under the size limit. Every
deviation from the issues is stated here.

## 2026-12-04 · Review fixes: masks, star counts, padding sizes, radio IDs

- A password field in a row that is hidden and shown again stays masked: the pane now forgets
  a field's mask when it drops the field's input, so the new input is masked afresh.
- `Rating` ignores a `max` or a value that is not a finite number (`max="NaN"` panicked in
  `clamp`); it falls back to five stars and zero.
- `padStart` and `padEnd` count the bytes of the pad they would build, from the characters
  taken from `fill`, with saturating arithmetic: `padStart("x", 10000000000000000000, "ab")`
  is a size error instead of an overflow, and a long fill no longer counts as `need` copies of
  itself, so `padStart("a", 40000, "xyz")` fits the text limit.
- Each radio's help line has the element ID `help` under its radio, which the group numbers
  by index, so every part of a radio group has its own ID.

## 2026-12-04 · Cursor audit, `Else` and four text functions

The second batch from `FEATURES.md`: items 93 (cursors, hover and pressed states), 81 (`else`)
and part of 88 (text functions). The checklist now reads 60 done, 11 partial, 29 missing.

- Cursors: the new headless test `tests/cursors.rs` reads each element's cursor from the
  library's snapshots. Every control a reader presses shows the pointing hand: button, link,
  checkbox, switch, each segment, radio and tab, the accordion header, the menu and popover
  buttons, and the link that opens clamped text. Disabled button, checkbox, switch and radios
  show the arrow.
- A link inside a sentence: the paragraph's element is now registered for lookup and asks for
  the hand while one of its links is under the pointer. `ViewPane::link_look(link)` gives
  `LinkLook::Rest`, `Hover` or `Pressed`, the same three steps the drawing uses. The test
  walks the pointer onto the link, presses, releases (the link runs), and drags off a pressed
  link (it goes back to rest and the release runs nothing).
- `Else`: shows its children when the `If` right before it is hidden; with `when` it is an
  else-if and a further `Else` may follow. Works in the page and among a menu's items. The
  validator reports an `Else` that follows nothing as `else-without-if`. The runtime gives the
  chain (`Runtime::branch`, `Chain`), so the renderer and the menu share it.
- Formulas: `indexOf(text_or_list, x)` (-1 when absent), `padStart` and `padEnd(text, length,
  fill?)`, `repeat(text, n)`. All count in characters, and a result longer than the text limit
  is a size error, raised before the text is built.
- Corpus: new view `invoice-status` (an `If`/`Else when`/`Else` chain, invoice numbers padded
  with `padStart`, leader dots with `padEnd`). No other screenshot changed.

Deviations:
- No `Switch`/`Case`: an `Else when` chain does the same job with one fewer tag.
- A rating's stars and a date picker's field are not registered for lookup by the library, so
  the cursor test cannot check them; the library's source makes both `pressable`.
- The I-beam over selectable text is set while the text paints and is not in any snapshot, so
  it is not checked.
- Local builds again used an export of the library at `UI_REF` inside `target/`, with a
  temporary path and a temporary workspace `exclude`; the committed manifests are unchanged.

## 2026-12-04 · Radio groups, ratings, field types and help on every control

Parity step 4, the next parts after 4a: `RadioGroup`, field types and rating. `Form` with
rules (4b) is not in this batch.

- `RadioGroup`: one value from `options` (texts, or records with `label`, `value` and
  `description`), `direction` vertical or horizontal, with `label`, `description`,
  `required`, `error`, `disabled` and `onChange`. Pressing a radio or the arrow keys choose.
- `Rating`: a row of `max` stars (1 to 10, default 5) storing a whole number; pressing the
  last lit star lowers it by one.
- `TextField type`: `password` (masked, with a show/hide button), `email` (an address for
  autofill and assistive technology), `search` (a search icon, Escape clears).
- `SegmentedControl` takes `label`, `description`, `required` and `error`; `Checkbox` and
  `Switch` take `description` and `error`, drawn under the box.
- Formulas: `isEmail(text)` (a shape check, no lookup) and `endsWith(text, suffix)`.
- Every new control is the library's own, with the pointing hand, a hover and a pressed look
  and the focus ring.
- Corpus: new view `account-signup`. No other screenshot changed: a field with no help or
  error is drawn as before.
- `FEATURES.md`: a checklist of 100 features, each marked done, partial or missing.

Deviations:
- No `Form` yet, so `required` still only draws the mark and `type="email"` checks nothing;
  a view writes `error={!isEmail(local.mail) ? "..." : null}`.
- `Checkbox` and `Switch` take no `required`: the mark would have to sit inside the library's
  label. Asked of nobody yet; noted here.
- `Rating` has no keyboard control: the library's stars take the pointer only. The rating
  color is the library's.
- The rating test presses the stars by position, because the library does not register them
  for lookup by ID. Radios are found by ID.
- A plain Tab press did not move the focus in the headless window; the test moves it with the
  window's focus-next instead.
- Local builds here used an export of the library at `UI_REF` inside `target/`, with a
  temporary path; the committed manifests are unchanged.
