# Strategy: overlays and feedback (V-060 to V-068)

References: [../references/06-overlays.md](../references/06-overlays.md). Tests:
[../qa/06-overlays.md](../qa/06-overlays.md).

## Order

1. One layer list for everything that opens (V-061 to V-064 hardening).
2. Notice queue and rate cap (V-065).
3. Dialog footer and independent close (V-061 gaps).
4. Menu additions: submenus, shortcut hints, radio groups, context menu (V-064).
5. `Sheet` (V-067).

## One layer list

Today the pane keeps a dialog stack (`dialog.rs`), remembered popovers (`menu.rs`) and one
open question (`overlay.rs`) apart from each other, and the library keeps its own popups for
selects, menus and date pickers. Every reference keeps one ordered list (R-06-05) so that:

- Escape closes exactly the topmost thing;
- a press outside closes the topmost thing and is not delivered underneath;
- focus is trapped in the topmost modal and returns to where it came from, level by level;
- closing a lower layer closes those above it, in order, each writing its bound value.

**Do**: a `Layers` record in the pane: entries `{ kind: Dialog | Popover | Menu | Question,
node, inst, opener_focus }` in open order. `dialog.rs`, `menu.rs` and `overlay.rs` push and
pop through it; the existing rules ("closing one closes those above", "closing waits while a
question is open above") become properties of the list instead of special cases. Library
popups (select, date) stay the library's, but the pane asks the library whether one is open
before treating Escape as its own.

**Keep**: a frame cut by the time limit decides nothing (the list is only changed after a
whole frame).

## V-060 Tooltip

- Show on keyboard focus as well as hover (R-06-02); hide on Escape and on press.
- State the delay as a motion token; a second tooltip shown within the skip window opens at
  once (R-06-01).
- A tooltip never holds interactive content; the validator rejects controls inside the
  tooltip's own text (it has only `text`, so this holds by construction; keep it so).
- Validator hint: a `Tooltip` whose child is not focusable is unreachable by keyboard; hint
  to put it on a control.

## V-061 Dialog

- **Footer**: `<DialogFooter>` child that stays in place while the content scrolls
  (parity gap); the library's dialog has the part (R-06-08).
- **Independent close**: with the layer list, closing a lower dialog while a higher one is
  open remains "close above first"; state that as the rule instead of a limitation, since
  every reference does the same (R-06-07).
- **Initial focus**: the first field, else the first button; `autofocus` on a child
  overrides. Return focus to the opener when it still exists, else to the view.
- **Open at load**: a `Dialog` whose value starts true opens without a reader's action.
  Allow it (the host is asked through `Host::dialog` anyway) but only for the first frame of
  a view the reader opened; a view streamed into a chat should not throw a modal over the
  window unasked. Add `Host::dialog` context: `reader_started: bool`.
- **Streaming into an open dialog** works by construction (content is built each draw);
  keep a test.
- **Size**: `size` tokens; a `full` size is not offered (a view is not an application
  window).

## V-062 `confirm()`

- Default focus on Cancel and no outside-press dismissal for `tone="danger"` (R-06-10).
- Queue instead of error: a list that asks while a question is open is an error today.
  Keep it an error for the same list, but let a different reader-started list wait in a
  queue of at most 3; `onTick` and `onLoad` lists never queue behind a reader's question
  (they are dropped with a diagnostic), so a timer cannot stack prompts.
- Validator: `confirm` text over 240 characters is cut like a notice; warn.

## V-063 Popover

- Position against the window, flip then shift then cap the height (R-06-03, R-06-13).
- Focus moves in on open and back on close; not trapped (non-modal), so Tab past the last
  control closes it.
- **State of fields inside**: kept while open (as today). On close, state bound to `local`
  stays (it is the view's state); renderer state (an unsaved caret) is dropped. Document it.
- `bind` true while `disabled`: closed, and the value is written back false with a
  diagnostic, as a refused dialog does.

## V-064 Menu

- Add, in this order, all mapped to the library's menu (R-06-18):
  1. `shortcut` on `MenuItem`: display only until V-082 gives `onKey`.
  2. `MenuGroup label` and `MenuRadio bind options`: checked groups without hand-written
     `checked` formulas.
  3. `Menu` inside `Menu` as a submenu (depth limit 3).
  4. `ContextMenu` wrapping any child: opens at the pointer on right-press and on the
     context-menu key; same children as `Menu`.
- Items are read when the button is drawn; when they change while open, re-read on the next
  frame and keep the highlighted index if its node still exists.
- A menu with every item disabled still opens (so a reader can see why); only an empty one
  is disabled.

## V-065 Toast (`notify`)

- **Queue and cap** (R-06-20): the pane keeps a queue; at most 3 visible; later ones wait;
  identical text and tone within 2 s of host time collapse into one with a count. A per-view
  budget (10 per minute of host time) drops the rest with one diagnostic. The cap per action
  list stays.
- **Action button**: `notify(text, tone, { label, do })` where `do` is an action list with
  reader standing when pressed (it is a press).
- **Announce** politely, assertively for `danger` (R-06-21), once V-094 exists.
- **Lists the reader did not start** may notify (as today) but count double against the
  budget.

## V-066 Skeleton, spinner, empty

- `empty` on `Table` and `List` should accept children as well as text
  (`<Empty title icon>` with an action), mapping to the library's empty state (R-06-23).
- Reduced motion (V-095): the shimmer stops; headless shots already ask for it.
- Validator hint: a `query` in `onLoad` with no reader of `request.NAME.pending` or
  `.error` anywhere in the view ("the reader will see nothing while this loads").

## V-067 Sheet

- The `Dialog` mechanism with another surface: `<Sheet bind side="right|left|bottom"
  size title dismissible onClose>`, on the layer list, host asked through the same
  `Host::dialog` with a kind. Modal by default; `modal={false}` keeps the view usable
  beside it (then it is not a focus trap and outside presses do not close it).

## V-068 Callout

- Inline tags and expressions inside (V-019), selectable text (V-025), an optional
  `<Button>` child as an action, `dismissible` with a bound flag.

## Risks

- The layer list touches three renderer files and the library boundary; land it behind the
  existing tests (`tests/dialog.rs`, `menu.rs`, `overlay.rs`) unchanged, then add cases.
- A queue of questions must never let a view trap a reader: Escape always answers "no", and
  the host can clear the queue.
