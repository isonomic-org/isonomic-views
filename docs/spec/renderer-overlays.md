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
([renderer-limits.md](renderer-limits.md)). The same text and tone again while the last one is
still shown does not stack a copy: it replaces that notification, with the count after the
text (`Saved (3)`), and its time starts again (`notes.rs`). In a contained pane a `danger`
question opens with the focus on Cancel, so Enter declines; over the window the library's
alert dialog chooses where its focus starts.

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
those three ways. The children of its `DialogFooter`s are drawn in one row at the end,
below the content, which scrolls when the dialog is taller than the room it has, so the
footer's buttons stay in sight; the title stays at the top.

When a dialog opens, the focus moves into it once its content has been drawn: to the first
control of its content, else to the dialog itself; Tab and Shift+Tab go round inside it. When it
closes, in any way, the focus goes back to what had it when it opened, if that is still drawn
and not under another open dialog (in both ways of showing popups); else to the dialog on top,
else to the view. (Over the
window, when the reader closed it, the window gives the focus back after the dialog's closing
transition.) A dialog whose value is true when the view loads opens on the first frames. An
edit that removes the node of an open dialog closes it without `onClose`, and its value is left
as it was. Content that streams into an open dialog is drawn in it; the dialog stays open and
its fields keep their focus and text.

The pane keeps its open dialogs as a stack, oldest first. One action that opens two opens both,
the later on top with the focus. The window can only close its
newest dialog, so closing one closes those the pane opened above it, and their values are set
to false. While a `confirm` question is open above, closing waits for the answer.

## Menus and popovers

`menu.rs`. Both draw the library's button with the node's label, icon, look and size; a
disabled one, and a menu with no items, draw the button disabled and open nothing. Neither
asks the host.

A `Menu` reads its items when the button is drawn, expanding `If` and `For` (`menu_lines.rs`),
and hands them to the library's dropdown menu: icon, check mark, disabled, the key hint of
`shortcut` in the platform's symbols at the row's end, and the destructive look for
`tone="danger"`. A `MenuRadio` gives one item per option, the bound one checked. A `MenuGroup`
draws its `label` as a heading over its items: over the window, the library's label line,
which reads as an item that cannot be chosen; in a contained menu, a muted heading row, where
the heading and its rows are one group named by the label and the keys and a typed letter pass
over the heading; a group in an open submenu inside another group stands inside that group.
In a `ContextMenu` a `MenuGroup` is part of the menu, never of the content it opens on. A
group with no items to show draws no heading. A submenu is
a row that opens its items beside it on a press or Right; over the window Left gives the keys
back to the outer menu. A contained menu opens a submenu in place, under its row and
indented, since the pane may have no room beside it (`contain_menu.rs`): Right, Enter or a
press on its row opens it (the row reads as expanded) and moves to its first item; Left on
one of its items, or on its open row, folds it. Choosing an item in a submenu closes every
level. A `ContextMenu` draws its content, and a right press on it opens the same menu with a
corner at the pointer (a second right press moves it); a left press opens nothing. Choosing an item runs its `onClick` with the loop variables it was read
with, and the menu closes. `align="end"` lines the menu up with the button's far edge. Over the window the
library's menu takes Up, Down, a typed letter, Enter and Escape (which gives the focus back to
the button); it binds no Home, End or Space. A contained menu takes them all (see
[renderer-limits.md](renderer-limits.md)).

A `Popover` is open while its `bind` is true or, without one, while the pane remembers the
reader opened it; the reader opening or closing it (the button, Escape, a press outside)
writes the value back. When its button is drawn wholly out of sight while it is open
(scrolled away, pushed past the edge of a scrolling box or of the pane, or left outside a pane
made smaller), it closes as a press outside would close it, and its value turns false
(`sight.rs`). It is told once: again only after its button has been seen or it has closed, so a
value that cannot be written does not close it over and over. In a contained pane the focus
moves only if it was inside the popover. A disabled popover stays
closed whatever its `bind` says, leaves the value as it is, and opens once enabled while the
value is still true. Opened near an edge of the pane, it lies wholly inside the pane (over the
window: inside the window). Its content is built by the pane each time the popup is drawn, like a
dialog's, and the component state it uses is kept while it is open. A `Dialog` inside is not
looked at.

## Sheets and the gallery viewer

`sheet.rs`, `gallery.rs`. A `Sheet` is met like a `Dialog` (open while its `bind` is true), but
the pane always draws it itself, in a contained pane and over a window alike: the backdrop
covers the pane, and the card stands against the `side`, full height or full width, at the
`size` the theme gives. The focus is held inside and goes back where it was when it closes;
closing for any reason writes false to `bind`. The gallery viewer is drawn the same way while
a picture is open, as a dialog named by the picture's `alt`. A window `Dialog` stands above
the pane, so above an open sheet. A gallery inside a `Dialog` or `Sheet` shows its tiles but
does not open the viewer. The catalog side is in [catalog-panes.md](catalog-panes.md).

## Split panes, carousels and toggles

`split.rs` measures the split each frame and keeps the drag, the shares and a focus stop per
handle while the node lives. A drag or a key moves only the two panes beside the handle and keeps
each at its `min` or more, as far as the two have room. `carousel.rs` draws the library's carousel and keeps its position
while the node lives; `bind`, when set, wins each frame. `toggle.rs` draws the library's toggle
and toggle group, pressed as the bound value says.

## Button groups

A `ButtonGroup` draws its children in a row that wraps, a small gap apart, as one group named
by its `label` (`buttons.rs`); each keeps its own action, and a `disabled` group disables them
all. A `SplitButton` draws its `Button` and then its `Menu` side by side with a hairline between
them, as a group named by the button: the menu's opener shows only a caret, in the button's
look and size, and is named by the menu's `label`; it opens the menu as any `Menu` does. The
component library joins the two halves of its own split button only around its own dropdown,
so the pane's halves keep their own corners. `variant="link"` draws a button as a link, but
assistive technology still reads a button; a button's `label` is its accessible name in place
of its text.
