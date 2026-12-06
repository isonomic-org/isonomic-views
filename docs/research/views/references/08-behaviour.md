# References: behaviour (V-076 to V-090)

Paths checked against each repository's default branch on 6 December 2026; `isonomic-ui`
paths are in the sibling checkout at `UI_REF`.

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-08-01 | V-076 | adobe/react-spectrum | `packages/react-aria/src/interactions/usePress.ts` | One press model for mouse, touch, keyboard and assistive technology: press start, press end, cancel on drag off, no double firing. |
| R-08-02 | V-076 | alpinejs/alpine | `packages/alpinejs/src/directives/x-on.js`, `packages/alpinejs/src/directives/x-model.js` | Declarative events and two-way binding written in attributes, with modifiers (debounce, once, key names): the closest web relative of event props and `bind`. |
| R-08-03 | V-076 | vuejs/petite-vue | `src/directives/on.ts`, `src/directives/model.ts` | The same in a few hundred lines. |
| R-08-04 | V-077 | microsoft/AdaptiveCards | `schemas/src/actions/Action.Execute.json`, `schemas/src/actions/Action.ShowCard.json` | A closed set of declarative actions with host-side execution. |
| R-08-05 | V-077 | google/A2UI | `specification/proposals/user_initiated_functions.md` | A proposal on which functions a document may run only after a user's gesture: the same question our standing rule answers. |
| R-08-06 | V-077 | immerjs/immer | `src/core/proxy.ts` | Path writes on an immutable tree with structural sharing: what `set(shared.a.b, v)` should cost. |
| R-08-07 | V-078 | alpinejs/alpine | `packages/alpinejs/src/directives/x-init.js` | Run-once initialisation declared on an element. |
| R-08-08 | V-079 | isonomic-ui | `crates/component/src/time/utils.rs` | Time helpers in the library. |
| R-08-09 | V-079 | zed-industries/zed | `crates/gpui/src/elements/animation.rs` | How the framework asks for frames over time; a timer must schedule through the same path. |
| R-08-10 | V-080 | sveltejs/svelte | `packages/svelte/src/internal/client/dom/blocks/each.js`, `packages/svelte/src/internal/client/dom/blocks/if.js` | Keyed each blocks and if blocks that keep or destroy branch state. |
| R-08-11 | V-080 | solidjs/solid | `packages/signals/src/core/owner.ts` | Ownership: state created under a branch is disposed with it. The rule behind "state for instances not rendered is dropped". |
| R-08-12 | V-080 | leptos-rs/leptos | `reactive_stores/src/keyed.rs` | Keyed list fields in Rust: per-item subscriptions that survive reordering. |
| R-08-13 | V-081 | vuejs/core | `packages/compiler-core/src/transforms/vIf.ts` | Sibling `v-if` / `v-else-if` / `v-else` chains: adjacency rules, comments and whitespace between branches, and the error for an orphan else. |
| R-08-14 | V-082 | zed-industries/zed | `crates/gpui/src/key_dispatch.rs`, `crates/gpui/src/keymap/binding.rs`, `crates/gpui/src/platform/keystroke.rs` | Key dispatch through the focus tree with contexts and a keystroke grammar (`cmd-k`): the vocabulary and the bubbling order to reuse. |
| R-08-15 | V-082 | adobe/react-spectrum | `packages/react-aria/src/interactions/useHover.ts`, `packages/react-aria/src/interactions/useKeyboard.ts`, `packages/react-aria/src/focus/useFocusRing.ts` | Hover that ignores emulated mouse events after touch; focus-visible only for keyboard. |
| R-08-16 | V-082 | alpinejs/alpine | `packages/alpinejs/src/utils/on.js` | Key modifiers in an attribute (`.enter`, `.cmd.k`, `.window`, `.prevent`). |
| R-08-17 | V-083 | clauderic/dnd-kit | `packages/dom/src/core/sensors/keyboard/KeyboardSensor.ts`, `packages/react/src/sortable/useSortable.ts`, `packages/dom/src/sortable/plugins/OptimisticSortingPlugin.ts` | Sortable lists with pointer and keyboard sensors and optimistic reordering during the drag. |
| R-08-18 | V-083 | atlassian/pragmatic-drag-and-drop | `packages/core/src/adapter/element-adapter.ts`, `packages/live-region/src/index.tsx` | A drag core that reports "source, location, target" data and leaves rendering to the caller, plus the announcements a keyboard reorder needs. |
| R-08-19 | V-083 | SortableJS/Sortable | `src/Sortable.js`, `plugins/AutoScroll/AutoScroll.js` | Auto-scroll near edges and swap thresholds that stop flicker. |
| R-08-20 | V-083 | adobe/react-spectrum | `packages/react-aria/src/dnd/useDraggableCollection.ts`, `packages/react-aria/src/dnd/useDroppableCollection.ts` | Fully keyboard and screen-reader operable drag and drop of list items, with drop positions before, after and on. |
| R-08-21 | V-083 | isonomic-ui | `crates/base/src/dock/drag.rs`, `crates/base/src/auto_scroll.rs` | Drag handling and auto-scroll in the library. |
| R-08-22 | V-083 | slint-ui/slint | `internal/core/items/drag_n_drop.rs` | Drag and drop items in a declarative Rust UI language. |
| R-08-23 | V-084 | mdx-js/mdx | `packages/mdx/lib/core.js` | Components defined beside the content that uses them. |
| R-08-24 | V-084 | slint-ui/slint | `internal/compiler/parser.rs`, `internal/core/item_tree.rs` | Components declared in markup with typed properties and instantiated by tag, compiled to an item tree. |
| R-08-25 | V-084 | DioxusLabs/dioxus | `packages/rsx/src/rsx_call.rs` | Markup that calls user components with props and children. |
| R-08-26 | V-085 | isonomic-ui | `crates/base/src/nav_stack.rs`, `crates/base/src/history.rs` | The library's navigation stack and history: `Pages` maps here. |
| R-08-27 | V-086 | isonomic-ui | `crates/component/src/clipboard.rs` | The library's copy button with a "copied" state. |
| R-08-28 | V-087 | motiondivision/motion | `packages/framer-motion/src/components/AnimatePresence/index.tsx`, `packages/framer-motion/src/utils/reduced-motion/use-reduced-motion.ts`, `packages/motion-dom/src/animation/JSAnimation.ts` | Exit animations for removed children (kept until done), reduced-motion handling, interruptible animations. |
| R-08-29 | V-087 | formkit/auto-animate | `src/index.ts` | Add, remove and move animations for any list with no configuration: measure before, measure after, animate the difference. The level of effort an author should need here: none. |
| R-08-30 | V-087 | isonomic-ui | `crates/base/src/motion/presence.rs`, `crates/base/src/motion/timing.rs`, `crates/base/src/motion/stagger.rs`, `crates/base/src/reduce_motion.rs` | The library's presence, timing tokens, stagger and reduced-motion switch. |
| R-08-31 | V-087 | emilk/egui | `crates/egui/src/animation_manager.rs` | Value animation keyed by ID in a native UI: animate a number towards its target each frame. |
| R-08-32 | V-088 | google/cel-spec | `doc/extensions/strings.md` | A specified set of string functions with exact edge-case behaviour. |
| R-08-33 | V-088 | handsontable/hyperformula | `hyperformula/src/interpreter/plugin/TextPlugin.ts` | Spreadsheet text functions (`PROPER`, `MID`, `SUBSTITUTE`, `REPT`) and their limits. |
| R-08-34 | V-089 | date-fns/date-fns | `pkgs/core/src/format/index.ts`, `pkgs/core/src/addMonths/index.ts` | Format tokens (the same Unicode patterns we use) and month arithmetic clamped to the month end. |
| R-08-35 | V-089 | adobe/react-spectrum | `packages/@internationalized/date/src/CalendarDate.ts`, `packages/@internationalized/date/src/manipulation.ts` | Calendar dates without a time zone, arithmetic and comparison rules. |
| R-08-36 | V-090 | formatjs/formatjs | `packages/intl-numberformat/core.ts`, `packages/intl-relativetimeformat/index.ts`, `packages/intl-pluralrules/index.ts`, `packages/icu-messageformat-parser/parser.ts` | Number, relative time and plural rules from locale data, in portable code. |
| R-08-37 | V-090 | moment/luxon | `src/zones/IANAZone.js`, `src/impl/formatter.js`, `src/duration.js` | Named zones with daylight saving, pattern formatting and durations. |
| R-08-38 | V-090 | date-fns/date-fns | `pkgs/core/src/formatDistance/index.ts`, `pkgs/core/src/formatRelative/index.ts` | The thresholds for "less than a minute ago", "about 2 hours ago". |
| R-08-39 | V-090 | adobe/react-spectrum | `packages/@internationalized/number/src/NumberFormatter.ts`, `packages/@internationalized/number/src/NumberParser.ts` | Parsing numbers typed in any locale and numbering system. |

## Reading notes

- **One press model** (R-08-01): a click is a press that started and ended on the same
  target. Everything that takes `onClick` here should share one implementation; the
  library's pressable is that implementation.
- **Else chains** (R-08-13): the web reference allows comments and whitespace between
  branches and nothing else, the same rule as ours with text allowed.
- **Keystroke grammar** (R-08-14): the framework already parses `cmd-k`; `Kbd` examples in
  the catalog use the same spelling. `onKey` should take that grammar and nothing new.
- **Zero-configuration motion** (R-08-29): authors (models) will not write transitions.
  The engine has node IDs, so it can animate inserts, removes and moves from the patch list
  with no markup at all.
