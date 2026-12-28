# Renderer: text

Part of the renderer spec ([renderer.md](renderer.md)): odd text, Markdown and how it streams,
code blocks, lists, `Kbd`, `Badge`, selecting text, clamped text and text with inline tags.

## Empty text

A `Text` or `Heading` with no text (no children, only spaces, only expressions that give
nothing) draws nothing and takes no line and no gap, so what follows sits where it would if
the node were absent. It keeps its node ID and shows when its text comes. Words around an
expression that gives nothing keep one space between them, as they do around an empty inline
tag. A word wider than its column breaks inside the column; emoji, combining marks and mixed
scripts on one line keep one line height and whole graphemes in selection and copy.

## Markdown while it streams

While a `Markdown` node is not complete (its closing tag has not come), its body is drawn
settled (`views_runtime::markdown::settle`). What the end of the text so far leaves open is
closed: a fence, `**`, `*`, `__`, `_`, `~~` and a code span. What cannot be shown yet is held
back: an opener with nothing after it, an image, a table row that is not a whole row yet, a
table with no separator row yet, a closing fence still being written, a trailing backslash. An
open link (`[words` or `[words](tar`) shows its words as plain text. Only the last block
(after the last blank line outside a fence) is touched, and only by closers or by holding back
its end, so no frame shows raw syntax and text above never moves. Settling a settled body
changes nothing; a complete body is drawn as written.

## What Markdown draws

`Markdown` draws headings, emphasis, lists, quotes, code blocks, links, tables (with their
column alignment) and pictures by asset name. HTML in a body is never read as markup, so no
element of it is drawn and no script in it runs. A block of HTML (one that starts a line, such
as `<div>` or `<pre>`, up to where HTML ends it) is shown whole as the text it is written as:
Markdown inside it stays as written, so a `#` line in it is no heading and a picture in it is
never asked for. A tag inside a sentence is shown as written too, and nothing in it (a
backtick, a dollar sign, an asterisk) pairs with the text around it. When a body's tags can't
be told apart from the text around them after a few readings, the whole body is shown as plain
text, as written. Every code block, fenced or indented, is drawn by the
renderer `Code` uses (below), named by the fence's language, with the same copy button.

## Code blocks

`Code` and the code blocks of a `Markdown` body are drawn by one renderer (`code_block.rs`)
with the library's code block. Its header names the language, or "Plain text" when there is
none, and holds two buttons: one switches between wrapping long lines and scrolling them
sideways inside the block ("Wrap long lines, on" or "off"), the other copies the code ("Copy
rust code"). The copy runs as the action `copy(text)` of a press would
(`Runtime::copy_pressed`): the host is asked, a refusal is the node's `action` warning, and only
an allowed copy reaches the clipboard. The code is colored by its language from the theme's
syntax colors; an unknown language is plain. `lineNumbers` numbers the lines, and the numbers
stay in place while lines scroll sideways; `wrap` starts with long lines wrapped. The reader's
wrap choice is kept with the block's element, so it stays while the code streams in. Tabs are
drawn as spaces to the next stop of four and copied as written. A press of either button is
the button's alone: an `Item` or other pressable part the block sits in does not take it. A
code block of a `Markdown` body keeps the reader's choices by its place among the body's code
blocks, so an edit above it does not move them to another block. A block longer than 500 lines
is folded to its first 200 lines behind a row that shows the rest, and once shown it scrolls
inside its own height. The block is a region named by its language ("rust code", or "Code").

## Lists

A `List` draws `items` (texts or records), or, when it has `Item` children, those items, each
holding its text and inline tags as one paragraph and then its blocks, such as a nested `List`.
`Item`s may also be made by `If`, `Else` and `For` inside the list
(`<List><For each={steps}><Item>{item}</Item></For></List>`), each drawn with its loop's
`item` in scope; with none to show, the list shows its `empty` text. `items` is then ignored
(`ignored-prop`), and anything written beside the `Item`s is not drawn (an `invalid-child`
warning); a list with neither is `missing-prop`. Bullets go •,
◦, ▪ and numbers 1., a., i. by how many lists a list is inside; a list nested deeper keeps the
third level's marker. `start` is the first number and `reversed` counts down from it (from the
count without `start`). Numbers sit right-aligned in a gutter as wide as the widest drawn
marker. An `Item`'s `icon` takes the bullet's place, or follows the number; `trailing` text and
a `badge` end its row; `onClick` makes the row's content a button, named by the item's text,
pressable by pointer and, once it has the focus, by Enter or Space, with a ring in the theme's
ring colour while it has the focus, at any depth. A press runs that item's actions only, not
those of an item it is nested in. A top-level list has a rule under each row; a nested one
does not. For assistive technology a list is a list and each row a list item with its position
and the list's size; a nested list is inside its item. Items past the list limit are cut with
a note; the rows shown keep the numbers and the size of the whole list, so a `reversed` list
counts down from its full length.

## Kbd

A `Kbd` reads its text as keystrokes separated by spaces, the keys of each separated by `-` or
`+`, with spaces around a separator ignored (`Ctrl + K` is `ctrl+k`). A `-` or `+` where a key
is expected is that key: `ctrl--` is control and minus, `-` alone is minus. Each key gets a
cap, and the keystrokes of a sequence stand a little apart. Modifiers and named keys show a
symbol (⌘ ⇧ ⌥ ⌃ ↵ ⌫ ⌦ ⇥ and the arrows; `esc`), a letter shows in capitals, and any other name
with a capital first letter. The shortcut is one element with the label role, named in words:
"Control Shift P", and a sequence as "Command K, Command S".

## Badge

In a row narrower than its text a `Badge` shrinks, keeps to
one line and ends in an ellipsis; it never draws past the row. `variant="outline"` draws it
with a border and no fill. `icon` leads the text; `dot` draws a dot in the tone's colour there
instead, for a status, whose text still names it. With `onRemove` it is a removable tag, a size
up, with a close button named "Remove" and its text that runs the actions with the text as
`event`; only that button takes a press.

## Selecting text

Text drawn from `Text`, `Heading`, inline paragraphs, `Stat`, `List`, `Card` titles,
`Callout` titles and text, and `Table` cells is a `Selectable` (`select.rs`): styled text that registers with the window's text
selection, which the library's window root draws and copies from. Each one registers from paint
and is numbered by where it paints, as the library's own text is, so one drag runs across blocks
and copy gives the text top to bottom with a line break between blocks. The selection colour is
the `selection` token. A drag over text gives the view the focus, so the copy shortcut reaches
the window. The pointer is a text cursor over selectable text and a hand over a link; a press
and release on a link follows it only when no text was selected on the way. `select-none` on any
element turns selection off for its subtree and `select-text` turns it back on. A double
click selects a word, a triple click the block, and a shift-click extends the selection (by
words after a double click), as the window's selection does for all text. Labels of
controls are not selectable. `Markdown` is the library's text view, selectable by default, and
takes its place in the same order; `select-none` leaves it out as it does other text; its links
and pictures go through the host ([renderer-host.md](renderer-host.md)). Links by keyboard,
copying table rows, select all and presses that keep the selection are in
[renderer-selection.md](renderer-selection.md). `Code` text is meant to be selectable like
other text, but it is not yet: the library's code block draws its lines outside the window's
selection and has no way to join it, so a drag passes over a `Code` and its code is copied with
its copy button. A code block in a `Markdown` body is selected and copied whole with the body.

## Clamped text

`lines={N}` on `Text` and `Heading`, and the `line-clamp-N` class on any element, cut the text
inside after N lines with an ellipsis (`clamp.rs`). The framework cuts by wrapped lines, so the
last line kept is as full as it is in the whole text and reaches the edge. A `lines` value that is not a whole
number from 1 to 10 is no clamp. With `expandable`, the text element reports after each paint
whether it was cut; when it was, a link under the text ("Show more", or `more`) shows all of
it, and then reads "Show less" (or `less`). Text that fits gets no link; the link comes and
goes as the pane is resized across the cut and as words stream in; a link inside the text past
the cut cannot be reached; each row of a `For` opens on its own. The open state is renderer state per instance,
like an open accordion section. Selecting and copying give the text as it is drawn.
The `truncate` class keeps the text of its subtree to one line, cut with an ellipsis; with
`lines` as well the text is cut after that one line, and opened with `expandable` it is still
one line.

## Text with inline tags

`Text`, `Heading` and a `Link` with inline tags inside draw `Runtime::runs` as one styled text
element, so the sentence wraps as a whole: bold, italic, underline, strike-through and the
monospaced family are styles on ranges of it. Text without inline tags is a plain string. Link
ranges take clicks (`onClick`, else `Host::open(to)`), show the pointer cursor, and have a hover and
a pressed look from the link tokens in `style.rs`. Which link the pointer is over or pressing is
pane state keyed by `(node ID, loop instance)` and the `Link` node; `ViewPane::link_look(link)`
reads it as `LinkLook::Rest`, `Hover` or `Pressed` (both test hooks, `#[doc(hidden)]` and outside
the stable API). The text asks for the hand as it paints, and the paragraph's own element asks for
it too while one of its links is under the pointer, so the hand holds over the gaps inside a link
and a test can read it from the element's snapshot. A release outside a paragraph lets go only of a
link pressed in that paragraph, so a link stays pressed while other linked paragraphs see the
release. A table row takes no click from the release that followed a link in one of its cells.

The same runs draw a `Callout`'s text, each item of a `List` with children (on the item's
frame, so a link's actions see `item`), each cell of a table `Column` of text and inline tags
(on the row's frame), a `Card`'s `Title` and a `Stat`'s `Label` (links drawn as text). The
callout is drawn by the engine in the library's alert layout and tone colours
(`style::callout_colors`), with the role `note`: its title is selectable on its own line before
the text. `Badge` and `Button` labels take the style runs as styled text that is not
selectable and never a link; a button with styled text is named by its plain text.

Cursors: every control a reader presses is the library's and shows the pointing hand, and the
arrow when disabled; text fields show the text cursor (a `CodeInput` on its boxes' row).
`tests/cursors.rs` checks each one by its element ID (button, link, checkbox, switch, segmented
control, radio, tab, accordion header, menu and popover buttons, the link that opens clamped
text). The library does not register a rating's stars or a date picker's field for lookup, so
those two are not checked there; both are `pressable` in the library's source.

`Quote` draws its children beside a bar on the leading edge (the right when the view reads
right to left), in the border token, with `cite` under them after a dash in the muted color.
It has the role `blockquote` and, with a `cite`, the name `Quote, <cite>`; quotes nest. An
empty quote draws the bar only. `Figure` draws its one child with a caption line under it:
`label` in bold, then `caption`, wrapping when wider than the figure. It has the role `figure`
and is named `<label>: <caption>` (or whichever of the two it has); with neither it has no
name. Nothing is numbered unless `label` says so.
