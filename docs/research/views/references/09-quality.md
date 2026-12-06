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
| R-09-31 | V-099 | rust-lang/rust | `src/tools/tidy/src/deps.rs` | A list of permitted dependency crates per part of a workspace, checked from the resolved graph, with the reason to add a name written beside the list. |
| R-09-32 | V-099 | EmbarkStudios/cargo-deny | `src/bans.rs`, `src/bans/cfg.rs` | Allow and deny lists over the dependency graph, with a rule form for "this crate only as a dependency of that one": how to express rule 4. |
| R-09-33 | V-099 | matklad/cargo-xtask | `README.md` | Repository checks as a workspace binary, so they run the same on a laptop and in CI. |
| R-09-34 | V-112 | cure53/DOMPurify | `src/purify.ts` | A sanitizer by allow-list: tags, attributes and address schemes not on the list are removed. The cost of starting from a language that can do everything. |
| R-09-35 | V-112 | syntax-tree/hast-util-sanitize | `lib/schema.js` | A schema of allowed elements, attributes and protocols as data: the allow-list can be read, compared and tested. |
| R-09-36 | V-112 | denoland/deno | `runtime/permissions/lib.rs` | Deny by default with one named permission per capability, each grant scoped to listed targets, and a question to the person when a grant is missing. |
| R-09-37 | V-112 | google/A2UI | `README.md` | The same posture stated for model-written interfaces: declarative data, a catalog the application controls, no executable code. |
| R-09-38 | V-113 | rust-lang/rust | `src/tools/tidy/src/style.rs`, `src/tools/tidy/src/bins.rs` | File length, line length and whitespace limits, and a refusal of checked-in binaries, as one fast job. |
| R-09-39 | V-113 | rust-lang/rust-analyzer | `xtask/src/tidy.rs` | Repository rules written as ordinary tests (manifests, licences, whitespace, forbidden markers), so `cargo test` fails locally before CI does. |
| R-09-40 | V-113 | gitleaks/gitleaks | `config/gitleaks.toml` | Rules for keys, account numbers and storage addresses as data, with allow-lists for known false matches. |
| R-09-41 | V-113 | crate-ci/typos | `crates/typos-cli/src/policy.rs` | A word policy per path: which files are read, which words are exempt where. The shape a name rule with a `references/` exception would need. |
| R-09-42 | V-114 | emilk/egui | `crates/egui_kittest/src/snapshot.rs` | Snapshot tests for a native interface: a threshold per comparison and per operating system, a count of pixels allowed to fail, and written-out new and difference pictures. |
| R-09-43 | V-114 | mapbox/pixelmatch | `index.js` | A small comparison that discounts anti-aliased pixels and paints a difference picture. |
| R-09-44 | V-114 | reg-viz/reg-suit | `packages/reg-suit-core/src/processor.ts` | Baselines kept outside the repository and looked up by commit, with a report of changed, new and removed pictures. |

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
- **Allow-lists as data** (R-09-31, R-09-32, R-09-35): each reference keeps the list
  beside the reason for every entry and checks the resolved graph, not the manifest. Ours
  does; what it lacks is direction between the five crates (rule 4).
- **Start from nothing** (R-09-34 to R-09-37): a sanitizer removes what it recognises as
  dangerous from a language that allows everything; a catalog allows only what it names.
  The posture is the second kind and should be written down as such, with the host's
  duties (R-09-36).
- **Hygiene checks find what they are told to** (R-09-38 to R-09-41): the scan here knows
  one name. Account numbers and storage addresses have well-known shapes and a rule file
  finds them.
- **Tolerances are per platform** (R-09-42, R-09-43): exact pixel equality does not hold
  across machines; a threshold plus a failing-pixel count does.
