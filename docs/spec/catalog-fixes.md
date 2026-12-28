# Catalog: fixes and content rules

Part of the [catalog](catalog.md) spec.

## Fixes

A diagnostic may carry `fixes`: edits that repair it, each a byte `span` of the source and the
text to `replace` it with (`views_ir::Fix`), written as `"fixes": [{"span": {"start", "end"},
"replace"}]`. A fix is offered only where the repair is certain, so it is safe to apply unread:

- `unknown-component` with one near tag: the tag renamed in the opening tag and, when it has
  one, in the closing tag (two fixes, one repair).
- `unknown-prop` with one near prop: the name, where the opening tag writes it once.
- `bad-value` of a literal option, tone, palette color or icon with one near value: the value
  between its quotes.
- `unknown-function`, and `bad-action` for a name that is not an action, with one near name:
  the name before its `(`, where the formula writes it once.
- `bare-text`: the text wrapped in `<Text>...</Text>`.

Anything less certain keeps only its hint: no near name or more than one, a prop written twice,
a required prop (its value is not known). `check(src)` and `validate_artifact` give fixes, and
`with_fixes(src, doc, diagnostics)` adds them to diagnostics from `validate`. The fixes of one
report never overlap, so `views_ir::apply_fixes(src, fixes)` applies them all from the end of
the source backwards. `Fix::as_edit(src)` turns one into a find-and-replace `Edit` for
`Artifact::apply_edits`: the text under the span, widened a character at a time until it occurs
once in the source, and the replacement with the same context.

## Repairs

`repair(src)` makes the safe repairs to a source that has fully arrived and gives the new
source with one `repaired` diagnostic (severity info) for each repair, in order, so a model
learns what it got wrong. Each step reads the source the step before left, so two repairs never
conflict, and repairing twice changes nothing more. The steps:

1. The view is taken out of the prose or fence around it, when the source holds exactly one
   view (see [mixed output](mixed-output.md)).
2. A tag written as a well-known alias (`ALIASES`: `VStack` for `Col`, `P` for `Text`,
   `Img` for `Image` and so on) is renamed, in both tags, when no component has that name.
3. The certain fixes above are applied, except a near value for a `bad-value`: a value is
   never guessed.
4. A prop no component has and no name is near is removed, unless it starts with `on`:
   dropping a misspelt event would hide that nothing runs.
5. A tag or formula cut off at the end is dropped, and the tags still open are closed.

Anything else stays as it is and keeps its error. Repairs are for a finished source; while a
view streams the parser already closes what is open and holds back what is cut off.

## Content rules

Each says what a screen reader would read without the fix. The first is an error; the others
are warnings, so the view is still drawn:

- `icon-button-without-label`: a `Button` with an `icon`, no `label` and no text or formula
  inside it, not inside a `Tooltip` (whose text names it).
- `heading-skip`: a heading more than one level below the heading before it, in document order
  through `If` and `For`. A level from a formula is not known, so the next heading is not
  compared with it; the first heading may have any level.
- `secret-in-shared`: a `TextField type="password"` bound to `shared` state, which everyone who
  shares the view sees.
- `field-without-label`: a form field that takes a `label` and has none, not inside a
  `Tooltip`. Many views name a field by its placeholder alone, so `check` and `validate` leave
  this one out; `content_rules(&Doc)` gives all four, for a host that wants every field
  labelled.
