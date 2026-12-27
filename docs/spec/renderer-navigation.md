# Renderer: navigation, facts and sources

Part of the [renderer](renderer.md) spec. The props are in the catalog (`Pagination`, `Steps`,
`Breadcrumb`, `Tree`, `Facts`, `Fact`, `Cite`, `Sources`); this page says how the pane draws them
and what a press does.

## Pagination

The page is read from `bind`, from 1, and held to `1..=total` when drawn; the stored value is not
rewritten. `total` is rounded down and held to at least 1 (and at most a million). With one page
both arrows are off. The library draws previous, the pages around the current one with gaps for
the rest, and next; `compact` keeps the arrows only. A press stores the page and runs `onChange`
with it as `event`; a press on the current page does nothing. The control is a navigation region
named by `label` (default Pages). It notes "Page 2 of 12".

## Steps

`steps` are texts or records. A step's `state` wins; otherwise the steps before the bound one
(from 1, held to the list) are done, the bound one is current and the rest are to come. A done
step shows a check, a failed one a cross in the danger tone, the others their number. With
`clickable` a step can be pressed: it is stored as the current one and `onChange` runs with its
number. Each step is named by its title and its state ("Pay, failed"). Without `bind`, the first
step is current.

## Breadcrumb

Items are texts or records `{label, to}`; the last one is where the reader is and is not pressed.
A press on another runs `onSelect` with the item, or, without `onSelect`, opens its `to` through
the host (`open`, which the host may deny). Past four items, the second up to the last two are
folded behind an item that shows them; once shown they stay shown for that instance. An item's
text ends in an ellipsis past 192 px. The whole is a navigation region named Breadcrumb.

## Tree

Items are texts or records `{id, label, children, disabled}`. An item's id is its `id`, or its
label after its parents' labels (`src/main.rs`); two items with one id keep the first. The tree is
the library's: rows are drawn only while in sight, the arrow keys move between rows and open and
close them, and a press selects a row and opens or closes it. Which items are open is kept by id
per instance, from `open` at first, so new `items` keep them open. A pressed row's id is stored in
`bind` (with `multiple`, added to the list or taken out of it, and chosen rows show a check) and
`onSelect` runs with its item; without `multiple`, a row the keys move to is stored the same way.
A bound id that is not among the items selects nothing. The tree is as tall as its open rows, up
to twelve rows, then scrolls.

## Facts

A `Facts` draws the rows of `items`, then its `Fact` children (through `If`, `Else` and `For`).
Each row has its label in a column a third of the width wide, muted, and the value beside it,
wrapping. A null or empty value shows a dash; a `Fact` with children draws them as its value. The
label is a term and the value its definition. `density="spacious"` puts more room between rows.

## Citations and sources

A `Cite` draws its text, then its number in brackets as a link. The view's first `Sources` lists
the sources; they are numbered in the order they are first cited in the view, so one source cited
twice has one number, and those never cited follow in their own order. A mark whose source is not
listed shows `[?]` and is not a link. A press on a mark, or on a source's title, opens the
source's `to` through the host. A mark is named by its source's title. A second `Sources` draws
nothing.
