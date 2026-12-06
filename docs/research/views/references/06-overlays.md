# References: overlays and feedback (V-060 to V-068)

Paths checked against each repository's default branch on 6 December 2026; `isonomic-ui`
paths are in the sibling checkout at `UI_REF`.

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-06-01 | V-060 | radix-ui/primitives | `packages/react/tooltip/src/tooltip.tsx` | Open delay, skip-delay when moving between neighbours, a safe area so the pointer can travel to the tooltip, close on press and on Escape. |
| R-06-02 | V-060 | adobe/react-spectrum | `packages/react-aria/src/tooltip/useTooltipTrigger.ts` | Show on keyboard focus but not on pointer focus; one tooltip at a time with a global warm-up. |
| R-06-03 | V-060 | floating-ui/floating-ui | `packages/core/src/computePosition.ts`, `packages/core/src/middleware/flip.ts`, `packages/core/src/middleware/shift.ts` | Placement, flip and shift against a boundary: the rules every popup here should follow at the pane's and window's edges. |
| R-06-04 | V-060 | isonomic-ui | `crates/base/src/tooltip.rs`, `crates/extra/src/explained_tooltip.rs` | The library's tooltip. |
| R-06-05 | V-061 | radix-ui/primitives | `packages/react/dialog/src/dialog.tsx`, `packages/react/focus-scope/src/focus-scope.tsx`, `packages/react/dismissable-layer/src/dismissable-layer.tsx` | Modal dialog anatomy: focus moved in and trapped, returned on close; layers that know which is topmost so Escape and outside presses close one at a time. |
| R-06-06 | V-061 | adobe/react-spectrum | `packages/react-aria/src/overlays/useModalOverlay.ts`, `packages/react-aria/src/overlays/usePreventScroll.ts`, `packages/react-aria/src/focus/FocusScope.tsx` | Hiding the rest of the page from assistive technology while a modal is open, and focus containment with restore. |
| R-06-07 | V-061 | focus-trap/focus-trap | `index.js` | The trap by itself: initial focus, return focus, nested traps that pause each other. The stack rule for dialogs over dialogs. |
| R-06-08 | V-061 | isonomic-ui | `crates/component/src/dialog/dialog.rs`, `crates/base/src/focus_trap.rs` | The library's dialog and focus trap that `dialog.rs` drives. |
| R-06-09 | V-061 | zed-industries/zed | `crates/ui/src/components/modal.rs` | A modal layer in the framework with header, sections and footer parts. |
| R-06-10 | V-062 | radix-ui/primitives | `packages/react/alert-dialog/src/alert-dialog.tsx` | An alert dialog differs from a dialog: no outside-press dismissal, focus starts on the cancel button, a title and description are required. |
| R-06-11 | V-062 | isonomic-ui | `crates/base/src/alert_dialog.rs`, `crates/extra/src/permission_prompt.rs` | The library's alert dialog behind `confirm`. |
| R-06-12 | V-063 | radix-ui/primitives | `packages/react/popover/src/popover.tsx`, `packages/react/popper/src/popper.tsx` | Non-modal popover: focus moves in but is not trapped, closes on outside press and Escape, anchored with collision handling. |
| R-06-13 | V-063 | adobe/react-spectrum | `packages/react-aria/src/overlays/usePopover.ts`, `packages/react-aria/src/overlays/calculatePosition.ts` | Positioning with an arrow and a maximum height from the space available, so content scrolls instead of leaving the window. |
| R-06-14 | V-063 | isonomic-ui | `crates/base/src/popover.rs`, `crates/base/src/popup.rs`, `crates/base/src/positioner.rs` | The library's popover, popup and positioner. |
| R-06-15 | V-063 | zed-industries/zed | `crates/gpui/src/elements/anchored.rs`, `crates/ui/src/components/popover_menu.rs` | The framework's anchored element (fit to the window, snap to edges) and a menu button built on it. |
| R-06-16 | V-064 | radix-ui/primitives | `packages/react/menu/src/menu.tsx`, `packages/react/dropdown-menu/src/dropdown-menu.tsx`, `packages/react/context-menu/src/context-menu.tsx` | Menu behaviour: typeahead, submenus with a pointer grace area, checkbox and radio items, a context menu opened at the pointer. |
| R-06-17 | V-064 | adobe/react-spectrum | `packages/react-aria/src/menu/useMenu.ts`, `packages/react-aria/src/menu/useMenuItem.ts`, `packages/react-aria/src/menu/useSubmenuTrigger.ts` | Menu item roles and keyboard, shortcut text as a description, submenu open and close keys by direction. |
| R-06-18 | V-064 | isonomic-ui | `crates/component/src/menu/popup_menu.rs`, `crates/component/src/menu/context_menu.rs` | The library's popup and context menus; submenus and shortcut hints exist there. |
| R-06-19 | V-064 | zed-industries/zed | `crates/ui/src/components/context_menu.rs` | A native menu with keybinding hints, toggles, separators and submenus. |
| R-06-20 | V-065 | emilkowalski/sonner | `src/index.tsx`, `src/state.ts` | Toasts as a queue: stacking with a visible limit, pause on hover and when the window is hidden, an action button, a promise form (loading then success or error), swipe to dismiss. |
| R-06-21 | V-065 | radix-ui/primitives | `packages/react/toast/src/toast.tsx` | Accessibility of toasts: a live region with polite or assertive announcements, a hotkey to jump to the region, pause while focused. |
| R-06-22 | V-065 | isonomic-ui | `crates/base/src/toast.rs`, `crates/component/src/notification.rs`, `crates/extra/src/notice_stack.rs` | The library's toast and notification list. |
| R-06-23 | V-066 | isonomic-ui | `crates/component/src/skeleton.rs`, `crates/component/src/spinner.rs`, `crates/component/src/empty.rs`, `crates/component/src/loading_overlay.rs` | The library's skeleton, spinner, empty state and loading overlay; `empty` text could map to the empty component. |
| R-06-24 | V-066 | TanStack/table | `packages/table-core/src/core/table/constructTable.ts` | Contrast: a headless table leaves loading and empty states to the caller, as we do with `request`. |
| R-06-25 | V-067 | emilkowalski/vaul | `src/index.tsx`, `src/use-snap-points.ts` | A drawer with drag to dismiss and snap points. |
| R-06-26 | V-067 | isonomic-ui | `crates/base/src/sheet.rs`, `crates/component/src/sheet.rs` | The library has a sheet: V-067 is the `Dialog` mechanism with another surface. |
| R-06-27 | V-068 | isonomic-ui | `crates/component/src/alert.rs` | The library's alert behind `Callout`. |
| R-06-28 | V-068 | zed-industries/zed | `crates/ui/src/components/callout.rs`, `crates/ui/src/components/banner.rs` | Callout and banner with severity, an icon, and action buttons. |

## Reading notes

- **Layers** (R-06-05): every reference keeps one ordered list of open layers and gives
  Escape and outside presses to the top one only. Our dialog stack does this for dialogs;
  popovers, menus, selects and the `confirm` question should be in the same list so "Escape
  closes one thing" holds everywhere.
- **Alert dialog defaults** (R-06-10): initial focus on Cancel and no outside-press
  dismissal. Check what the library's alert dialog does for `tone="danger"` (Q-062-06).
- **Toast queues** (R-06-20): a visible limit plus a queue is the answer to a `notify`
  flood; the runtime's cap per action list does not bound a `Timer`.
- **Positioning** (R-06-03, R-06-13): flip, then shift, then cap the height. A popup must
  never leave the window, and the pane is not its boundary: the window is.
