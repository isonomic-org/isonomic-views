# References: layout (V-053 to V-059)

Paths checked against each repository's default branch on 6 December 2026; `isonomic-ui`
paths are in the sibling checkout at `UI_REF`.

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-05-01 | V-053 | DioxusLabs/taffy | `src/compute/flexbox.rs`, `src/style/mod.rs` | The flexbox algorithm the framework's layout sits on: what shrink, basis, min-content and wrap actually do, for explaining overflow cases. |
| R-05-02 | V-053 | tailwindlabs/tailwindcss | `packages/tailwindcss/src/utilities.ts` | The full utility vocabulary our class subset is drawn from; the source for naming any class we add. |
| R-05-03 | V-053 | dcastil/tailwind-merge | `packages/tailwind-merge/src/lib/merge-classlist.ts` | Conflict rules when two classes set the same thing: the later wins, per group. Our answer to "a class listed twice". |
| R-05-04 | V-053 | zed-industries/zed | `crates/gpui/src/elements/div.rs` | The framework's styled container and its interactivity (hover, active, focus) behind every row and column. |
| R-05-05 | V-053 | emilk/egui | `crates/egui/src/layout.rs` | A single-pass layout as a contrast: what cannot be expressed without a constraint solver (equal-height cards). |
| R-05-06 | V-054 | DioxusLabs/taffy | `src/compute/grid/mod.rs`, `src/compute/grid/track_sizing.rs` | Grid tracks: fractions, auto, min and max, auto-fit and auto-fill. The engine for unequal tracks already exists underneath. |
| R-05-07 | V-054 | isonomic-ui | `crates/component/src/grid_layout.rs` | The library's grid layout. |
| R-05-08 | V-055 | radix-ui/primitives | `packages/react/tabs/src/tabs.tsx`, `packages/react/accordion/src/accordion.tsx` | Tabs with automatic or manual activation and orientation; accordion single or multiple, collapsible, with Home and End between headers. |
| R-05-09 | V-055 | adobe/react-spectrum | `packages/react-aria/src/tabs/useTabList.ts`, `packages/react-aria/src/disclosure/useDisclosure.ts` | Tab list keyboard delegate and focus into the panel; disclosure with hidden-until-found content. |
| R-05-10 | V-055 | isonomic-ui | `crates/base/src/tabs.rs`, `crates/base/src/accordion.rs`, `crates/extra/src/card.rs` | The library's tabs, accordion and card. |
| R-05-11 | V-055 | shadcn-ui/ui | `apps/v4/registry/new-york-v4/ui/card.tsx` | Card parts: header, title, description, action, content, footer. The parts a `Card` footer and actions should follow. |
| R-05-12 | V-056 | radix-ui/primitives | `packages/react/scroll-area/src/scroll-area.tsx` | Custom scrollbars over native scrolling: visibility modes (hover, scroll, always), both axes, corner. |
| R-05-13 | V-056 | isonomic-ui | `crates/base/src/scrollbar.rs`, `crates/base/src/auto_scroll.rs`, `crates/component/src/message_scroller.rs` | The library's scrollbar, auto-scroll during a drag, and a scroller that stays pinned to the bottom while content streams. |
| R-05-14 | V-056 | TanStack/virtual | `packages/virtual-core/src/index.ts` | Windowing a long list by measured sizes with scroll-to-index: the model for V-111. |
| R-05-15 | V-056 | zed-industries/zed | `crates/gpui/src/elements/list.rs`, `crates/gpui/src/elements/uniform_list.rs` | The framework's virtual lists: uniform rows, and variable rows with measured heights and a scroll anchor. |
| R-05-16 | V-057 | tailwindlabs/tailwindcss | `packages/tailwindcss/src/variants.ts` | Breakpoint and container variants (`sm:`, `@md:`): the prefix grammar to adopt, with container queries as the right meaning for a pane. |
| R-05-17 | V-057 | iced-rs/iced | `widget/src/responsive.rs` | A native widget that builds its content from the size it is given: the mechanism for rules by pane width. |
| R-05-18 | V-058 | radix-ui/primitives | `packages/react/aspect-ratio/src/aspect-ratio.tsx` | A ratio box for any content. |
| R-05-19 | V-058 | isonomic-ui | `crates/component/src/aspect_ratio.rs`, `crates/base/src/positioner.rs` | The library's ratio box and positioner for overlapped children. |
| R-05-20 | V-059 | bvaughn/react-resizable-panels | `lib/flex/components/Group.tsx`, `lib/flex/components/Panel.tsx`, `lib/flex/components/Separator.tsx` | Panels sized in percentages with minimums, collapse, keyboard resizing by arrows and Home or End, and saved layouts. |
| R-05-21 | V-059 | iced-rs/iced | `widget/src/pane_grid.rs` | Split panes in a native Rust UI with drag to resize. |
| R-05-22 | V-059 | isonomic-ui | `crates/base/src/resizable/panel.rs`, `crates/base/src/resizable/resize_handle.rs` | The library's resizable panels and handle. |
| R-05-23 | V-055 | isonomic-ui | `crates/component/src/separator.rs`, `crates/extra/src/labelled_divider.rs` | Divider variants, including one with a label. |
| R-05-24 | V-107 | vuejs/core | `packages/runtime-core/src/helpers/resolveAssets.ts` | An unresolved component warns with its name and still renders as a plain element with its children: the same "never blank" choice. |
| R-05-25 | V-107 | mdx-js/mdx | `packages/mdx/lib/plugin/recma-jsx-rewrite.js` | The opposite choice: a missing component stops the render with an error that names it and where it was used. Right for a build step, wrong for a stream. |
| R-05-26 | V-107 | remarkjs/react-markdown | `lib/index.js` | Allowed and refused element lists with a choice to drop a refused element or unwrap it and keep its children. |
| R-05-27 | V-107 | microsoft/AdaptiveCards | `source/nodejs/adaptivecards/src/card-elements.ts` | A per-element fallback the author writes (another element, or drop), used when the host does not know the element or its version. |
| R-05-28 | V-108 | isonomic-ui | `crates/component/src/table/data_table.rs`, `crates/component/src/table/state.rs` | The library's data table keeps a header band of a fixed height above its scrolled rows. |
| R-05-29 | V-108 | emilk/egui | `crates/egui_extras/src/table.rs` | A header laid out outside the scrolled body with the column widths shared between the two. |
| R-05-30 | V-108 | mui/material-ui | `packages/mui-material/src/Table/Table.js`, `packages/mui-material/src/TableCell/TableCell.js` | A sticky header as one switch on the table; the header cells need an opaque background of their own. |
| R-05-31 | V-108 | TanStack/table | `examples/react/virtualized-rows/src/main.tsx` | A sticky header together with virtualized rows: the header is outside the measured list. |

## Reading notes

- **Container, not viewport** (R-05-16): a view is shown in panes of many widths inside one
  window, so breakpoints must be measured against the pane. The web reached the same
  conclusion with container queries.
- **Same nodes, different style**: a breakpoint must change style only. References that
  swap whole subtrees at a breakpoint lose field state; ours must not (rule 2).
- **Pinned scrolling** (R-05-13): a scroll area that follows streaming content is a library
  component already; `ScrollArea` needs a `follow` prop to reach it.
- **Virtualization** (R-05-14, R-05-15): both need a stable key per row to keep row state
  while rows are unmounted. That is the same requirement as keyed `For` instances.
- **Unknown elements** (R-05-24 to R-05-27): three policies exist: stop, drop, or show
  something and keep the children. A streamed view can only use the third. The idea worth
  taking is R-05-27's author-written fallback, and R-05-26's rule that some elements'
  children are dropped, not shown.
- **A sticky header is two boxes** (R-05-28 to R-05-31): every native reference draws the
  header outside the scrolled region and shares the column widths, and does not try to
  pin a row inside the scroll. That also keeps it out of the virtual list.
