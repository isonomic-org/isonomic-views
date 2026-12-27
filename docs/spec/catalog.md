# Catalog, schema, guide and validator (views-catalog)

## Catalog 0.1

A static registry: tag → category, description, typed props (required, literal-only), events
(props of type `Action`), accessibility role, children policy, required parent and an example.
Every element also accepts `class` and `key`. A view declares `<View version="0.1">`.

Components: layout (View, Row, Col, Grid, Card, Tabs + Tab, Accordion + Section, Divider,
Spacer, ScrollArea + Sticky, Stack, Dialog, Popover); text (Heading, Text, Markdown, Code, Badge, Kbd, Strong, Em, Underline,
Strike, Mono, Link); input (Form, Field, Button,
TextField, TextArea, NumberInput, Checkbox, Switch, Slider, Select, SegmentedControl,
RadioGroup, Rating, Combobox, DatePicker, TimePicker, MonthPicker, TagInput); display (Stat (a dash for null, a number delta with an arrow, a sparkline inside), Table, Column, List, Progress (moves while null), ProgressRing, Chart (bar, line, area, pie, donut, scatter, sparkline; one series or several, stacked, legend; value and x formats; series colors), Icon, Avatar,
Image, Callout, Tooltip, Skeleton, Spinner, Slot); drawing (Drawing with Rect, Circle, Line, Path, Caption and Group; Diagram with Node and Edge; Math); control (If, Else, For, Timer). `Tab` and `Section` are child tags of
Tabs and Accordion. `Slot` marks a place whose content the
host draws (see [runtime.md](runtime.md) and [renderer.md](renderer.md)); its `name` is literal
and never a URL. A video, audio, a map or an embedded page is a `Slot` too. `Image` and `Slot`
take `ratio` or `height`; with both, `height` is `ignored-prop`.

`Else` shows its children when the `If` right before it among its siblings is hidden. With a
`when` it is an else-if: it shows when its own condition holds and nothing earlier in the chain
showed, and a further `Else` may follow it. Text between the branches does not break the chain;
any other element does. An `Else` that does not follow an `If` or an `Else when=...` is an
`else-without-if` error and draws nothing.

`Dialog` shows its children in a modal dialog over the window while its required `bind` (a
true/false state path) is true, and takes no room in the view. It has a `title`, a
`description`, a `size` (sm, md, lg), `dismissible` (default true) and `onClose`. A `Dialog`
inside another `Dialog`, at any depth, is `misplaced`. A `DialogFooter` directly in a `Dialog`
holds content (most often its buttons) that stays at the bottom of the dialog while the rest
scrolls; anywhere else it is `misplaced`.

`View` takes `onLoad`, run once when the view is first shown; a `call` or an `open` in it
with no `confirm` before it is a `bad-action`, because the runtime refuses both there.
`TextField`, `TextArea`, `NumberInput`, `Select`, `Combobox`, `DatePicker`, `TimePicker`,
`MonthPicker` and `TagInput` take `description` (help
under the field), `required` (a mark after the label, checked by a `Form`) and `error` (text
shown in place of the help while it is not empty or null). `Slider` takes `description` only.
A view decides when a field is wrong with a formula in `error`. `SegmentedControl`,
`RadioGroup` and `Rating` take `label`, `description`, `required` and `error` too; `Checkbox`
and `Switch` take `description`, `required` (it must be on) and `error` (their label stands
beside the box, and the mark after it). `TextField` and `TextArea` take `minLength` and
`maxLength`, in characters, and `pattern`, a name from a fixed list (`digits`, `letters`,
`alphanumeric`, `slug`, `phone`; anything else is a `bad-value`). Every field that takes
`error` takes `messages`, a record of its own words for a rule by the prop that sets it. A
`Form` checks these rules; outside one they check nothing. `Field` puts a `label`, a
`description`, a `required` mark and an `error` around any children (a row of controls that
make one value); its label names the group, and inside a `Form` its error stops a submit.

`RadioGroup` stores one value from `options` (texts, or records `{label, value,
description}`; the description is a line of help under that radio) and lays them out by
`direction` (vertical by default, or horizontal). `Rating` stores a whole number from 0 to
`max` (1 to 10, default 5). `TextField` takes `type`: `text` (default), `password` (hidden,
with a button that shows it), `email` (an address, for autofill and assistive technology; a
`Form` checks its shape, and so does `isEmail()`), `url` (a web address), `tel` (a phone
number) or `search` (a leading icon, and a clear button while there is text; Escape clears
too). `url` and `tel` tell the platform and assistive technology what the field holds; a
view that needs their shape checked says so in `error`.

`Select` takes `multiple`: the bound value is then the list of the chosen values, in the
order they were chosen, and `event` in `onChange` is that list. `Combobox` is a select whose
dropdown has a search box that narrows `options` (texts, or records `{label, value}`) as the
reader types; it stores one value, or a list with `multiple`, and `empty` is the text its
list shows when no option matches. An empty list counts as nothing for `required`.

`DatePicker` stores a date. With `range` it stores the record `{start, end}` of a first and
a last day, or null while none is picked. `min` and `max` are the earliest and the latest
day it takes. With `time` it stores a day and a time of day as text (`"2027-03-14T09:30"`),
`hours` is `24` (default) or `12`, and `min` and `max` may carry a time; `time` beside
`range` is a warning, because a range picks days only. `TimePicker` stores a time of day
as text on the 24-hour clock (`"09:30"`); `step` (1 to 30) lists every so many minutes,
`hours` is `24` (default) or `12`, and `min` and `max` are times on either clock
(`"09:00"`, `"9am"`, `"5:30 PM"`). `MonthPicker` stores a month as text (`"2027-03"`);
its `min` and `max` are months, or dates in one. `TagInput` stores a list of texts the
reader types, without blanks or repeats, `max` of them at most.

A limit written as a constant is checked (`bad-value`): `min` and `max` on a `TimePicker`
must read as a time of day and on a `MonthPicker` as a month or a date, and `max` on a
`TagInput` is a whole number, 0 or more. A computed limit is read when the field is
checked: one that reads as nothing is no limit, and for the most tags a part is dropped
(2.5 is 2) and a negative number is no limit.

A `Timer` period written as a constant (`every={0}`, `every="0.05"`, `every={"soon"}`) that
is no number, 0 or below, is a `bad-value` warning that the timer never runs; one below 0.1
is a `bad-value` warning that it runs every 0.1 seconds. A period read from state is checked
when the timer starts.

`Form` groups fields in a column and takes `onSubmit` (the fields' values are `event`),
`onReset` and `resetShared`. `Button` takes `type`
(button, submit, reset). A submit or reset button outside a `Form` is `misplaced` (a
warning), and so is a `Form` inside a `Form` (an error). A `Dialog`, `Popover` or `Menu`
ends the form around it: a submit button in one is outside, and a `Form` in one is its own.
What a submit checks is in
[runtime.md](runtime.md).

`TextField`, `TextArea` and `NumberInput` take `onSubmit` (Enter; Ctrl+Enter or Cmd+Enter
in a `TextArea`), with the value as `event`, and `onFocus` and `onBlur`, also with the value.

`View` takes `onKey` and `keys`, a list of keys such as `["ctrl+k", "escape", "?"]`. A written
key that names no key (also `shift` with a character that is no letter, such as "shift+/",
where the character it types, "?", is written, and `alt` with a character only Option types,
such as "alt+÷", where the key, "alt+/", is written), an entry that is no text, or more than
32 keys, is a `bad-value`; `keys` without `onKey` is a `missing-prop` warning. One text in
braces, `keys={"?"}`, is checked as a list of one. Only a list or a text written out is
checked; one from a formula is not, and only its first 32 entries are read.
With Ctrl, a shifted character is still written as it types: "ctrl+?". `Card`, `Row`, `Col`
and `Button` take `onHover`; like `onLoad`, a `call` or an `open` in it with no `confirm`
before it is a `bad-action`. A `ColorPicker` whose `colors` are written as an empty list is a
`bad-value`.

`Timer` (control) draws nothing and runs `onTick` every `every` seconds while it is shown;
`running` pauses it and `repeat` false runs it a single time. A `call` or an `open` in `onTick` with
no `confirm` before it is a `bad-action`.

`Menu` is a button (`label`, `icon`, `variant`, `size`, `disabled`, `align`) that opens a
menu. Its children are `MenuItem` (`label`, `icon`, `tone` default or danger, `checked`,
`disabled`, `shortcut`, `onClick`), `MenuRadio`, `Divider` and `Menu`, directly or inside `If`,
`Else` and `For`; anything else is an `invalid-child`, and a `MenuItem` or `MenuRadio` anywhere
else is `misplaced`. A `Menu` inside a menu is a submenu: a row with its `label` (and `icon`)
that opens its own items. A submenu stands at most three menus deep (`MAX_MENU_DEPTH`); a fourth
level is an `invalid-child`. `shortcut` is a key hint written as `onKey` keys are (`ctrl+s`,
`meta+shift+z`); one that names no key is a `bad-value`. It is a hint only: the key is bound
with `onKey`. `MenuRadio` (`bind`, `options`, `disabled`, `onChange`) is one item per option,
the bound one checked; choosing one writes its value and runs `onChange` when the value
changed. `ContextMenu` holds content and a menu: its `MenuItem`, `MenuRadio`, `Menu` and
`Divider` children (directly, or inside `If`, `Else` and `For`) are the menu, every other child is
the content, and the menu opens on a right press on the content. It counts as one menu level. `Popover` is the same button
opening a panel of any content, with a `width` (sm, md, lg) and an optional `bind` (a
true/false state path) to open and close it from actions. A `Popover` or a `Dialog` inside
a `Popover` is `misplaced`.

Inline tags: `Strong`, `Em`, `Underline`, `Strike`, `Mono` and `Link` style part of a sentence.
The children policy `Inline` (Text, Heading and the inline tags themselves) takes text,
`{expressions}` and inline tags; any other element inside is `invalid-child`. A style tag
directly inside a container is `misplaced` with a hint to wrap it in `<Text>`; `Link` also
stands alone. A `Link` inside another `Link`, at any depth, is `invalid-child`. A `Link` whose
words read as a web address naming another site than its literal `to` opens is a `bad-value`
warning (`docs.example.test` opening `https://elsewhere.test`). The list of
inline tags is the runtime's (`INLINE_TAGS`), so the two cannot drift; the schema has it as
`$defs/inline`.

Inline tags beyond `Text`: `Callout` and `List` take `Inline` children too. A `List` with
children draws them as each item's text in place of the record's `title`, with `item` and
`index` in scope there (and not in the List's own props); a record's description, badge and
icon still show, and a `key` on the List names the List, not its items. A `For` without
`key` over a list worked out by an expression (not a stored path or a literal list) whose rows
hold an input with no `bind` (not a `Button`, `Menu` or `Form`), `Tabs`, `Accordion` or `Dialog` is an `unkeyed-list` warning: its rows keep
their state by place, so a sort or filter would hand it to another row. A table `Column`
whose children are all text, `{expressions}` and inline tags is one paragraph per cell; a
`Column` that mixes them with components reports the inline tags `misplaced`. `Card` takes a
`Title` child (`Inline`) and `Stat` a `Label` child, each only directly inside its component
and one each (a second is `invalid-child`); with one, the plain `title` or `label` prop is
`ignored-prop`, and a `Stat` needs one of the two (`missing-prop`, so `label` is no longer
required in the schema). The children policy `Styled` (`Badge`, `Button`, `Label`) takes the
style tags (`STYLE_TAGS`: all but `Link`, `$defs/styled` in the schema); a `Link` inside one,
directly or inside a style tag, is `invalid-child`. The schema cannot say that a style tag
inside a `Badge` takes no `Link`, so only the validator reports it. A prop is always plain
text: markup in a value is shown as written.

`Image` shows a picture the host provides by name (`asset`, a literal or an expression) with a
required `alt`, a `fit` (cover, contain, fill), a box from `ratio` (a fixed list) or `height`
(a height token), `rounded` and a `caption`. An asset name that is a URL, a data URL or a path
is `url-not-allowed` (`views_runtime::is_location`). `Avatar` takes the same `asset`.

A `Heading` takes `level`, 1 (largest) to 4, and is level 2 without one. A constant that is
not one of the four is `bad-value`; a computed one is drawn at the nearest level, a fraction
at the level below and no number at 2 (`views_catalog::heading_level`). The schema allows only
the four as a literal.

`Text` and `Heading` take `lines`, a whole number from 1 to 10 (`views_catalog::clamp_lines`):
the text is cut after that many lines. A constant outside the range is `bad-value`. A
`Skeleton` draws 1 to 12 lines, the nearest of those for a number outside, and is not checked
against the text range. `Text`
also takes `expandable`, with `more` and `less` for the words of the link that opens and closes
cut text.

## Tokens

Tones (`neutral info success warning danger accent`), a named palette, spacing steps
(0 1 2 3 4 5 6 8 10 12 × 4 px), size steps for width and height, height words
(`xs sm md lg xl`), and the icon list. The class subset covers layout, spacing and whether
text can be selected (`select-none`, `select-text`) or is cut after some lines
(`line-clamp-N`, 1 to 6), plus `min-h-N` and `max-h-N` (size steps), `aspect-W/H` (the
ratios `Image ratio` takes), `row-span-N` and `place-*` (where a child of a `Stack` sits:
`top-start` to `bottom-end`, or `center`). Any class may carry a breakpoint prefix, `sm:`,
`md:` or `lg:` (`BREAKPOINTS`: 480, 720 and 1024 px); it holds when the pane is at least
that wide and wins over the bare class. `Grid cols` also takes a record by breakpoint
(`{ base: 1, md: 2 }`, read with `at_width`), `Grid min` a size step and `Grid tracks`
one to six shares from `1fr` to `6fr` (a `bad-value` otherwise); a constant `Grid cols`
outside 1 to 6, or a fraction, is a `bad-value` warning. A `Sticky` must be the
first child of a `ScrollArea` (`invalid-child`). Anything else, including bracketed
arbitrary values, other prefixes and numbers written with a sign or a leading zero
(`gap-+3`, `p-03`), is a `bad-class` error.

Icons: `icons()` is the component library's icon set (2,380 names, kept one per line in
`src/icons/*.txt`), without brand and product marks and without icons whose drawing does not
match their name. `is_icon` checks a name. The authoring guide lists `COMMON_ICONS` (151 names)
and says the rest are accepted; a wrong name is an error whose hint carries up to four near
names from `suggest_icons` (the closest spelling, then names sharing a word, so `trash-2` finds
`trash-can`). The JSON Schema holds the list once, as `$defs/icon`.

## Generated artifacts

- `json_schema()`: JSON Schema (2020-12) for the tree form of a view, one definition per
  component. Literal props are typed; expressions are `{"$expr": "..."}`. The props every element
  accepts are defined once (`$defs/class`, `$defs/key`) and referred to from each component.
- `authoring_guide(examples)`: plain text for a model: rules, every component and prop,
  functions, actions, class utilities, tokens, limits, the diagnostic codes with their
  meanings, and examples from the corpus.

- `authoring_guide_short()`: the short form for a model with little room: the same rules,
  and every component with its props as `name:type` (`*` required, `=` literal only), every
  function and action signature, class pattern, token, the icon count, the limits and the
  diagnostic codes, without descriptions, the icon list or examples. It stays under
  `SHORT_GUIDE_BUDGET` (24 KB) and the long form with the corpus examples under `GUIDE_BUDGET`
  (96 KB); a test of the xtask crate holds both.

`cargo xtask guide` writes the long and short guides, the schema and the icon list to
`target/generated`. They are not committed (each is over the 20 KB file limit);
`docs/generated.sha256` is, with the SHA-256 of each in the format `sha256sum -c` reads, and
the guide task rewrites it. `cargo xtask guide --check` and a test of the xtask crate fail
when it is stale, and under CI `cargo xtask guide` is one of the required checks: it writes
the files for the run and fails when the committed digests do not match, so a change to the
catalog or the corpus that forgets the guide task fails the required checks. The schema is
written with its keys in order. Other tests check that the files are complete and the same
on every run.

## Validator

`validate(&Doc)` and `check(src) -> Report { ok, catalog, diagnostics }`. Each diagnostic has
`code`, `severity`, `message`, `span`, `node` and an optional `hint`, and serializes to JSON.
Codes include `root-not-view`, `missing-version`, `unknown-component`, `misplaced`,
`invalid-child`, `bare-text`, `missing-prop`, `unknown-prop`, `bad-value`, `bad-class`,
`literal-required`, `url-not-allowed`, `expr-syntax`, `unknown-name`, `unknown-function`,
`bad-bind`, `bad-action`, and the parser's and limits' codes; the full list with meanings is
`views_ir::CODES` (see the node map page). Hints suggest the nearest valid name. Where the
repair is certain a diagnostic also carries `fixes`, and content rules warn of a button or
field with no name, a heading that skips a level and a password in shared state: see
[catalog-fixes.md](catalog-fixes.md). `validate_artifact` runs once per version of the
artifact in the pane, which keeps the report until the source changes.

`bind` must name a field of `local` or `shared`, or a loop item that stands for a stored row:
the item of a `For` (or the row of a `Table`) whose list is a path through `local`, `shared`
or such an item. Anything else is `bad-bind`: `data` and `request`, a whole scope, a formula,
the index of a loop and the item of a computed list (`filter(...)`, a literal list), whose
writes the runtime refuses. A loop whose `as` or `index` is `local`, `shared`, `data`,
`request` or `event` is `shadowed-name` (a warning): inside the loop the name is the loop
variable, for reads and writes alike. So is a lambda parameter named like one: inside the
lambda the name is the parameter.

`validate` is for a map that may still be streaming. A catalog diagnostic on a node of the
open path waits until that node is complete: the open path is the root if it is not complete,
then its last child if that is not complete, and so on, the nodes the end of the source is
still inside. So a half-written attribute, text or child does not flash an error, and the
root's own diagnostics (`missing-version`, `root-not-view`) wait while the root is open. An
element closed by an ancestor's closing tag (`<Frob>x</Col>`) is not complete but not on the
path either, and is reported. The parser's and the limits' diagnostics are always given. No
prefix of a corpus view raises a catalog diagnostic. `check(src)` and
`validate_complete(&Doc)` treat the source as finished and hold nothing back;
`validate_artifact(&Artifact)` is `validate` while `Artifact::is_streaming` (the last change
was an append) and `validate_complete` after `create`, `replace_source` or `apply_edits`. The
viewer pane uses it. All of them return lists capped by `views_ir::cap`: one mistake in 500
siblings is one diagnostic ending `(and 499 more like it)`.

An event prop is a list of actions (`validate/actions.rs`): each must be a known action with
the right number of arguments and, where it writes, a `local.*` or `shared.*` path
(`bad-action`). A constant tone of `notify` or `confirm` outside `info success warning danger`
is `bad-value`; a `confirm` that nothing follows is a warning.

A `Number` prop written as a literal is a finite number: `max="NaN"`, `"inf"`, `"infinity"`
and `"1e400"` are `bad-value` ("'NaN' is not a number"), and the renderer reads such text as
no value.

The root is one `View` (`root-not-view`); a second root is `extra-root`, content outside it
`outside-root`, and a `View` inside another `nested-view`. A name of one or two letters gets
no nearest-name hint, unless it differs from a valid name only in case (`size="LG"` hints
`lg`).
