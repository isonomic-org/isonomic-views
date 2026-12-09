# Status: popups inside the pane, icon labels and list icons (9 December 2026)

Entries of 9 December 2026: popups that stay inside the pane, icon and slot labels read out,
list icons and table default columns, newest first, moved out of [status.md](status.md) to
keep both files under the size limit. Every deviation from the issues is stated here.

## 2026-12-09 · Popups that stay inside the pane

- Changed: everything a view opens over other content stays inside its pane by default. The
  new `Host::contain_overlays` defaults to `true`; a host whose view may reach over the window
  returns `false`. The pane reads it once, when it is made. `ViewPane::set_contained(true)`
  contains such a pane too, `false` takes back only that, and `contained()` says which applies.
  `FixtureHost` keeps window-wide popups unless made with `.contained()`.
- A contained pane draws every `Popover`, `Menu`, `Tooltip`, the lists of `Select`, `Combobox`
  and a multiple `Select` (without the search box; a single choice not `required` has a "No
  choice" row), the calendar of a `DatePicker`, the `MonthPicker` grid, `Dialog`, the `confirm`
  question and notifications itself, in a layer over its content, beside the opener, inside the
  pane and clipped to it. Popups opened inside a dialog are drawn above it. A press inside a
  popup closes only those opened from it; a press elsewhere closes them all. When the pane or an
  opener moves, the frame that sees it asks for another, which places the popups again.
- Keys: a list takes the focus, Up, Down, Home and End move, Enter or Space chooses, Escape
  closes the innermost popup; rows are menu items or list options. A dialog or question takes
  the focus and keeps it, closes on Escape, and holds back the view's `onKey`.
- Focus goes back to the popup or dialog a closed popup was opened from; a tall dialog scrolls;
  notifications are announced, take presses and go by themselves after five seconds (the demo
  app's now show in the pane); frames are asked for only while a popup is open.
- A contained `TimePicker` is a typed field with no list; text fields have no right-click menu; a
  finger's long press or double tap selects no text (taps and scrolling still work); a chart shows
  no hover box and lets the wheel through; a tag's remove button has no tooltip. Only the system's
  input method window cannot be contained.
- Tests: views-gpui `contained.rs` (support in `contained_support`) puts a pane smaller than the
  window away from its corner, opens each popup near the pane's edges and checks that no pixel
  outside the pane changes and that the popup is open; it chooses with the keys, closes with
  Escape, keeps a popover open under its list, draws a list over a dialog, places a popup again
  after the pane moves without drawing frames by force, and checks the chart. Two cases show
  that without containment the popover and the text field's menu do reach past the pane.

## 2026-12-09 · Icon and slot labels are read out

- Changed: an `Icon label` is the icon's accessible name: a labelled icon is an image named by
  the label, never drawn and taking no extra space; an icon without one, or with an empty
  label, is decorative and stays out of the accessibility tree. Before, the label was accepted
  and dropped. The catalog now documents it as the name read out, not a visible label.
- Added: an icon name an expression gives that is not in the icon set draws `square` and is a
  `bad-value` warning on the node with the validator's hint (`trash-2` offers `trash-can`); it
  follows the value, a null name has none, and inside a `For` each instance has its own
  (`Runtime::checked_text`). Before, the square was drawn with no word about it.
- Changed: a `Slot label` names the slot: granted or denied, the slot is a group named by the
  label, and a denied slot's notice says what it was for ("Private draft is not available
  here."), keeping "This content is not available here." without a label. Before, nothing
  read the label.
- Spec: `docs/spec/renderer-names.md`.
- Tests: views-catalog `media_labels.rs`, views-runtime `checked.rs`, views-gpui
  `media_labels.rs` (a window test).
## 2026-12-09 · Lists draw their icons; table default columns and formats specified

- Changed: a `List` record's `icon`, when it is a name from the icon list, is drawn in the
  bullet's place; in an `ordered` list the number stays and the icon follows it. Another name
  leaves the bullet. Before, the icon was documented and never drawn.
- Changed: a `List` record with a description and no title shows the description alone,
  without an empty title line before it.
- Added: spec text for a table's default columns (the first row's fields, in name order), the
  `percent` and `date` column formats at their edges, and how a `List` draws its items:
  `docs/spec/renderer-tables.md`.
- Added: corpus view `campaign-results`, a table with default columns, `percent` and `date`
  columns, and a list with icons.
- Tests: `list_items.rs` and `table_formats.rs` in views-gpui.
- Not built: a literal `icon` name in `List` items is not checked by the validator; the list
  draws the bullet for a name outside the icon list.
