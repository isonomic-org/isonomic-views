# Renderer: text by keyboard, copy and select all

Part of the renderer spec ([renderer.md](renderer.md), "Selecting text" and "Text with inline
tags").

## Links in a sentence take the focus

Each `Link` inside a `Text`, `Heading`, cell or other inline paragraph is one Tab stop, in
document order among the view's other controls; Shift+Tab goes back. Enter on the focused link
follows it as a press does: its `onClick` actions, else the host opens `to`. While the keyboard
moved the focus, a ring is drawn around the link's text in the `ring` token, as wide as the
ring of a picked swatch (`style::ring()`); a press with the pointer shows no ring. The focus is
pane state keyed by the paragraph's `(node ID, loop instance)` and the `Link` node, so it stays
on its link as text streams in. `ViewPane::focused_link(window)` and
`ViewPane::link_ring_shown()` are test hooks (`#[doc(hidden)]`).

## The focus when its button goes

Each `Button`'s focus is pane state keyed by its `(node ID, loop instance)`, the same handle
every frame it is drawn. When the button that has the focus is not drawn in a frame (an edit,
a stream, an `if` or a loop took it out), the focus moves to the next button the last frame
drew that this frame draws too, in document order, or else to the one before it, so the
keyboard does not fall back to the start of the window. A frame cut short by the render budget
moves nothing. Buttons inside a dialog or menu keep the focus by that surface's own rules
([renderer-overlays.md](renderer-overlays.md)) and are not moved from.

## Copying table rows

Each text the renderer draws records, as it paints, the part of it that is selected and, in a
`Table`, its row and column (the header row first, then the rows as drawn, then the totals). The header of a sortable
column is a button, not text, so it is not selected or copied.
Copy while the view, or something in it, has the focus: when the selection takes in table
cells, the cells of one row are joined by a tab (one for each column passed over, so an empty
cell keeps its place) and rows by a line break; text before and after the table stays on its
own lines, and a tab inside a cell is copied as a space. A selection that starts mid-row has no
leading tab. Any other selection, and one that also takes in text the view does not draw
itself (a `Markdown` body), is copied by the window as before, one line break between blocks.

## Select all

The platform's select-all shortcut (Cmd+A on macOS, Ctrl+A elsewhere) while the view has the
focus and no field that takes typing does selects every selectable text the view drew in the
last frame: `select-none` text stays out, and so does a `Markdown` body. Copy then gives that
text. A press on the view's background clears it, as it clears any selection. In a text field
the shortcut is the field's own select all. While a dialog or a question covers a contained
pane the shortcut does nothing, so the text behind it is not selected. Taken this way the key does not reach the root's
`onKey`; with no selectable text it goes on to it. `ViewPane::select_all_text(window, cx)` does the same from the host.

## A press on a button keeps the selection

A press on a `Button` neither clears the text selection nor starts a new one, so an action
that works on the selected text still finds it; the button acts as usual. A press on text or
on the view's background still clears or replaces the selection. Other controls (checkboxes,
switches, tabs) still clear it.

## A selection while the view changes

Text that streams in below a selection is not selected, and the selection is kept; rows added
to a `For` before the selected text keep the selection on the same text. Selected text that
held an end of the selection and is no longer drawn in its place (a row removed from a list, an
item replaced by another) clears the selection, so it never lands on other text. Selected text
between the ends that leaves (a hidden `If`) drops out: the ends stay and copy no longer gives
it. A drag that starts on a button selects nothing and does not press it; a drag that leaves
the window keeps extending to the nearest text.
