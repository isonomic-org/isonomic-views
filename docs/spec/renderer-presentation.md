# Renderer: direction, text scale and motion

How the host presents every view, beyond light and dark: the reading direction, the text
scale and whether motion is reduced. Each is one setting for the whole app, like
`set_appearance`, and takes effect on the next frame of every window. They live in
`style/presentation.rs`, next to the theme they read.

## Direction

`set_direction(Direction::Rtl, cx)` lays every view out right to left, and every component of
the library with it (the library keeps one direction for the app). `direction(cx)` reads it;
`Direction::of_locale("ar-EG")` gives the direction of a language tag, so a host that follows
its own language setting passes that.

A view sets the direction of a part with `dir="rtl"` or `dir="ltr"` on `View`, `Row`, `Col` or
`Card`; it holds for everything inside, until a part inside says otherwise. Right to left:

- a `Row` lays its children out from the right, so the first child stands at the right edge;
  `justify` keeps its meaning along the line (`start` is the right);
- a `Col`'s `align="start"` is the right edge and `align="end"` the left;
- text is aligned to the right; a `text-left`, `text-center` or `text-right` class still wins.
  Text of either direction inside is shaped and wrapped by the library in reading order, so
  left-to-right code in a right-to-left paragraph reads correctly;
- an icon that points along the line, an arrow, chevron or caret named with `left` or `right`,
  points the other way (`style::mirrored`), as do the back and forward buttons of the pickers
  and the mark of a submenu. Icons that point up or down, and every other icon, stay;
- charts, sparklines and code keep their direction, as numbers and time read left to right.

A part that says `dir="ltr"` inside a right-to-left one is aligned to the left again. Grids
fill their cells left to right in either direction, and a table keeps its column order.
Arrow keys follow the direction only where an item is moved with Alt and an arrow in a
`Row` list; the arrow keys of tabs, tables, sliders, the tree and the pickers' grids keep
their left-to-right meaning.

## The host's context

A pane follows `Host::context()` ([locale.md](locale.md)): after each tick it sets the light or
dark look, the text scale and reduced motion the context asks for, once per change and after
the frame, so the change shows in the next one; a field the context leaves open keeps what the
app set. Each frame the pane tells the runtime how it shows the view (`Runtime::shown_as`), for
the `host` scope, and draws its own words and the cells and values it formats in the reader's
locale. What the pane draws as it renders reads its own words and locale; what is written
later, a chart's axis and tooltip as the canvas paints, the note a copy shows after a press
and the content of a dialog the window draws after every pane, keeps the pane's own, so two panes of one window with hosts of different languages each draw in
their own. A picker one of them opened draws in the language of the pane drawn last.

## Text scale

`set_text_scale(2.0, cx)` shows every view at 200 percent: the scale multiplies every size
token, the spacing scale (`step`, `size`, so gaps, padding and the `w-N` and `h-N` classes)
and the base text size, which every text size is relative to. The scale is held to
`TEXT_SCALES` (50 to 300 percent); a scale that is not a number is 1. `text_scale(cx)` reads
it. Layouts reflow at the new size rather than clip: rows wrap and columns grow, and a fixed
ratio box keeps its ratio. The library's controls size themselves from the base text size,
so a button keeps a target that grows with its label.

## Reduced motion

`set_reduce_motion(true, cx)` stops motion in every view whatever the system says, and
`set_reduce_motion(false, cx)` allows it; `follow_system_motion` follows the system again and
`reduce_motion(cx)` reads it. With motion reduced, transitions end at once, spinners and
shimmers stand still and nothing fades in. The setting is read every frame, so a change holds
from the next frame, also for a transition that is running. Offscreen shots and tests draw with
motion reduced, so they catch no frame half way.

## Transitions

The items of a `For` fade in when they appear, over the theme's fast motion token
(`style::enter_time`, nothing while motion is reduced). Views write no durations or curves.
Only the opacity moves, so a fade never moves the layout or holds up input, and a list of
hundreds of items fades in at once, not one after another. Items in a `Row` or a `Stack` do
not fade: their box would take part in the row's layout. A node that leaves is gone at once.
Sliders, switches and tabs move with the library's own motion tokens.

## Reordering

A `For` with `reorder` draws each item in a box the reader can drag and drop on another item
to move it there; a line on the item shows where it will go, above it when the dragged item
comes from below and under it when it comes from above. The cursor is a grabbing hand. While
an item has the focus (Tab reaches each), alt and the up or down arrow moves it one place (left
or right in a row, in reading order). Each item is named for assistive technology by its text
and its place, "Milk, 2 of 5".

The new order is written through `each`, which must name `local` or `shared` state; then
`onReorder` runs with `event` set to `{item, from, to}`. The item is found by its value in
the list as it is when it is dropped, so a list that changed during the drag moves the right
item, or none if it is gone; a drop on its own place, or from another list, moves nothing.
When `each` names no state nothing moves and a `bad-bind` warning says why. Give the `For` a
`key` so an item keeps its focus and state as it moves.
