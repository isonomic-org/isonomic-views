# Renderer: notifications, questions, dialogs, menus and popovers

Part of the [renderer](renderer.md) spec.

## Notifications and questions

`overlay.rs`. `fire` keeps the `Notify` and `Confirm` effects of an action list, and the next
frame shows them once the window is free: a notification through the window's notification
list (a few words as its title, a sentence as its body), a question as the library's alert
dialog with the two labels and, for `danger`, `warning` and `success`, an OK button in that
tone. OK or Enter agrees; Cancel, Escape or the dialog closing in any other way declines, and
each dialog answers once. A question whose dialog the host closed is declined on the next
frame, so a view is never left waiting. The dialog and the notification are the library's, so
their buttons keep its cursors, hover and pressed states. A notification fits a narrow window
([renderer-limits.md](renderer-limits.md)).

`ViewPane::settle(ticket, answer, cx)` is how a host gives the answer to a request it took
for later: the actions that waited run, their notifications and questions are shown, and the
view is drawn again.

## Dialogs

`dialog.rs`. A `Dialog` node draws nothing where it stands. Each frame notes the `Dialog`
nodes it met whose bound value is true; after the frame the pane opens the new ones (if the
host allows) and closes those that are no longer wanted: the value turned false, the node is
gone, or it fell out of the tree. A frame cut short by the time limit decides nothing.

The dialog is the library's, opened on the window. Its content is built by the pane each time
the window draws the dialog, with the loop variables the node had, so bindings, actions and
component state inside work as in the view; the state its content uses is kept while it is
open, also inside a `For`. When the reader closes it (close button, Escape, a press outside),
the pane writes `false` to the bound path and runs `onClose`. `dismissible={false}` removes
those three ways.

The pane keeps its open dialogs as a stack, oldest first. The window can only close its
newest dialog, so closing one closes those the pane opened above it, and their values are set
to false. While a `confirm` question is open above, closing waits for the answer.

## Menus and popovers

`menu.rs`. Both draw the library's button with the node's label, icon, look and size; a
disabled one, and a menu with no items, draw the button disabled and open nothing. Neither
asks the host.

A `Menu` reads its items when the button is drawn, expanding `If` and `For`, and hands them
to the library's dropdown menu: icon, check mark, disabled and the destructive look for
`tone="danger"`. Choosing an item runs its `onClick` with the loop variables it was read
with, and the menu closes. `align="end"` lines the menu up with the button's far edge.

A `Popover` is open while its `bind` is true or, without one, while the pane remembers the
reader opened it; the reader opening or closing it (the button, Escape, a press outside)
writes the value back. Its content is built by the pane each time the popup is drawn, like a
dialog's, and the component state it uses is kept while it is open. A `Dialog` inside is not
looked at.
