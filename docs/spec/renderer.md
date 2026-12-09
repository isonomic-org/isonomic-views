# Renderer and playground (views-gpui, views-playground)

## ViewPane

`ViewPane` is a component. It owns an `Artifact` (source and node map), a `Runtime` and the
component state of every rendered node. Feed it source three ways: `set_source` (whole),
`append` (streaming) and `apply_edits` (find/replace update). Streaming parses only what is new
and edits re-parse aligned with the previous node map; either way IDs and therefore component
state survive (see [ir.md](ir.md)).

An app embeds a pane through the surface in [../integration.md](../integration.md), all of it
re-exported from `views-gpui`. Every list of actions the pane runs (a press, a change, a
submit, `onLoad`, a timer, a settled request, an answered question) is emitted as
`ViewEvent::Acted(effects)`. `reload_data`, `state`, `set_state`, `shared_changed`, `waiting`
and `settle` let the app change the view from outside; each draws again. Accessors that only
tests use are hidden from the documentation.

## The keyed reconciler

Each frame walks the node map from the root and builds elements through the `ui` crate.
`If` and `For` expand in place (no wrapper element). Component state lives in a map keyed by
`(node ID, loop instance)`:

| Component | State kept |
| --- | --- |
| TextField, NumberInput | input entity (text, cursor, focus) |
| TextArea | textarea entity |
| Slider | slider entity |
| Select | select entity (rebuilt only when the options change) |
| DatePicker | date picker entity (rebuilt only when `range`, `time` or `hours` changes) |
| TimePicker | time picker entity (rebuilt only when `step` or `hours` changes) |
| MonthPicker | whether its grid is open, and the year the grid shows |
| TagInput | input entity of the box the reader types in |
| Tabs, Accordion | selected tab; the open sections (by section) once the reader has pressed one |

State for a node is dropped when the node leaves the document, and for loop instances that
were not rendered in the frame. Bound values flow in every render (the widget is updated only
when it differs); user changes flow out through `Runtime::write_bind` and the node's
`onChange` actions, then the pane redraws. Moving a slider updates every dependent binding in
the same frame; only bindings that read the changed path are re-evaluated.

A field is drawn by `field.rs`: the label with a danger mark when `required`, the control,
then the error in the danger color or else the description in the muted color. The text
fields also take the library's invalid ring while there is an error. The pane keeps what it
drew per node (`ViewPane::field`) for tests. A `NumberInput` leaves the text alone while it
has the focus and the text is not a number, so a lone minus sign can be typed.
`Checkbox` and `Switch` keep their label beside the box and take only the line under it.
A field's `placeholder`, and a `TextArea`'s `rows`, follow the source after the field is
first drawn, so an edit or a value that streams in later shows; the text the reader typed
stays. An `Accordion`'s box is drawn as a `Card`'s is, a rounded border in the border color
over the sections, so the corners stay whole; its sections, `Tabs`, rows, columns, grid
columns and the view's title: [renderer-layout.md](renderer-layout.md).

Every form control's `label` is its accessible name. Controls that take a name themselves
get it directly; a `RadioGroup`, `SegmentedControl`, `Rating`, `DatePicker`, `CodeInput` or
`ColorPicker` sits in a group that carries it. A `MonthPicker`'s button says its label and
the month it holds ("Start: March 2026").

`Slider` and `NumberInput` read `min` and `max` through one rule: a bound that is not a
finite number is no bound (the slider's 0 and 100 stand in), and crossed bounds are swapped,
so a value is always clamped to a real range. The validator warns (`bad-value`) when both
bounds are constants and crossed. Steps and `onChange`: [renderer-fields.md](renderer-fields.md).

The pane's root listens to key presses (`keys.rs`): it names the key and asks the runtime to
run `onKey`, passing whether a control that takes typed text has the focus
(`typing_has_focus`: a text, number, tags or code field, or a combobox; a button, checkbox or
select does not count); the key always goes on to the control, and the pane draws again only
when `onKey` did something. A left press anywhere in the view gives the pane the focus unless something in
it took it. `Card`, `Row` and `Col` with `onHover` get an element ID of their own
(`ViewPane::hover_id`) and the library's hover listener; a `Button` uses its own. The text and
number fields run `onFocus` and `onBlur` from the input's focus events.

`RadioGroup` and `Rating` are the library's controls (`widgets/pick.rs`), so they bring the
pointing hand, the hover and pressed look and the focus ring; the arrow keys move a radio
group's choice. Each radio's element ID is its index inside the group's, and its help line is
`help` inside the radio's. A `Rating` whose `max` is not a finite number draws five stars. A
password field is masked when its `type` becomes `password` and unmasked when it stops being
one; the pane only moves the mask on such a change, so the reader's show/hide button holds
between frames. A field whose input is dropped (its row left the page) is masked afresh when
it returns.

A `Select` with `multiple` and a `Combobox` are the library's dropdown with a tick on each
chosen option (`widgets/combo.rs`); the combobox has a search box above the options, and a
list that takes several stays open while options are ticked. Each tick writes the bound
value at once: one value, or the list of chosen values. In a list, what was held keeps its
place, a cleared option leaves it and a newly ticked one goes to its end; a held value that
is not among the options stays. Text and numbers that read alike are the same option, and
of two options that read alike the first is the one shown as chosen. New options go into
the control that is there, so an open list stays open; it is built again when `multiple` changes, and it shows what the state holds, also after
a write that did not go through. The trigger shows the chosen labels in one line. With nothing chosen and no
`placeholder` it says "Please select"; the field's `label` is its accessible name.

A `DatePicker` (`widgets/date.rs`) shows what the bound value holds: a date or text that
reads as one, or with `range` a record `{start, end}`; anything else leaves it empty. A
whole range is written as that record, the first day alone writes nothing, and clearing
writes null. `min` and `max` are handed to the calendar, which greys out the days outside
them. A `TimePicker` (`widgets/time.rs`) writes `"HH:MM"` on every change and shows
midnight while the bound value is no time. A `TagInput` (`widgets/tags.rs`) is a row of
tags, each with a remove button named "Remove" and the tag, above a text box: Enter, a
comma or leaving the box adds what is typed (trimmed, not blank, not there already, and
not past `max`), and the box is disabled while the list is full. Enter in an empty box
submits the form around it.

Enter in a `TextField` or a `NumberInput` stores what the field holds and runs `onSubmit`
with it as `event`; a number is first held to `min` and `max`. A `TextArea` does the same on
Ctrl+Enter or Cmd+Enter, and a plain Enter stays a line break. A disabled field submits
nothing. Inside a `Form` (`form.rs`) a field without `onSubmit` submits the form instead; a
`NumberInput` that holds nothing that reads as a number then stores null first, so a
required one stops the submit, while its own `onSubmit` does not run without a number. A
`Button` runs `onClick` and then submits or resets the form its `type` names; the pane
notes the form around each field and button as it draws them. A field of a stopped
form that breaks a rule shows the runtime's line for that rule as its error, unless the
view's own `error` speaks or the field is disabled. The content of a `Dialog` or a
`Popover` is drawn with no form around it, so a form reaches no field or button in one. A
form stopped for having too many fields shows `Runtime::form_note` as a line under its
fields. A required `Checkbox` or `Switch` has
its mark after its own label. The pane calls `Runtime::load` at the start of every frame, so `onLoad` runs in
the first frame in which the root's opening tag is whole, and what it shows (a
notification, a question) appears with that frame.

A `Timer` draws nothing. The pane calls `Runtime::tick` at the start of every frame and,
after building the view, waits for `Runtime::next_tick()` and then asks for a frame. That
wait is the only real timer; what is due is decided from the host's time alone, so tests
move the fixture clock and draw frames. The sample host of screenshots gives a fixed time
(`fixtures::SAMPLE_TIME`); the playground sets it from the system clock, in UTC.

## Pictures

`Image` and `Avatar` draw `Runtime::image`. The format (PNG, JPEG, GIF, WebP, BMP, SVG) is read
from the first bytes; decoding happens off the frame in the framework's image element. The
picture element is its own box: full width, with the height from `ratio`, from `height`, or
from the picture's own proportions. A denied or missing asset, bytes that are no image and a
failed decode all show a placeholder in tokens with the alt text; while a picture decodes the
placeholder is empty. Headless rendering lets decoding finish before it captures.

## Selecting text

Text drawn from `Text`, `Heading`, inline paragraphs, `Code`, `Stat`, `List`, `Card` titles and
`Table` cells is a `Selectable` (`select.rs`): styled text that registers with the window's
text selection, which the library's window root draws and copies from. Each one registers from
paint and is numbered by where it paints, as the library's own text is, so one drag runs
across blocks and copy gives the text top to bottom with a line break between blocks. The selection colour is the
`selection` token. A drag over text gives the view the focus, so the copy shortcut reaches the
window. The pointer is a text cursor over selectable text and a hand over a link; a press and
release on a link follows it only when no text was selected on the way. `select-none` on any
element turns selection off for its subtree and `select-text` turns it back on. Labels of
controls are not selectable. `Markdown` is the library's text view, selectable by default, and
takes its place in the same order; its links and pictures go through the host
([renderer-host.md](renderer-host.md)).

## Clamped text

`lines={N}` on `Text` and `Heading`, and the `line-clamp-N` class on any element, cut the text
inside after N lines with an ellipsis (`clamp.rs`). The framework cuts by the total width of N
lines, so the last line can end a little before the edge. A `lines` value that is not a whole
number from 1 to 10 is no clamp. With `expandable`, the text element reports after each paint
whether it was cut; when it was, a link under the text ("Show more", or `more`) shows all of
it, and then reads "Show less" (or `less`). The open state is renderer state per instance,
like an open accordion section. Selecting and copying give the text as it is drawn.

## Text with inline tags

`Text`, `Heading` and a `Link` with inline tags inside draw `Runtime::runs` as one styled text
element, so the sentence wraps as a whole: bold, italic, underline, strike-through and the
monospaced family are styles on ranges of it. Text without inline tags is a plain string. Link
ranges take clicks (`onClick`, else `Host::open(to)`), show the pointer cursor, and have a
hover and a pressed look from the link tokens in `style.rs`. Which link the pointer is over or
pressing is pane state keyed by `(node ID, loop instance)` and the `Link` node;
`ViewPane::link_look(link)` reads it as `LinkLook::Rest`, `Hover` or `Pressed`. The text asks
for the hand as it paints, and the paragraph's own element asks for it too while one of its
links is under the pointer, so the hand holds over the gaps inside a link and a test can read
it from the element's snapshot.

Cursors: every control a reader presses is the library's and shows the pointing hand, and the
arrow when disabled; text fields show the text cursor. `tests/cursors.rs` checks each one by
its element ID (button, link, checkbox, switch, segmented control, radio, tab, accordion
header, menu and popover buttons, the link that opens clamped text). The library does not
register a rating's stars or a date picker's field for lookup, so those two are not checked
there; both are `pressable` in the library's source.

## Mapping

Layout maps to flex and grid containers. The pane measures its own width each paint (and
draws again when it changed); a node's class words are resolved for that width before they
are applied (`resolve_class`), so a pane dragged across a breakpoint keeps every node and
its state. A `Grid` with `min` measures its own width to fit columns; one with `tracks`
draws rows whose cells grow by their shares. A `Stack` is a box as wide as its container
(as its first child when that child has a `w-N` class) with each later child over it in a
layer aligned by `place-*`; only the child itself takes the pointer, so the topmost wins a
press. A `ScrollArea` draws a `Sticky` first child above the part that scrolls; sideways,
its content keeps its own width. The pane itself scrolls vertically when the view is taller
than the space the app gives it, so a long view is reachable with the wheel. A `Stat` value
stays on one line and ends in an ellipsis when its box is too narrow; its label wraps between
words. Utility classes map to the theme's spacing scale,
radii and colors (`style.rs`). Tones map to the theme's semantic colors, palette names to its
named colors and chart series. Fields fill the width of a column and share the width of a row;
buttons and toggles keep their natural size. An unknown tag renders as a visible placeholder.
`Code` and `Markdown` keep line breaks; `Code` content is literal. One series of bars, a line
or an area draws with the library's charts; several series, stacked charts and scatter charts
draw on a canvas from the library's plot parts, with a legend under them. A sparkline is a
canvas line per series with no axes. `format` and `xFormat` go through the runtime's
`format_value`. `ProgressRing` is the library's progress circle with the node's children in
its middle. Charts have their appear
animation off (animation is out of scope for this milestone). `Kbd` key caps are drawn from
theme tokens because the library's `Kbd` only accepts keys known at compile time.

## Tokens and icons

`style.rs` is the only file that touches the library's theme or icon set. `style::tokens`
copies the theme values the renderer uses into a `Tokens` struct, and every other file draws
with `Tokens`; a theme rename in the library changes that one function. `set_appearance` and
`appearance` switch every view between light and dark through the library's theme. `style::icon` is the
one place catalog icon names meet the library's icon set: a catalog name is the library's file
name for the icon. One test checks that every name in the catalog's icon list has a library
icon, and another that the catalog covers the library's set apart from a counted number of
icons left out, so a change in the library's set is noticed. A host registers the library's
whole icon set as its asset source (`ui::assets::AllAssets`); the playground and the offscreen
renderer do. A name outside the catalog renders as `square` ([more](renderer-names.md)).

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

## Slots

A granted `Slot` is drawn by the pane's `SlotContent` (`ViewPane::set_slot_content`), which
gets the `SlotRequest` and returns an element, or None while it has nothing to show; then a
skeleton of the slot's `height` (default `sm`) holds the space. A denied slot shows a muted
notice ([names](renderer-names.md)) and is never handed to the host. `ViewPane::slots_shown`
lists the slots drawn in the last frame so the host can drop state for slots that left the
view. Screenshots and the playground grant `notes` and draw sample text (`fixtures::SampleSlots`).

## Limits

The budget of a frame, what a cut list and a failed `Stat` show, and one press per
frame: [renderer-limits.md](renderer-limits.md).

## Headless rendering

With the `headless` feature, `headless::render` opens a hidden window, draws, captures a
screenshot and crops it to its content. `views-shots` renders files to PNG in light and dark;
`views-report` prints timings. On Linux this needs a Vulkan driver; Mesa's software driver is
enough.

A corpus view may have a `<name>.drag` file: `x0 y0 x1 y1`, a pointer drag made before the
shot (a press when both points are the same), and optionally a fifth number, the height of the
window, for a shot that is not cropped (a dialog dims the whole window). Such a shot is taken
with reduced motion, so what the press opened is fully there.

## Playground

`cargo run -p views-playground`: source on the left (edits re-render live), the view on the
right, diagnostics with line and column below, example views from the corpus, and "Replay as a
stream", which feeds the current source in six characters every 16 ms. The playground grants
sample data (`fixtures::host`) so data-bound views show content.
