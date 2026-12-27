# Renderer: tooltips, menus, spinners and callouts

Part of the [renderer](renderer.md) spec.

## Tooltips

A `Tooltip` draws its children in a row and shows its `text` beside them once the pointer has
rested on them for the library's delay, and at once while one of them has the focus the
keyboard gave it (Tab or Shift+Tab; a press that focuses a child does not show it). It goes when
the pointer leaves, or that focus leaves. Escape and a press on the children hide it (the press
still reaches the child), and it stays hidden until both the pointer and the focus have left. A
long text wraps at 256 pixels (`tooltip.rs`). In a contained pane the pane draws it (see
[renderer-limits.md](renderer-limits.md)); otherwise the pointer's tooltip is the window's and
the keyboard's is drawn above the children, kept inside the window. A `text` that is empty or
only whitespace shows no tooltip at all: the children draw as they do with a text, in the same
row, no empty box appears, and Escape goes on past it to what it would close. A missing `text` is a `missing-prop`.

## Button sizes

The button of a `Popover` or a `Menu` takes `size` as a `Button` does: `sm` is shorter and
`lg` taller than `md`, the default. A `Spinner` takes `sm`, `md` (the default) or `lg`, and
takes more room in that order. Any other size is a `bad-value` and draws as `md`.

## Disabled menus and items

A `Menu` whose `disabled` is true, by the bare prop or by a formula, draws its button
disabled (assistive technology reads it as disabled) and opens nothing on a press or a key.
When the value turns false the button opens its menu again.

A disabled `MenuItem` is drawn dimmed in the open menu. A press on it runs nothing and leaves
the menu open, and the Up and Down keys pass over it to the next item. In a contained pane
(the default) assistive technology reads the item as disabled; over the window the component
library's menu item does not yet mark it.

## Callouts

A `Callout` is a box in the colours of its `tone`, with an icon, its `title` (if any) as a bold
first line and its body below, wrapped to the width it has. A body of text and inline tags is
one paragraph; a body with blocks stacks them (a callout inside a callout too), and the
`Button`s right inside it stand in a row of actions at the end. Text loose among blocks gets
the `bare-text` warning. With `bind` the callout is shown while the value is true and has a
close button, named Dismiss, that sets it to false and runs `onDismiss`. A `danger` callout has
the role `alert`, so one that appears is announced; the others are notes. With no `icon`, each tone
shows its own icon, so the tone is not told by colour alone:

| Tone | Icon |
|---|---|
| `neutral` (the default) | `info` |
| `info` | `info` |
| `success` | `circle-check` |
| `warning` | `triangle-alert` |
| `danger` | `circle-x` |
| `accent` | `sparkles` |

An `icon` from the catalog takes the place of the tone's icon. `accent` draws in the accent
colour (the theme's primary) the way the other tones draw in theirs: the text and icon in it,
over a faint wash of it, inside a light rule of it. `neutral` draws in the page's text colour
on the page's background.

`Empty` is the library's empty state: an icon in a muted frame (`icon`, default `inbox`), the
title, the description and the children (the action, usually a `Button`) under them. It has
the role `status` and is named by its title and description. It is not drawn for loading or
for an error; a view shows it from an `Else` after an `If` that tests the data.

A `Table` with no rows, a `List` with no items, a `For` with an `empty` text over no items and
a `Chart` with no data draw the same empty state by themselves, with their `empty` text (or
"No rows.", "No rows match." with a search icon when a filter hides every row, "Nothing here
yet." and "No data") as its title and status name. A `For` without `empty` draws nothing; a
sparkline or an `xs` chart keeps its one muted line.

`AvatarGroup` draws the library's overlapping avatars for the first `max` items (default 4,
at most 50), each record's `name` and `asset` or a text as the name, then `+N` for the rest
in the muted color. The group is named by the names shown and `and N more`; an item with no
name draws a blank avatar and is left out of the name. An `Avatar` with a `status` (online,
away, busy, offline) draws a dot at its bottom trailing corner in the success, warning,
danger or muted tone, ringed in the background color, and is named `<name>, <status>`.
