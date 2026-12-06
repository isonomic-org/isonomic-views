# Status: parity step 2

The entries of 29 November 2026 for parity step 2 (overlays and feedback), newest first,
moved out of [status.md](status.md) to keep both files under the size limit. Every deviation
from the brief is stated here.

## 2026-11-29 · Component library pin 5c64ff5 (#45)

`UI_REF` moves from `a209149` to `5c64ff5`. Two limits of text selection recorded below are
gone: a copy has one line break after a `Markdown` block, not an empty line, and a drag
straight down the blank edge beside the text selects the lines it passes. The selection test
covers both. No screenshot changed (all 120 compared byte for byte).
## 2026-11-29 · Popover and Menu (#43)

Parity step 2c.

- Catalog: `Menu` (a button that opens a menu) with `MenuItem` children (`label`, `icon`,
  `tone`, `checked`, `disabled`, `onClick`) and `Divider` between them; items may stand in
  `If` and `For`. `Popover` (a button that opens a panel of view content) with an optional
  `bind`. Both take `label`, `icon`, `variant`, `size`, `disabled` and `align`.
- Validator: a `MenuItem` outside a `Menu`, anything else inside one, a `Popover` inside a
  `Popover` and a `Dialog` inside a `Popover` are reported.
- Renderer (`menu.rs`): the library's dropdown menu and popover on the library's button, so
  cursors, hover, pressed state, arrow keys, Enter and Escape are the library's. Choosing an
  item runs its actions with the loop variables of its row. A popover's content is built by
  the pane while it is open and keeps its component state.
- New corpus views `file-actions` and `order-filters`, shot with the popup open.

Deviations from the brief in #43:
- Neither asks the host: like a `Select`'s list, the popup belongs to its button. `Dialog`,
  `notify` and `confirm`, which cover the window, still do.
- The button is described by props (`label`, `icon`, ...), not given as a child element.
- A menu's items are read when its button is drawn; a menu that is open does not change
  until it is opened again.
- No submenus, keyboard shortcut hints or context (right-press) menus yet.

## 2026-11-29 · Dialog bound to state (#41)

Parity step 2b.

- Catalog: `Dialog` with a required `bind`, `title`, `description`, `size`, `dismissible` and
  `onClose`. A `Dialog` inside a `Dialog` is `misplaced`.
- Runtime: `Host::dialog` denies by default; `Runtime::open_dialog` asks it, and a refusal
  writes `false` back and leaves a diagnostic.
- Renderer (`dialog.rs`): the library's dialog on the window, filled by the pane with the
  node's content. The reader closing it writes `false` and runs `onClose`. State of the
  content is kept while it is open, also in a loop. A node that is edited away or falls out
  of the tree closes its dialog.
- New corpus view `task-dialog`.

Deviations from the brief in #41:
- The window can only close its newest dialog. Closing a dialog closes the ones the pane
  opened above it, and if the host opened a dialog of its own above the view's, that one is
  closed instead. Closing one by identity needs a change in the library.
- A `Dialog` inside the content of another is not opened at all (the validator rejects it).
- The description is drawn as the first line of the content, not in the dialog's header.

## 2026-11-29 · Markdown joins the text selection

`UI_REF` moves from `881f9dc` to `a209149`. The library can now number text from outside by
where it paints, together with its own text views.

- Renderer (`select.rs`): `Selectable` registers from paint in paint order, and no longer
  carries the renderer's own count; `ViewPane` drops its reading counter.
- `Markdown` is selectable again and takes its place between the text around it: one drag
  runs through `Text`, `Markdown` and `Text`, and copy gives them in that order.
- No screenshot changed with the new library commit (all 114 compared byte for byte).

This removes the deviation recorded under "Selecting and copying text (#34)" below. What is
left: the library ends a Markdown block with its own line break, so a copy has an empty line
after it.

## 2026-11-29 · Notify and confirm actions (#38)

Parity step 2a, the first part of overlays and feedback.

- Runtime: `notify(text, tone?)` and `confirm(text | {title, text, ok, cancel, tone})`.
  `confirm` holds the rest of the action list until `Runtime::answer`; the list keeps its loop
  variables and `event`. `Host::notify` and `Host::confirm` deny by default; a refused
  `confirm` runs nothing after it. At most 3 notifications per list, 240 characters each, one
  open question per view.
- Validator (`validate/actions.rs`): both actions, a tone constant outside the list
  (`bad-value`), an unknown field of `confirm`, and a `confirm` that nothing follows
  (warning). Every action's argument count is now checked (`bad-action`).
- Renderer (`overlay.rs`): a notification in the window's list; the question as an alert
  dialog. Enter agrees; Cancel, Escape or any other close declines.
- Screenshots can be taken after a press with the window at a fixed height
  (`<name>.drag`). New corpus views `team-members` and `profile-saved`.

Deviations from the brief in #38:
- The caps are constants in `views-runtime` (`MAX_NOTICES`, `MAX_NOTICE_CHARS`,
  `MAX_LABEL_CHARS`), not fields of `Limits`, so the stored form of `Limits` is unchanged.
- The library's alert dialog does not close on a press outside it, so that way of declining
  does not exist.
- A notification past the cap is dropped without a diagnostic.
