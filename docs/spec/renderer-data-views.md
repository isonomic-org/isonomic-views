# Renderer: timelines, calendars, boards and editable tables

Part of the [renderer](renderer.md) spec. The props are in the catalog (`Timeline`,
`Calendar`, `Board`); this page says how the pane draws them and what a reader can do.

## Timeline

`items` are drawn in the order given, each a dot on a line that joins them, with its title, its
time and its `body` under it. `reverse` draws the last item first, so a list kept oldest first
can show the newest on top. A `time` that is a day, as a date value or `"2026-03-01"`, is written
out ("Mar 1, 2026"); any other text is written as given, and an item without one has no time.
`tone` colors the dot: `success`, `warning` and `danger` by name, `info` and `accent` as the
current event, anything else as an ordinary one. A text item is an event with that title.
Lists keep to the list limit. With no items the timeline shows `empty`, by default "Nothing has
happened yet.". A screen reader hears a list, each event as its title, time and body; `label`
names the list.

## Calendar

The calendar shows one month as whole weeks, from the week of its first day to the week of its
last (four to six weeks), starting on `weekStart` (Monday unless it says `sunday`). Days of the
months before and after are shaded. Today, by the host's clock, has a filled number.

The month shown is, in order: the month a reader stepped to when it could not be written to
`bind`, `bind` (a month like `"2026-03"`, or any day in it), `month`, today's month, then the
month of the first event. With none of
these (no time from the host and no events) nothing is drawn. The buttons beside the title
step one month back or forward: they write `bind` when there is one, as `"2026-04"`, and
otherwise (or when the write is refused) the calendar keeps the month for as long as its node
lives.

`events` with a `date` (a day, as a date value or `"2026-03-01"`) are placed on their day, in
list order; an event with no day is left out. A day writes its first two events, each a chip in
its tone's color with the title cut to one line, and counts the rest as "+2 more". With
`onDayClick` a day can be pressed, and `event` is the day as a date value; with `onEventClick`
an event can be pressed, and `event` is the event record (the press does not also reach the
day). Both have a pointer cursor and hover and pressed looks. The calendar is a grid named by
its month; each day is a cell named by its full date and its events ("Tuesday, November 3,
2026, 2 events: Planning, Review").

## Board

`columns` are texts or records `{key, label}`, each key once; a blank key is left out. The
cards are `bind` when there is one, else `cards`. A card's column is its `group` field
(`column` unless `group` names another field), without spaces around it; a card whose group is
no column is not shown. Only the first `max_list` cards are drawn. A move works on the
whole list; when that list is longer than `max_list` it cannot be written, so the move is not
made and no card is lost.
Cards keep their order in the list. Each column is headed by its label and its count, and a
column with no cards shows `empty` ("No cards"). A column grows to 600 pixels and then scrolls;
the board scrolls sideways when its columns need more room than the pane gives.

A card shows its `title`, its `body` in a quieter line and its `badge` in its `tone`. It has a
grab cursor and a hover look. A reader moves a card by:

- dragging it onto another card, which puts it before that card, or onto a column, which puts
  it last in that column; the place it would land is marked while it is dragged over;
- giving it the focus (Tab, or a press) and pressing Alt with an arrow: Left and Right move it
  to the end of the column before or after, Up and Down one place within its column. A card
  with the focus from the keyboard has the focus ring, and keeps the focus after it moves.

A move keeps every other card where it was in the list and puts the card, with its group field
set to the new column, before the card now at its new place (after the column's last card, or
at the end of the list for an empty column). It writes the new list to `bind`, then runs
`onMove` with `event` as `{card, from, to, index}`: the moved card, the columns it left and
joined, and its place in the new column from zero. Without `bind` nothing is written and only
`onMove` runs. A move to where the card already is does nothing. A drop names its card by its
`id` field (by its place when it has none), so a card that another viewer moved or removed
while it was dragged is not moved again by the drop. Give each card an `id`: a card without one
is known by its place, which changes when it moves, so it loses the focus after a keyboard move. `onCardClick` runs with the card as
`event`. Each column is a list named by its label and count, and each card is read as its
title, its column and its place ("Write, in Doing, 2 of 3").

## Editable tables

A table is edited in place by putting fields in its `Column` children, bound to the row:
`TextField`, `NumberInput`, `Select`, `Checkbox`, `Switch` and `DatePicker` with
`bind={row.field}` write the stored row they show, as a `For` item does (see
[catalog.md](catalog.md), `bind`), so `rows` must be a path through `local` or `shared`. Each
field keeps its own rules (`required`, `min`, `max`, `pattern`) and shows its error under it. A
row is added with `append(path, record)` from a button and removed with `remove(path, x =>
cond)` from a button in a column; give the table a `key` so each row's fields keep their state
when rows come and go. The view `stock-editor` in the corpus does all of this.
