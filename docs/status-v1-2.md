# Status: formula chains, key presses and tests of the built surface

The entries of 8 December 2026 for long formula chains, crossed bounds, streamed props and
accessible names, key presses with hover and focus, and the tests for the built surface,
newest first, moved out of [status.md](status.md) to keep both files under the size limit.
Every deviation from the issues is stated here.

## 2026-12-08 · Long formula chains, crossed bounds, streamed props, accessible names

Fixes #123, #124, #125, #126 and #127.

- Formulas: the parser caps the height of an expression tree at 128 levels (`MAX_HEIGHT`),
  counting every operator of a chain such as `1 + 1 + 1` or `a.b.c`. A longer chain is an
  `expr-syntax` diagnostic ("expression nested too deeply") instead of a stack overflow
  that aborted the process. A tree at the cap evaluates on a 1 MB stack in a debug build.
- `Slider` and `NumberInput`: a bound that is not a finite number is no bound and crossed
  bounds are swapped, so neither panics; a NaN slider value shows the low end and a step
  that is not positive is 1. The validator warns when constant bounds are crossed.
- `Accordion`: the sections marked `open` are read on every frame until the reader presses
  one, so a section that streams in late opens (the `faq`, `photosynthesis-explainer` and
  `release-notes` corpus views now stream to what they show whole).
- `TextField` and `TextArea`: `placeholder` and `rows` follow edits and streaming.
- Accessible names: the `label` of `TextField`, `TextArea`, `NumberInput`, `Slider`,
  `Select`, `TagInput` names the control; `RadioGroup`, `SegmentedControl`, `Rating`,
  `DatePicker`, `CodeInput` and `ColorPicker` sit in a group that carries it.

Deviations:
- Crossed bounds computed at run time are swapped silently; only constant bounds get a
  diagnostic.
- `MonthPicker` keeps its spoken name "label: month", so it also says what it holds.

## 2026-12-08 · Key presses, hover and focus

Parity step 3, last part; FEATURES.md item 82.

- `onKey` and `keys` on the `View`: `onKey` runs when the reader presses a key while the view
  or something in it has the focus, with the key's name as `event`. A name lists the held
  modifiers in the order `ctrl`, `alt`, `shift`, `meta`, then the key, joined by `+`:
  "ctrl+k", "shift+enter", "escape", "?". Letters are lower case, and a capital is `shift`
  with its letter ("A" is "shift+a"). Any other character is named by what Shift makes it
  type, without `shift`, whatever else is held: Shift and `/` is "?", Ctrl, Shift and `/` is
  "ctrl+?", and "shift+/" in `keys` names no key. Alt never changes the name: a press is named by its key
  and modifiers, not by what Option or AltGr makes it type, so Option and `/` is "alt+/"
  though it types `÷`, and Option, Shift and `/` is "alt+?". When the platform gives the key
  unshifted and the typed character says nothing (none, Alt is held, or the key itself with
  Ctrl or Meta), the name uses the character Shift types on that key on the US layout; a
  key the platform gives as `?` with Shift held is "ctrl+?" with Ctrl, and a chord on a key
  that layout does not know keeps `shift`, so Ctrl, Shift and `/` is never "ctrl+/". A key
  that runs nothing draws nothing again. Common spellings are read too ("Esc", "cmd+Enter", "ArrowUp"). With `keys` only
  the keys it lists run `onKey`; without it every key does except one that may type a
  character: no modifier, Shift, Alt (Option), or Ctrl and Alt (AltGr on Windows). A key that
  may type never runs it while a field has the focus (a text, number, tags or code field, or
  a combobox), listed or not, so typing in a field stays typing, with Option and AltGr too.
  A focused button, checkbox or select takes no typing, so `?` there still runs `onKey`. The key still goes on to the control. A press on the view's background gives the view the focus.
- `onHover` on `Card`, `Row`, `Col` and `Button`: `event` is true when the pointer comes
  over it and false when it leaves. The pointer passing over is no press, so `onHover`
  follows the `onLoad` rule: `call` and `open` need a `confirm` before them (the validator
  says `bad-action`, the runtime refuses them).
- `onFocus` and `onBlur` on `TextField`, `TextArea` and `NumberInput`, with the field's value
  as `event`. A disabled field runs neither.
- Only text in `keys` names a key: `keys={[1]}` runs on no key, and the validator reports it.
  A list from a formula is not checked: its entries that name no key run on no key.
- A disabled `Button` runs no `onHover`, as a disabled field runs no `onFocus`.
- The validator reports a written key no press is named, such as "alt+÷" (with a hint to
  write the key, "alt+/") or "shift+/", also as one text, `keys={"shift+/"}`. A list from a
  formula is read up to its 32nd entry.
- The validator reports a written key that names no key, a list of more than 32 keys
  (`bad-value`) and `keys` with no `onKey` beside it (`missing-prop`, a warning).
- `ColorPicker`: an empty `colors` list, `colors={[]}`, is reported (`bad-value`): it offers
  nothing to pick. A name that is no palette color is reported once, as before.
- New tests pin a `CodeInput` bound to a number (it is read as its digits, so it has no
  leading zeros), a bound code with a letter in the UI, and day-and-time stamps written with
  a space.

Deviations:
- On Linux the platform reports AltGr with no Alt and gives the character AltGr types as the
  key, so AltGr and `8` on a German layout is "[" there and "ctrl+alt+8" elsewhere.
- `onKey` is on the root only, and it cannot stop a key from reaching the control. There are
  no key events on single controls, and no double click.
- `onHover` is on the four components above only.
- Ctrl and Alt with a character is taken for AltGr, so in a field it is the field's: on
  Linux, where it is no AltGr, such a chord runs `onKey` only out of a field.

## 2026-12-08 · Tests for the built surface, line ends, rule checks

Closes gaps before the first integration: features that were built but that no test named,
and a few small fixes those tests found.

- Markup: CR LF and a lone CR read as LF in kept text, literal bodies and quoted values; a
  byte-order mark at byte 0 is skipped. Every corpus view reads the same with CR LF and a
  mark, also when it streams in; NUL bytes and 256 KB of `<` parse.
- Rules 5 and 6 are tests in `xtask/tests`: only `crates/ui` names the library, only
  `style.rs` reads the theme or names icons, no renderer file holds a raw color or size,
  and no corpus view a bracketed class or a hex color. Three raw sizes found by them moved
  into `style.rs` (`key_cap_width`, `skeleton_line`, `slider_value_width`).
- Playground: `diagnostic_lines` (a count, then at most 40 `line:col code message` lines,
  no position for a diagnostic without a span) and `replay_chunks` (whole characters) are
  public functions with tests; the examples, the replay and the small window are tested.
- New tests: every class utility, token list and height word (catalog and renderer); the
  props of every control, the layout props; the schema and the guide; icons and the square
  for an unknown name; `percent` and `date` table cells; `onChange` on `TextField`,
  `TextArea` and `Slider`; props no corpus view uses draw clean.

Deviations:
- The generated guide, schema and icon list stay in `target/generated`: each is over the
  20 KB file limit, so the catalog spec now says so instead of promising files in `docs/`.
- Not built: class hints that name the nearest utility, `Grid cols` outside 1 to 6 as a
  `bad-value`, a dotted `Column key`, playground arguments.
