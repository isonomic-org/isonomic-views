# References: quality (V-091 to V-100)

Paths checked against each repository's default branch on 6 December 2026; `isonomic-ui`
paths are in the sibling checkout at `UI_REF`.

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-09-01 | V-091 | tailwindlabs/tailwindcss | `packages/tailwindcss/src/utilities.ts` | Where arbitrary values (`p-[13px]`) are parsed: the exact syntax our validator must keep rejecting, prefixes and all. |
| R-09-02 | V-091 | isonomic-ui | `crates/base/src/theme_tokens.rs`, `crates/base/src/theme.rs` | The token set `style::tokens` copies from. |
| R-09-03 | V-091 | unocss/unocss | `packages-presets/preset-mini/src/_rules/spacing.ts` | A second utility engine: rules as a table of patterns, the same shape as `classes.rs`. |
| R-09-04 | V-092 | isonomic-ui | `crates/component/src/theme/mod.rs` | Theme switching in the library. |
| R-09-05 | V-092 | dequelabs/axe-core | `lib/checks/color/color-contrast-evaluate.js`, `lib/commons/color/get-contrast.js` | The contrast computation and its thresholds by text size, to run over token pairs. |
| R-09-06 | V-093 | isonomic-ui | `crates/base/src/pressable.rs`, `crates/base/src/state_style.rs`, `crates/component/src/press_tint.rs` | The library's pressable and state styles that give every control its hand, hover and pressed look. |
| R-09-07 | V-093 | adobe/react-spectrum | `packages/react-aria/src/interactions/useHover.ts`, `packages/react-aria/src/focus/useFocusRing.ts` | Hover, pressed and focus-visible as separate states. |
| R-09-08 | V-094 | w3c/aria-practices | `content/patterns/tabs/tabs-pattern.html`, `content/patterns/dialog-modal/dialog-modal-pattern.html`, `content/patterns/slider/slider-pattern.html`, `content/patterns/radio/radio-group-pattern.html`, `content/patterns/menu-button/menu-button-pattern.html`, `content/patterns/combobox/combobox-pattern.html`, `content/patterns/spinbutton/spinbutton-pattern.html`, `content/patterns/accordion/accordion-pattern.html`, `content/patterns/switch/switch-pattern.html`, `content/patterns/tooltip/tooltip-pattern.html`, `content/patterns/table/table-pattern.html`, `content/patterns/treeview/treeview-pattern.html`, `content/patterns/alertdialog/alertdialog-pattern.html` | The keyboard pattern, roles, states and properties for each control. The table in `qa/09-quality.md` is drawn from these. |
| R-09-09 | V-094 | AccessKit/accesskit | `accesskit_consumer/src/node.rs`, `accesskit_consumer/src/tree.rs` | A cross-platform accessibility tree in Rust: nodes with a role, name, value, actions and relations, updated by tree updates keyed by node ID. Our node map has the same shape. |
| R-09-10 | V-094 | zed-industries/zed | `crates/gpui/src/window/a11y.rs`, `crates/gpui/src/key_dispatch.rs` | The framework's own accessibility layer and focus tree, which decide what can be exposed at all. |
| R-09-11 | V-094 | isonomic-ui | `crates/base/src/macos_accessibility.rs`, `crates/base/src/a11y_disabled.rs`, `crates/base/src/focus_trap.rs` | What the library exposes today. |
| R-09-12 | V-094 | adobe/react-spectrum | `packages/react-aria/src/live-announcer/LiveAnnouncer.tsx`, `packages/react-aria/src/landmark/useLandmark.ts` | Polite and assertive announcements with clearing, and landmark navigation. |
| R-09-13 | V-094 | dequelabs/axe-core | `lib/rules/button-name.json`, `lib/rules/image-alt.json`, `lib/rules/heading-order.json`, `lib/rules/color-contrast.json` | Rule definitions to mirror as validator checks on a view. |
| R-09-14 | V-094 | emilk/egui | `crates/egui/src/data/output.rs`, `crates/egui/src/text_selection/accesskit_text.rs` | A Rust UI emitting accessibility updates each frame, including text selection. |
| R-09-15 | V-094 | slint-ui/slint | `internal/core/accessibility.rs` | Accessible properties declared per element in a declarative UI language. |
| R-09-16 | V-095 | isonomic-ui | `crates/base/src/layout_direction.rs`, `crates/base/src/reduce_motion.rs` | The library already carries a layout direction and a reduced-motion switch. |
| R-09-17 | V-095 | radix-ui/primitives | `packages/react/direction/src/direction.tsx` | One direction provider read by every component (slider direction, arrow keys, menu side). |
| R-09-18 | V-095 | tailwindlabs/tailwindcss | `packages/tailwindcss/src/utilities.ts` | Logical utilities (`ps-`, `pe-`, `text-start`) against physical ones. |
| R-09-19 | V-095 | motiondivision/motion | `packages/framer-motion/src/utils/reduced-motion/use-reduced-motion.ts` | Reduced motion as a global switch that replaces movement, not opacity. |
| R-09-20 | V-096 | microsoft/playwright | `packages/playwright/src/matchers/toMatchSnapshot.ts` | Full-page capture and comparison options (thresholds, masks, animations off, caret hidden): the capture rules an export should follow. |
| R-09-21 | V-096 | linebender/resvg | `crates/resvg/src/main.rs` | Offscreen vector rendering to PNG in Rust. |
| R-09-22 | V-097 | TanStack/virtual | `packages/virtual-core/src/index.ts` | Windowing. |
| R-09-23 | V-097 | zed-industries/zed | `crates/gpui/src/elements/uniform_list.rs`, `crates/gpui/src/elements/list.rs`, `crates/gpui/src/window.rs` | Virtual lists and the frame pipeline (prepaint, paint, reuse of unchanged views). |
| R-09-24 | V-097 | facebook/react | `packages/react-reconciler/src/ReactFiberBeginWork.js` | Bailing out of an unchanged subtree: the retained-subtree idea. |
| R-09-25 | V-097 | iced-rs/iced | `widget/src/lazy.rs` | A widget rebuilt only when its dependency hash changes. |
| R-09-26 | V-098 | isonomic-ui | `crates/base/src/test_support.rs` | The library's test support. |
| R-09-27 | V-098 | microsoft/playwright | `packages/injected/src/ariaSnapshot.ts` | Snapshots of the accessibility tree as text: a stable, readable assertion format for UI tests. |
| R-09-28 | V-100 | storybookjs/storybook | `code/addons/a11y/src/index.ts` | One story per state with automated checks on each. |
| R-09-29 | V-114 | microsoft/playwright | `packages/utils/image_tools/compare.ts` | Perceptual image comparison with a tolerance for anti-aliasing. |
| R-09-30 | V-100 | isonomic-ui | `qa/README.md`, `qa/baselines.toml` | The library's own QA harness with baselines: reuse its format for view baselines. |

## Reading notes

- **The tree is already there** (R-09-09): an accessibility tree is a map of nodes keyed by
  stable ID with roles and names, updated by diffs. The node map plus the catalog's roles
  plus `Runtime::text` is most of the data; what is missing is the path through the framework
  (R-09-10) and the library (R-09-11).
- **Patterns, not invention** (R-09-08): each control's keys come from one published
  pattern. Where the library's control differs from the pattern, record a finding against
  the library rather than patching behaviour in the renderer.
- **Text snapshots** (R-09-27): a text dump of role, name and state per node makes UI tests
  readable and theme-independent; `ViewPane::field` and `link_look` are a start.
- **Contrast is computable** (R-09-05): the token set is finite, so every text and surface
  pair can be checked in a unit test in both themes.
