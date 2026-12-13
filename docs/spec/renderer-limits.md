# Renderer: limits of a frame and of the window

Part of the [renderer](renderer.md) spec.

## Budget

The pane counts the elements it builds and checks a `FrameClock` before each node. Past
`Limits::max_render_elements` elements or `Limits::max_render_us` (50 ms by default; the host
sets it with `Limits::with_max_render_us`) the rest of the frame is skipped, a notice is shown,
and `truncated()` is true; a dialog or popover starts its own count and clock. The count cuts a
view at the same place on every machine, and a list as long as the list limit fits it; the clock
is a guard against a frame that would hold the app up. The nodes drawn are the first ones in
document order; the notice is at the top of the pane. The writer gets a `limit` warning on the
first node not drawn, saying whether the count or the clock ran out. A cut frame keeps the
component state of the loop rows it skipped, so text typed in a row past the cut stays; it drops
the state of rows that a list it reached no longer holds, so a view cut on every frame does not
keep the state of rows that left, and a whole frame drops the state of every row not drawn; the
next frame that fits its budget is whole again. The budget covers building elements; layout and
paint come after it. Tests inject a fake clock. The cut's warning carries the `render` limit kind.
`ViewPane::frame_report()` gives a host what the last frame cost against its budget: the build
time in microseconds and the time budget, the elements the pane's own view built and the element
budget, and whether it was cut (`truncated()` and `build_us()` give the last two alone), so an
embedding app can hold the view to its own share of a frame. A `For` over a list longer than `max_list` draws
its first `max_list` items and under them a muted line, "Showing the first 500 of 10,000.",
which is also what `shown` gives for the `For`. A `Stat` whose value failed to evaluate (a
broken expression or one out of steps) shows its dash and under it "Could not be worked out" in
the `danger` tone; a value that is merely null shows only the dash.

## Presses

A button takes one click of the reader per frame: a second click on the same instance before
the view has drawn again is dropped, since the first may have removed or changed the row the
reader saw. Clicks with a frame between them, as in a double click, each count. A press from
the host (`ViewPane::press`) always runs.

## Notifications in a narrow window

A notification is never wider than the window between the notification margins: in a narrow
window, and when the window narrows while one is up, it takes that width
(`style::fit_notifications`), and a wide window gives it the theme's width again. The
component library keeps one notification width for the whole app, so with several windows it
is the narrowest one's, until that window widens or closes. A width the theme is given later
is the one a wide window gets back.

## Popups inside the pane

A pane is contained unless its host returned `false` from `Host::contain_overlays` when the pane was
made (the answer is read once); `ViewPane::set_contained(true)` contains such a pane too, and
`false` takes back only that. A contained pane draws every popup the view opens itself
(`contain.rs`, `contain_parts.rs`, `contain_modal.rs`, `contain_input.rs`), in a layer over its
content, and clips the pane and the layer to the pane's bounds. A popup opens beside its opener, as
placed in the last frame drawn: below it, or above when there is more room there (a tooltip prefers
above), at the opener's start edge (`align="end"`: its end edge), moved in to keep one step from the
pane's edges, never wider or taller than the room inside the pane, and scrolling when its content is
taller. When the opener of an open popup or the pane moves, that frame asks for another, which
places the popup again; with no popup open nothing more is asked for.

Open popups form a stack, outermost first. A press inside one closes those opened from it; a press
on the pane outside every popup, or outside the pane, closes them all; Escape closes the innermost.
The focus then goes back to the popup the closed one was opened from, else to the dialog on top,
else to the pane; closing the inner of two dialogs focuses the outer. A list (`Menu`, `Select`,
`Combobox`, a multiple `Select`) takes the focus when it opens: Up, Down, Home and End move the
active row, a typed letter or digit moves it to the next enabled row whose label starts with it
(going round; a list with a search field leaves letters to the field), Enter or Space chooses it
(a multiple one stays open), and rows carry the menu item or list option role. Escape, or a
choice, gives the focus back to the menu's or list's button. A `Dialog` and the question of `confirm` cover the pane, take the focus and keep
it (Tab goes round inside), close on Escape (a dialog only when dismissible; the question is
declined) and hold back the view's `onKey`; a dialog taller than the pane scrolls its body, and
popups opened inside a dialog are drawn above it. Notifications stack in the pane's top corner, at
most three, each with a close button; each is announced (the alert role), takes the presses on it,
and goes by itself after `style::notification_time` (five seconds, as the window's own). A
`DatePicker` is a button with the day that opens a calendar (two months with `range`, a typed time
field under it with `time`); a picked day, or a whole range, is stored and closes it. A `TimePicker`
is the typed hour and minute field alone. A `Combobox` and a multiple `Select` list their
options under a search field that takes the focus as the list opens and starts empty: what is
typed narrows the options to those whose label holds it, in any case, and the keys start on the
first option left. Up and Down move along the options left, Enter picks (and with no option left
picks nothing and goes no further), Escape closes, and Space, Home and End stay in the field;
with a search typed the "No choice" row is hidden, and with no option left the `empty` text
shows. Escape or a press beside the list gives the focus back to its opener. In the window a
multiple `Select` has no search box (the library's own list); contained, it has one. A single
choice that is not `required` has a "No choice" row. A text field,
text area, number field or tag field has no right-click menu. Touch gestures on the pane select no
text, so no touch handles or edit menu are placed by the window. A layer over everything the pane
draws acts in the capture phase, when the pointer is over the pane's own hitbox (a press on the
host's UI over the pane is left alone): it stops the start of a long press before any field or the
window's text selection sees it, without claiming the gesture, so a tap, a slow tap and a
rest-then-drag scroll still work. A finger's press with a click count of two or more (a double tap)
tells the window's text selection to leave it and still reaches buttons, rows and toggles, so two
quick taps press twice; only on a text field, whose own word selection would open the edit menu, it
goes no further. A chart shows no hover box and lets the wheel through, and a tag's remove button
has no tooltip. Only the system's input method window cannot be contained.
