# Features: overlays and feedback (V-060 to V-068)

Anything that draws over or outside the view's flow, and the loading and message states.
Renderer: `views-gpui/src/{dialog,menu,overlay,display}.rs`; runtime:
`views-runtime/src/ask.rs`. Spec: `docs/spec/renderer.md` ("Notifications and questions",
"Dialogs", "Menus and popovers"), `docs/spec/runtime.md` ("Actions").

| ID | Feature | Mark | Priority |
| --- | --- | --- | --- |
| V-060 | Tooltip | done | P0 |
| V-061 | Dialog bound to state | done | P0 |
| V-062 | `confirm()` | done | P0 |
| V-063 | Popover | done | P0 |
| V-064 | Menu with items | done | P0 |
| V-065 | Toast (`notify`) | done | P0 |
| V-066 | Skeleton, spinner, empty text | done | P0 |
| V-067 | Sheet (drawer) | missing | P3 |
| V-068 | Callout | done | P0 |

## V-060 Tooltip

- **What**: `Tooltip text` wraps any child and shows the text when the pointer rests on it.
- **Interactions**: hover and rest (delay), leave (hide), press the child (hide); keyboard
  focus on the child should show it too; Escape hides it.
- **Edge cases**: a tooltip on a disabled button (still shows); long text (wraps to a
  maximum width); a child near the pane's edge (flips); a tooltip inside a `For` row that
  scrolls away while shown; text by expression that changes while shown; a tooltip around a
  `Tooltip`; touch (no hover).

## V-061 Dialog

- **What**: modal over the window while its required `bind` is true; takes no room in the
  view. `title`, `description`, `size` (sm, md, lg), `dismissible` (default true), `onClose`.
  The host is asked (`Host::dialog`); a refusal writes `false` back with a diagnostic.
- **Lifecycle**: each frame notes the `Dialog` nodes whose value is true; after the frame
  the pane opens new ones and closes those no longer wanted (value false, node gone, fell
  out of the tree). A frame cut by the time limit decides nothing. Content is built each time
  the window draws the dialog, with the node's loop variables; its component state is kept
  while open.
- **Interactions**: open by any action that sets the path; close by the close button,
  Escape, a press outside (each writes `false` and runs `onClose`); `dismissible={false}`
  removes those three; Tab cycles inside; focus returns to the opener on close.
- **Stack**: open dialogs are a stack, oldest first; the window closes only its newest, so
  closing one closes those above it and sets their values false. While a `confirm` is open
  above, closing waits for the answer.
- **Edge cases**: a `Dialog` inside a `Dialog` or a `Popover` (`misplaced`); a dialog inside
  `For` (one per row, each with its loop variables); the bound value true at load (opens at
  once; allowed without a reader's action?); the node removed by an edit while open; content
  taller than the window (scrolls; a sticky footer is missing); a `Select` or a `Menu` inside
  (popup above the dialog); streaming content into an open dialog; two views in one window
  each opening a dialog.
- **Tests**: `views-gpui/tests/dialog.rs`; corpus `task-dialog.view` with a `.drag` file.

## V-062 `confirm()`

- **What**: `confirm(text | {title, text, ok, cancel, tone})` gives `Effect::Confirm(Ask)`
  and holds the rest of the list, with its loop variables and `event`, until
  `Runtime::answer(agree)`. One open question per view; a list that asks while one is open is
  an error and runs nothing further. Drawn as the library's alert dialog; a tone of danger,
  warning or success tints the OK button.
- **Interactions**: OK or Enter agrees; Cancel, Escape or the dialog closing any other way
  declines; each dialog answers once. A question whose dialog the host closed is declined on
  the next frame.
- **Edge cases**: two `confirm`s in one list (ask again after the first); `confirm` in
  `onLoad` and `onTick` (allowed; unlocks `call` and `open` after it); `confirm` as the last
  action (validator warning); the asking node removed while the question is open; a question
  over an open `Dialog`; very long text; default focus on Cancel for `danger`?
- **Tests**: `views-gpui/tests/overlay.rs`.

## V-063 Popover

- **What**: a button (`label`, `icon`, `variant`, `size`, `disabled`, `align`) that opens a
  panel of any content, `width` (sm, md, lg), optional `bind`. Open while the bound value is
  true or, without one, while the pane remembers the reader opened it. Does not ask the host.
- **Interactions**: press the button (toggle); Escape; a press outside; each writes the
  value back. Focus moves into the panel and returns to the button.
- **Edge cases**: a `Popover` or `Dialog` inside a `Popover` (`misplaced`; a `Dialog` inside
  is not looked at); a popover inside `For`; near the pane's edge (flips or shifts); the
  button scrolled out of sight while open; fields inside keep their text while open and lose
  it when closed?; a disabled popover whose `bind` is true.
- **Tests**: `views-gpui/tests/menu.rs`; corpus `order-filters.view`.

## V-064 Menu

- **What**: the same button opening the library's dropdown menu. Children: `MenuItem`
  (`label`, `icon`, `tone` default or danger, `checked`, `disabled`, `onClick`) and
  `Divider`, directly or inside `If`, `Else`, `For`. Items are read when the button is drawn.
  Choosing runs `onClick` with the loop variables the item was read with, then closes.
- **Interactions**: press to open; arrows move; Home and End; typing jumps to an item;
  Enter or Space chooses; Escape closes; a press outside closes.
- **Edge cases**: no items (button disabled, opens nothing); every item disabled; items that
  change while the menu is open; a `MenuItem` outside a `Menu` (`misplaced`); a danger item
  with `confirm` first; `checked` as a radio set; 500 items from `For` (scrolls); a divider
  first or last or doubled.
- **Gaps**: submenus; shortcut hints; a context menu on right-press; `checked` groups.

## V-065 Toast (`notify`)

- **What**: `notify(text, tone?)` gives `Effect::Notify`; shown through the window's
  notification list once the window is free: a few words as the title, a sentence as the
  body. Tones info, success, warning, danger; anything else is info. At most 3 per action
  list; text cut to 240 characters. The host is asked first (`Host::notify`).
- **Interactions**: appears, stays for the library's time, can be dismissed; hover pauses?
- **Edge cases**: `notify` in a `Timer` every 0.1 s (flood: needs a per-view rate cap); an
  empty text; a null text; a denied `notify` (nothing shown, a diagnostic); the same text
  twice in a row (collapse?); a toast while a dialog is open (above it).
- **Gaps**: an action button on the toast; duration; a per-view cap over time.

## V-066 Skeleton, spinner, empty text

- **What**: `Skeleton` (`lines`, default 3, or one block of `height`), `Spinner` (`size`,
  `label`), `empty` text on `Table` and `List`. With `request.NAME.pending` and `.error`
  (V-011) these make the loading, empty and error states.
- **Edge cases**: a skeleton in a screenshot (reduced motion: no shimmer); a spinner with no
  label (accessible name); `lines={0}` or 1,000; swapping skeleton to content without the
  page jumping (matching heights is the author's job).

## V-067 Sheet (missing)

- **Wanted**: a panel that slides from an edge of the pane or window, bound to state like
  `Dialog`, modal or not, with a title, a size token and the same close rules.

## V-068 Callout

- **What**: `tone`, `title`, `icon` (overrides the tone's icon), text children.
- **Edge cases**: no title; long text; an expression child; inline tags inside (V-019,
  missing); text is not selectable (V-025 gap); a callout as the error state of a request.

## Interactions in this group

| Interaction | Trigger | Result | Feature |
| --- | --- | --- | --- |
| Rest the pointer | hover a tooltip's child | text appears, leaves on exit or press | V-060 |
| Open a dialog | action sets the bound path | modal opens after the frame; focus moves in | V-061 |
| Close a dialog | close button, Escape, press outside | `false` written, `onClose` runs, focus returns | V-061 |
| Answer a question | OK, Enter / Cancel, Escape | rest of the action list runs or is dropped | V-062 |
| Open a popover or menu | press its button | panel or menu beside the button | V-063, V-064 |
| Choose a menu item | click, Enter | `onClick` runs, menu closes | V-064 |
| Notify | action | toast in the window's list | V-065 |
