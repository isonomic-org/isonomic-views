# Reference repositories

Every repository cited under `references/`, grouped by what it is best for. Paths in the
group files were checked against each default branch on 6 December 2026 by listing the tree;
several projects had moved files since their last major release, so check again before
relying on a path. Licences vary: read for behaviour and structure, do not copy code.

## JavaScript and TypeScript

| Repository | Best for | Groups |
| --- | --- | --- |
| fb55/htmlparser2 | Streaming tokenizer | 1 |
| inikulin/parse5 | Error recovery by the standard | 1 |
| vercel/ai | Partial JSON, streamed objects, model-driven UI | 1 |
| thetarnav/streaming-markdown | Append-only Markdown | 1, 2 |
| facebook/react | Keyed reconciliation, streaming trees, bail-outs | 1, 9 |
| preactjs/preact | Small keyed diff | 1 |
| vuejs/core | Template tokenizer, reactivity, keyed moves, else chains, unresolved components | 1, 5, 8 |
| sveltejs/svelte | Loose parsing, sources and deriveds, keyed each | 1, 8 |
| solidjs/solid | Fine-grained signals, ownership | 1, 8 |
| TomFrost/Jexl | Small expression language | 1 |
| google/cel-spec | Definition of a total expression language | 1, 8 |
| handsontable/hyperformula | Formula functions, dependency graph | 1, 8 |
| Starcounter-Jack/JSON-Patch | Patch vocabulary | 1 |
| immerjs/immer | Patches, inverse patches, path writes | 1, 8 |
| yjs/yjs | Shared state, undo | 1 |
| pmndrs/zustand | Persisted state with migration | 1 |
| colinhacks/zod | Machine-readable issues, rule vocabulary | 1, 4 |
| eclipsesource/jsonforms | Schema-driven UI validation | 1 |
| google/A2UI | Catalog contract for model-written UI, posture | 1, 8, 9 |
| microsoft/AdaptiveCards | Versioned schema, declarative actions, host elements, fallbacks | 1, 3, 5, 8 |
| radix-ui/primitives | Behaviour of nearly every control and overlay | 3 to 6, 9 |
| adobe/react-spectrum | Accessibility, keyboard, internationalised numbers and dates | 2, 4 to 9 |
| mui/base-ui, mui/material-ui | Number field, field state, steps, pagination, avatar group, sticky header, ring | 3, 4, 5, 7 |
| ant-design/ant-design | Rating, avatar group, ring | 3, 4, 7 |
| shadcn-ui/ui | Component parts and composition | 2, 3, 5 |
| floating-ui/floating-ui | Popup placement | 6 |
| focus-trap/focus-trap | Focus containment | 6 |
| emilkowalski/sonner, emilkowalski/vaul | Toast queue, drawer | 6 |
| react-hook-form/react-hook-form, TanStack/form, rjsf-team/react-jsonschema-form | Form rules and timing | 4 |
| downshift-js/downshift, pacocoursey/cmdk | Combobox, multi-select, filtering | 4 |
| gpbl/react-day-picker | Calendar grid | 4 |
| guilhermerodz/input-otp, omgovich/react-colorful, react-dropzone/react-dropzone | Code input, picker surface, file drop | 4 |
| TanStack/table, TanStack/virtual | Table state, virtualization | 5, 6, 7, 9 |
| recharts/recharts, chartjs/Chart.js, vega/vega-lite, apache/echarts, airbnb/visx, d3/d3-shape | Charts and drawing | 3, 7 |
| mermaid-js/mermaid, dagrejs/dagre, xyflow/xyflow, kieler/elkjs, tldraw/tldraw | Diagrams, layout, hit testing | 3 |
| fullcalendar/fullcalendar, davidjerleke/embla-carousel | Calendar, carousel | 7 |
| clauderic/dnd-kit, atlassian/pragmatic-drag-and-drop, SortableJS/Sortable | Drag and drop | 7, 8 |
| alpinejs/alpine, vuejs/petite-vue | Declarative events and binding in attributes | 8 |
| motiondivision/motion, formkit/auto-animate | Transitions | 8, 9 |
| date-fns/date-fns, moment/luxon, formatjs/formatjs | Dates, zones, locale formats | 8 |
| markedjs/marked, micromark/micromark, remarkjs/react-markdown, mdx-js/mdx | Markdown, embedded components, unknown elements | 2, 3, 5, 8 |
| shikijs/shiki, KaTeX/KaTeX | Highlighting, math | 2 |
| ianstormtaylor/slate, ProseMirror/prosemirror-view | Marks, selection, clipboard | 2 |
| tailwindlabs/tailwindcss, dcastil/tailwind-merge, unocss/unocss | Utility classes | 5, 9 |
| bvaughn/react-resizable-panels | Split panes | 5 |
| dequelabs/axe-core, w3c/aria-practices | Accessibility rules and patterns | 9 |
| microsoft/playwright, storybookjs/storybook | Snapshots, visual comparison, per-state checks | 9 |

## Added in the second pass (JavaScript, TypeScript and others)

| Repository | Best for | Groups |
| --- | --- | --- |
| sinonjs/fake-timers | A clock and timers under test control | 1 |
| davidbau/seedrandom, d3/d3-random, vega/vega | Seeded random sources | 1 |
| Aider-AI/aider, google/diff-match-patch | Edits written by a model: exact and approximate matching | 1 |
| vuejs/repl | Source beside a live preview | 1 |
| radix-ui/themes, tailwindlabs/tailwindcss-typography, mdn/content | Callout, quote and figure defaults and content rules | 2 |
| flutter/flutter | Host-drawn views inside a tree | 3 |
| react-component/image, rpearce/react-medium-image-zoom | Image preview and zoom | 3 |
| validatorjs/validator.js | What an email rule has to decide | 4 |
| glideapps/glide-data-grid, ag-grid/ag-grid | Grids that ask for data by range | 7 |
| cure53/DOMPurify, syntax-tree/hast-util-sanitize, denoland/deno | Allow-lists and permissions | 9 |
| gitleaks/gitleaks | Rules for keys, account numbers and addresses | 9 |
| mapbox/pixelmatch, reg-viz/reg-suit | Picture comparison and baselines kept outside a repository | 9 |

## Rust and the UI framework

| Repository | Best for | Groups |
| --- | --- | --- |
| isonomic-ui (sibling checkout) | The component library every view maps to | all |
| zed-industries/zed | The framework itself (`crates/gpui`), native Markdown, menus, tables | 1 to 9 |
| iced-rs/iced | Keyed widgets, Markdown, responsive, panes, tables, lazy | 1, 2, 4, 5, 7, 9 |
| emilk/egui | Immediate-mode contrast: IDs, text edit, tables, animation, accessibility | 1 to 5, 7 to 9 |
| DioxusLabs/dioxus | Markup in Rust, mutation lists | 1, 8 |
| leptos-rs/leptos | Signals and keyed stores | 1, 8 |
| slint-ui/slint | Declarative UI language: bindings, components, accessibility | 1, 8, 9 |
| rust-lang/rust-analyzer, zesterer/chumsky | Parsers that never fail, incremental re-parse, edits, line index, repository checks | 1, 9 |
| rhaiscript/rhai, cel-rust/cel-rust | Limits in an interpreter, an expression language | 1 |
| automerge/automerge | Shared state | 1 |
| DioxusLabs/taffy | Flexbox and grid | 5 |
| pop-os/cosmic-text | Shaping and line layout | 2 |
| pulldown-cmark/pulldown-cmark, trishume/syntect | Markdown events, highlighting | 2 |
| linebender/resvg, plotters-rs/plotters | Safe SVG, drawing vocabulary | 3, 7, 9 |
| AccessKit/accesskit | Accessibility tree | 9 |

## Added in the second pass (Rust)

| Repository | Best for | Groups |
| --- | --- | --- |
| tokio-rs/tokio | A clock a test can pause and advance | 1 |
| rust-random/rand | Seeded generators, shuffle and choose | 1 |
| brendanzab/codespan, zesterer/ariadne | Diagnostics as data | 1 |
| rust-lang/rust-playground | A playground set up from its address | 1 |
| rust-lang/rust | Dependency allow-lists and style limits (`tidy`) | 9 |
| EmbarkStudios/cargo-deny, matklad/cargo-xtask, crate-ci/typos | Dependency rules, checks as a workspace binary, word policy by path | 9 |

## Finding from the sibling library

The component library at `UI_REF` already contains a combobox, a time field and picker, a code
input, a colour picker, a file drop zone, a sheet, a tree, a timeline, a breadcrumb, a pager,
a carousel, resizable panels, a virtual list, a syntax highlighter, a progress ring, a rolling
number, a navigation stack, motion presence, an undo history, a layout direction and a
reduced-motion switch. Most features marked missing in groups 4 to 8 are therefore catalog
entries, bindings, validator rules and tests in this repository, not new widgets.
