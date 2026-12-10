# Renderer: rows, columns and containers

Part of the [renderer](renderer.md) spec.

## Rows and columns

A `Row` lays its children out left to right with a gap of 8 px. With `wrap`, children that do
not fit move to a new line; lines stack downward with the same gap between them as between
children, each starts at the row's left edge, and the reading order stays the document order.
Without `wrap` the children stay on one line.

A `Col` stacks its children with the same gap. `justify` (`start`, `center`, `end`,
`between`) distributes them down the column; it shows only when the column is taller than its
content, as with a height class (`h-64`) or inside a stretched grid cell.

Fields (text, number, select, date and time pickers, tags, sliders, radio groups) fill the
width of a column and share the width of a row equally, so a field beside a button takes what
the button leaves; a field with a width class (`w-64`) keeps that width in a row too. Buttons,
links, the openers of a `Menu` and a `Popover`, and toggles (`Checkbox`, `Switch`,
`SegmentedControl`, `Rating`, `ColorPicker`, `CodeInput`) keep their natural size: in a
container that stacks its children (`View`, `Col`, `Card`, `Tab`, `Section`, `Form`, `Sticky`,
`ScrollArea`, `Dialog` and a `Popover`'s body) they stand at the start. The container is the
one that draws the control's box, past `If`, `Else` and `For`, which draw nothing of their
own. A `Col` with `align` places them as it says (`stretch` makes them as wide as the column),
and so does an `items-*` class on a `View`, `Col`, `Card`, `Form` or `Sticky`; in the other
containers they stay at the start. A width class on a button, link or toggle (`w-full`,
`w-32`) wins over the natural size; the openers of a `Menu` and a `Popover` do not read a width
class. A `Grid` cell stretches what it holds to the cell's width.

A `Divider vertical` inside a `Row` is a one-pixel line as tall as the row, with the row's gap
on each side, also in a row with `align="center"` and in a row that wraps.

## Grid columns

`Grid cols` is the number of equal columns, 1 to 6 (default 2). The renderer keeps any other
number to that range, cutting a fraction to whole columns. A constant out of range (`cols={0}`,
`{7}`, `{-1}`, `{2.5}`, `cols="9"`) is a `bad-value` warning from the validator; a `cols` that
reads state or picks by width is kept to the range when it is drawn.

`Grid min` (a size step, × 4 px) fits columns to a least width: the grid measures its own
width and shows as many equal columns as fit at that width or wider, with the 12 px gap
between them, at least one and at most `cols` (6 when `cols` is not given). The grid draws
again when its width changes.

A cell takes more columns with `col-span-N` and more rows with `row-span-N` (N from 1 to 6);
later cells flow around it in reading order.

`Grid tracks` gives unequal columns from a fixed vocabulary: one word per column, 1 to 6
words, each a share from `1fr` to `6fr` (`"1fr 2fr"`, `"2fr 1fr"`, `"1fr 1fr 2fr"`). After
the gaps, each column of a row takes its share of the width; cells fill the rows in order,
one per track. There are no pixel values or `auto` tracks. With `tracks`, `cols`, `min` and a
span class on a cell have no effect and are an `ignored-prop` warning. Any other word is a
`bad-value`, and the grid then draws from `cols` and `min` with nothing ignored.

## Heights and ratio

`min-h-N` and `max-h-N` take a size step (× 4 px). A container with `max-h-N` (`Row`, `Col`,
`Card`, a `Grid` without `tracks`, `ScrollArea`) is as tall as its content up to the cap, and then its
content scrolls with the wheel inside it. A `ScrollArea` with `max-h-N` and no `height` does
the same. In a parent that lays out as a column, a capped box does not shrink below its
height, so one inside another capped box keeps its height, and a wheel turn past its end
moves the outer one. In a `Row` or a `Stack`, a capped box shrinks in width like any other
box, so capped boxes side by side share the row. On other elements `max-h-N` cuts what
passes the cap. `aspect-W/H` takes one of the ratios `Image ratio` takes and sets the height
from the width.

## Stack

A `Stack` draws its children over each other. The first child sets the height, and the
width when it has a `w-N` class (else the stack is as wide as its container). Each later
child sits over it where its `place-*` class says: `top-start`, `top-center`, `top-end`,
`center-start`, `center`, `center-end`, `bottom-start`, `bottom-center` or `bottom-end`
(default `top-start`), such as a
badge on a corner or text over an image. Later children are drawn above earlier ones, and
only a child's own box takes the pointer: where children overlap the topmost takes a press,
and a press beside a placed child reaches what is under it.

## Tabs

A press on a tab shows its panel. When the selection changes, the bound value is written
first, then `onChange` runs with the new tab's value as `event`. A press on the tab already
selected (the one whose value is bound, or the one shown when the value is not bound) changes
nothing and runs nothing; a write to the bound path by an action runs nothing either.

## Accordion

A press on a section's header opens or closes its section; without `multiple`, opening one
closes the others. The title of each header takes the keyboard focus in reading order (Tab),
and Enter or Space on it does what a press does. The header reports to assistive technology
whether its section is open, and is named by the section's `title`.

The sections marked `open` are open on every frame until the reader opens or closes one, so a
section that streams in after the first frame opens too. From then on the open sections are
renderer state per accordion instance, kept by section: an edit elsewhere, or a section added
or removed before an open one, leaves the same section open.

## The view's title

`View title` names the view; it is not drawn inside it. `ViewPane::title` gives it to the host
(trimmed; `None` when there is none or it is blank), to name a tab, a window or an entry in a
list; a title written as a formula follows the state. The view's root is a group whose
accessible name is the title. A view that wants a visible title still needs a `Heading`.
