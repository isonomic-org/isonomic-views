# QA plan: overlays and feedback (V-060 to V-068)

Conventions: [README.md](README.md). Every UI case runs three ways in. Fixtures: `DLG` is
`corpus/task-dialog.view`, `FILT` is `corpus/order-filters.view`, `ACT` is
`corpus/file-actions.view`.

## V-060 Tooltip

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-060-01 | UI | Rest the pointer on the child for the delay (advance the fixture clock). | The text appears near the child; before the delay nothing shows. |
| Q-060-02 | UI | Move away. | Hidden. |
| Q-060-03 | UI | Press the child while shown. | Hidden; the child's `onClick` runs. |
| Q-060-04 | UI | Tab to a button inside a `Tooltip`. | Wanted: shown on keyboard focus; Escape hides it without closing anything else. Record today's behaviour. |
| Q-060-05 | UI | A disabled button inside a `Tooltip`. | Still shows. |
| Q-060-06 | UI | Text of 400 characters; text with a line break; empty text; null. | Wraps to a maximum width; break collapsed; nothing shown for empty and null. |
| Q-060-07 | UI | Child at each corner of the window. | The tooltip stays inside the window. |
| Q-060-08 | UI | `text={local.n}` changing while shown. | Updates in place. |
| Q-060-09 | UI | A tooltip in a `For` row; the row is removed while shown. | The tooltip goes with it. |
| Q-060-10 | UI | Scroll the `ScrollArea` holding the child while shown. | Hidden or follows; never left behind. |
| Q-060-11 | UI | `Tooltip` around a `Tooltip`. | One shows (the inner), or `invalid-child`: as documented. |

## V-061 Dialog

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-061-01 | UI | `DLG`: press the button that sets the bound path. | After the frame the dialog is open over the window; the view's layout did not change (it takes no room). |
| Q-061-02 | UI | Title, description, each `size`. | Drawn; widths differ by token. |
| Q-061-03 | UI | Close button; Escape; press on the dimmed area. | Each closes it, writes `false`, runs `onClose` once. |
| Q-061-04 | UI | `dismissible={false}`. | None of the three closes it; an action setting the path false does. |
| Q-061-05 | UI | A button inside sets the path false. | Closes; `onClose` does not run (the reader did not close it) or runs, as documented. |
| Q-061-06 | UI | A `TextField` inside bound to `local.name`: type, close, reopen. | State kept (it is view state); the field shows it. |
| Q-061-07 | UI | Open; Tab through every control and past the last. | Focus cycles inside the dialog. |
| Q-061-08 | UI | Open from a button; close. | Focus returns to that button. |
| Q-061-09 | UI | Host refuses (`DenyAll`). | Not opened; `false` written back; `host-denied` on the node. |
| Q-061-10 | UI | A `Dialog` inside `For each={shared.rows}`; open row 2's. | The content sees row 2's `item`; a `bind={item.title}` field writes row 2. |
| Q-061-11 | UI | With row 2's dialog open, an action removes row 2. | The dialog closes; no write to a missing row; no panic. |
| Q-061-12 | UI | Dialog A open; a button in it opens dialog B; close A by an action. | B closes first, then A; both values false. |
| Q-061-13 | UI | Dialog open; `confirm` question opened from inside; set the dialog's path false while the question is open. | The dialog closes only after the answer. |
| Q-061-14 | UI | Edit the source to delete the `Dialog` node while open. | Closes; no write back to a path (the node is gone). |
| Q-061-15 | UI | The `If` around the `Dialog` turns false while open. | Closes ("fell out of the tree"). |
| Q-061-16 | UI | A frame cut short by the time limit while the value turned true. | Nothing decided; the next whole frame opens it. |
| Q-061-17 | UI | Stream more children into the open dialog. | They appear; typed text in the dialog's fields is kept. |
| Q-061-18 | UI | Content taller than the window. | The content scrolls; title and close button stay reachable. |
| Q-061-19 | UI | `Select`, `DatePicker`, `Menu` and `Tooltip` inside. | Their popups draw above the dialog and close with their own Escape first. |
| Q-061-20 | UI | Bound value true at load. | Documented (opens, or needs a reader's action). |
| Q-061-21 | U | `Dialog` in `Dialog`; `Dialog` in `Popover`; no `bind`; `bind` to a non-boolean. | `misplaced`; `misplaced`; `missing-prop`; `bad-bind`. |
| Q-061-22 | S | `DLG` with its `.drag` file in both themes. | The dim covers the whole window; looked at. |
| Q-061-23 | UI | Two panes in one window each open a dialog. | Each closes its own; the stack order is by opening time. |

## V-062 `confirm()`

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-062-01 | U | `confirm("Delete?"); remove(shared.items, 0)`; answer yes. | The item is removed. Answer no: nothing after runs. |
| Q-062-02 | U | The record form with `title`, `text`, `ok`, `cancel`, `tone`. | The `Ask` carries all five. |
| Q-062-03 | U | `confirm("a"); confirm("b"); set(local.x, 1)`. | The second question after the first yes; `x` set after the second yes. |
| Q-062-04 | U | A second list asks while one question is open. | Error; that list runs nothing further; the open question is unaffected. |
| Q-062-05 | UI | OK; Enter; Cancel; Escape; the host closes the dialog. | Agree; agree; decline; decline; declined on the next frame. Each answers once. |
| Q-062-06 | UI | `tone="danger"`. | The OK button is in the danger tone. Record where focus starts (wanted: Cancel) and whether an outside press dismisses (wanted: no). |
| Q-062-07 | U | Inside `For`, `onClick={confirm("Delete " + item.name + "?"); remove(shared.items, index)}`; agree. | The text names the row; the right row is removed even if the list changed order in between? Record. |
| Q-062-08 | U | `onChange={confirm("Sure?"); set(local.saved, event)}`. | `event` is intact after the answer. |
| Q-062-09 | U | Host refuses `confirm`. | None of the later actions run. |
| Q-062-10 | U | The asking node is removed while the question is open; answer yes. | No panic; documented (the rest runs against state, or is dropped). |
| Q-062-11 | U | Text of 5,000 characters; empty; null. | Cut; a default question or refused, as documented. |
| Q-062-12 | UI | A question over an open `Dialog`. | The question is on top; Escape answers the question only. |

## V-063 Popover

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-063-01 | UI | `FILT`: press the button. | The panel opens beside the button; pressing again closes it. |
| Q-063-02 | UI | Escape; press outside. | Closes; with `bind`, `false` is written. |
| Q-063-03 | UI | With `bind={local.open}`, an action sets it true, then false. | Opens, closes. |
| Q-063-04 | UI | Without `bind`: open, redraw ten frames, apply an unrelated edit. | Stays open. |
| Q-063-05 | UI | Fields inside: type, close, reopen. | Bound state kept. |
| Q-063-06 | UI | `width` sm, md, lg; `align` start, end. | Widths by token; the panel lines up with the named edge. |
| Q-063-07 | UI | The button at each window corner; a panel taller than the space below. | Flips or shifts; never leaves the window; scrolls inside if needed. |
| Q-063-08 | UI | `disabled`. | Opens nothing; arrow cursor. |
| Q-063-09 | UI | A popover in each row of a `For`; open row 3's. | Only that one opens; content sees row 3's `item`. |
| Q-063-10 | UI | Open; scroll the view so the button leaves the pane. | Closes or follows; never floats alone. |
| Q-063-11 | UI | Focus on open and close. | Moves into the panel; returns to the button. |
| Q-063-12 | U | `Popover` in `Popover`; `Dialog` in `Popover`. | `misplaced`; the dialog is not looked at. |
| Q-063-13 | UI | Does not ask the host (`DenyAll`). | Opens. |

## V-064 Menu

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-064-01 | UI | `ACT`: press the button; choose an item. | Its `onClick` runs once; the menu closes. |
| Q-064-02 | UI | Arrow down and up; Home; End; type a letter; Enter; Space; Escape. | Moves; first; last; jumps to the item; chooses; chooses; closes with no action. |
| Q-064-03 | UI | Items with `icon`, `checked`, `disabled`, `tone="danger"`; a `Divider`. | Each look shows; a disabled item is skipped by arrows and ignores clicks. |
| Q-064-04 | UI | Items inside `If`, `Else` and `For`. | Expanded in order; an item from `For` runs with its row's `item`. |
| Q-064-05 | UI | No items; all items hidden by `If`. | The button is disabled and opens nothing. |
| Q-064-06 | UI | `align="end"`. | The menu's far edge lines up with the button's. |
| Q-064-07 | UI | A danger item with `onClick={confirm("Delete?"); call("delete")}`. | The menu closes, the question shows, agreeing calls the host. |
| Q-064-08 | UI | 500 items from `For`. | The menu scrolls; opening stays inside a frame budget. |
| Q-064-09 | UI | State changes the items while the menu is open. | No crash; documented (re-read or stale until reopened). |
| Q-064-10 | U | `MenuItem` outside `Menu`; a `Button` inside `Menu`. | `misplaced`; `invalid-child`. |
| Q-064-11 | UI | Dividers first, last and doubled. | Collapsed or drawn as written: recorded. |
| Q-064-12 | S | `ACT` with its `.drag` file, both themes. | Looked at. |

## V-065 Toast

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-065-01 | U | `notify("Saved")`; `notify("Saved", "success")`; `notify("x", "loud")`. | `Effect::Notify` with info, success, info. |
| Q-065-02 | U | Four `notify` in one list; a 300-character text. | Three effects and a diagnostic; text cut to 240. |
| Q-065-03 | UI | Press a button that notifies. | The toast is in the window's notification list in the next free frame; a short text is the title, a sentence the body. |
| Q-065-04 | UI | Host refuses `notify`. | Nothing shown; a diagnostic. |
| Q-065-05 | UI | `notify` from `onLoad` and from `onTick`. | Allowed and shown. |
| Q-065-06 | UI | `Timer every={0.1} onTick={notify("tick")}` for 10 s of fixture time. | Today: 100 toasts. Wanted: 3 visible, a queue, a budget with one diagnostic. |
| Q-065-07 | UI | The same text twice within a second. | Wanted: one toast with a count. |
| Q-065-08 | UI | A toast while a dialog is open; while a question is open. | Visible above the dialog; does not steal focus. |
| Q-065-09 | U | `notify(null)`, `notify("")`, `notify(5)`. | Nothing shown for null and empty; `5` shown as text. |

## V-066 Skeleton, spinner, empty text

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-066-01 | UI | `Skeleton` default; `lines={1}`; `lines={0}`; `lines={1000}`; `height="lg"`. | Three lines; one; nothing or one; bounded; one block. |
| Q-066-02 | UI | `Spinner` sizes; `label`. | Drawn; the label beside it. |
| Q-066-03 | UI | `Table rows={[]} empty="No orders"`; `List items={[]} empty="Nothing yet"`; no `empty`. | The text shows; with none, an empty table draws headers only (or as documented). |
| Q-066-04 | UI | The full loading pattern: `onLoad={query("orders", local.rows)}` with `If request.orders.pending` skeleton, `Else when request.orders.error` callout, `Else` table. Hold, then settle; hold, then fail. | Skeleton, then table; skeleton, then callout with the message. |
| Q-066-05 | S | `corpus/loading-states.view`, both themes, reduced motion. | The shimmer is still; looked at. |

## V-067 Sheet (missing) and V-068 Callout

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-067-01 | UI | `<Sheet bind side="right">`: set the path true; Escape. | Wanted: slides in from the right over the pane; closes, writes `false`, runs `onClose`. |
| Q-067-02 | UI | `modal={false}`. | Wanted: the view beside it stays usable; outside presses do not close it. |
| Q-068-01 | UI | Each tone; `title`; `icon`; no title. | The tone's colours and icon; the override icon; body only. |
| Q-068-02 | UI | `{expression}` child; 2,000 characters. | Shown; wraps. |
| Q-068-03 | UI | Drag-select across a callout. | Today: its text is skipped (gap). Wanted: selected and copied. |
| Q-068-04 | U | `<Strong>` inside a `Callout`. | Today: `invalid-child` (V-019). Wanted: bold. |

## Decisions needed

- Q-060-11, Q-061-05, Q-061-20, Q-062-07, Q-062-10, Q-062-11, Q-064-09, Q-064-11.
