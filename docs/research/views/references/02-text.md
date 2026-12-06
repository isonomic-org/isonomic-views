# References: text and content (V-017 to V-027)

Paths checked against each repository's default branch on 6 December 2026; `isonomic-ui`
paths are in the sibling checkout at `UI_REF`.

| Ref | Feature | Repository | Path | What to take from it |
| --- | --- | --- | --- | --- |
| R-02-01 | V-017 | isonomic-ui | `crates/base/src/text/text_view.rs`, `crates/base/src/text/style.rs` | The library's text view and its style record: what a run can carry today, which bounds what inline tags can mean. |
| R-02-02 | V-017 | zed-industries/zed | `crates/gpui/src/elements/text.rs`, `crates/gpui/src/text_system/line_wrapper.rs` | Styled text and interactive text in the framework: ranges with styles, wrapping, and hit testing a character index from a point. |
| R-02-03 | V-017 | pop-os/cosmic-text | `src/buffer.rs`, `src/shape.rs` | Shaping and line layout in Rust with mixed scripts and emoji: the cases a heading must survive. |
| R-02-04 | V-018 | isonomic-ui | `crates/base/src/text/inline.rs`, `crates/base/src/text/inline_flow.rs`, `crates/component/src/link.rs` | Inline runs flowing as one paragraph and the library's link look; our `inline.rs` should converge on these. |
| R-02-05 | V-018 | ianstormtaylor/slate | `packages/slate/src/interfaces/text.ts` | Marks as flags on text leaves: neighbouring leaves with equal marks are merged. The same normal form as `Runtime::runs`. |
| R-02-06 | V-018 | adobe/react-spectrum | `packages/react-aria/src/interactions/usePress.ts`, `packages/react-aria/src/link/useLink.ts` | Press semantics for a link: press, drag off cancels, keyboard activation with Enter, and no activation when text was selected. |
| R-02-07 | V-020 | markedjs/marked | `src/Lexer.ts`, `src/Tokenizer.ts` | Block and inline tokenizing of Markdown; where raw HTML is recognised so it can be turned off. |
| R-02-08 | V-020 | micromark/micromark | `packages/micromark/dev/lib/parse.js`, `packages/micromark/dev/stream.js` | A state-machine Markdown parser built for streams, with constructs that can be disabled one by one (HTML, images). |
| R-02-09 | V-020 | remarkjs/react-markdown | `lib/index.js` | Rendering Markdown to components with an allow-list of elements and URL transform: the safety switches a `Markdown` component needs. |
| R-02-10 | V-020 | thetarnav/streaming-markdown | `smd.js` | Half-written constructs while streaming: an unclosed fence or emphasis is shown as it will end up, not as raw syntax. |
| R-02-11 | V-020 | zed-industries/zed | `crates/markdown/src/markdown.rs`, `crates/markdown/src/parser.rs` | Markdown rendered natively with selection, links and code blocks, re-parsed as text streams in; the nearest native reference. |
| R-02-12 | V-020 | pulldown-cmark/pulldown-cmark | `pulldown-cmark/src/parse.rs`, `pulldown-cmark/src/firstpass.rs` | The pull parser most Rust renderers sit on: events, options, and what happens to unclosed constructs. |
| R-02-13 | V-020 | isonomic-ui | `crates/base/src/text/markdown_ext.rs`, `crates/base/src/text/stream_fade.rs` | The library's own Markdown extensions and its fade for text that has just streamed in. |
| R-02-14 | V-020 | iced-rs/iced | `widget/src/markdown.rs` | Markdown as native widgets with incremental parsing of a growing string. |
| R-02-15 | V-021 | isonomic-ui | `crates/component/src/description_list.rs`, `crates/component/src/list/list.rs` | Library lists a nested `List` and a definition list can map to. |
| R-02-16 | V-023 | shikijs/shiki | `packages/core/src/highlight/code-to-tokens-base.ts`, `packages/core/src/transformer-decorations.ts` | Tokens with theme scopes rather than colours, and decorations for highlighted lines. |
| R-02-17 | V-023 | trishume/syntect | `src/parsing/parser.rs`, `src/easy.rs` | Line-by-line highlighting with a parse state carried from one line to the next: only the lines after a change are redone, which is what streaming needs. |
| R-02-18 | V-023 | isonomic-ui | `crates/component/src/highlighter/highlighter.rs`, `crates/component/src/highlighter/registry.rs`, `crates/extra/src/code_block.rs` | The library already highlights and has a code block with a copy button: `Code` should map to it. |
| R-02-19 | V-023 | emilk/egui | `crates/egui_extras/src/syntax_highlighting.rs` | A small highlighter with a memoized layout job per (theme, code, language). |
| R-02-20 | V-024 | KaTeX/KaTeX | `src/Parser.ts`, `src/buildHTML.ts`, `src/macros.ts` | A TeX subset parsed to a tree and laid out with font metrics, synchronous and with a strict mode and size limits. The subset to copy the names from. |
| R-02-21 | V-025 | isonomic-ui | `crates/base/src/text_selection.rs`, `crates/base/src/selectable_text.rs`, `crates/base/src/text_boundary.rs` | The window-level selection our `Selectable` registers with, and word and line boundaries for double and triple click. |
| R-02-22 | V-025 | zed-industries/zed | `crates/markdown/src/selection.rs` | Selection across rendered blocks: mapping rendered positions back to source, word and line selection, copy. |
| R-02-23 | V-025 | ProseMirror/prosemirror-view | `src/selection.ts`, `src/clipboard.ts` | Selection across block boundaries and what copy serializes (blocks to lines, cells to tabs). |
| R-02-24 | V-026 | isonomic-ui | `crates/base/src/scrollable_mask.rs`, `crates/extra/src/fading_scroll_area.rs` | A fade mask at an edge, for "a fade instead of an ellipsis". |
| R-02-25 | V-026 | mui/material-ui | `packages/mui-material/src/Typography/Typography.js` | `noWrap` and the documented limits of clamping, as a contrast: web clamps by lines in layout, we cut by width. |
| R-02-26 | V-027 | isonomic-ui | `crates/component/src/badge.rs`, `crates/component/src/kbd.rs`, `crates/component/src/tag.rs` | The library's badge, key cap and tag; `Kbd` is drawn by us only because the library's takes compile-time keys. |
| R-02-27 | V-027 | zed-industries/zed | `crates/ui/src/components/keybinding.rs` | Key caps from a runtime keystroke with platform symbols. |
| R-02-28 | V-022 | shadcn-ui/ui | `apps/v4/registry/new-york-v4/ui/card.tsx` | A content block with header, body and footer parts: the shape for `Figure` and `Quote` with a caption or attribution part. |
| R-02-29 | V-019 | isonomic-ui | `crates/component/src/alert.rs`, `crates/component/src/label.rs` | The library's alert takes rich text as its message, not a string: runs in a `Callout` need no library change. Its label takes only a string with highlights. |
| R-02-30 | V-019 | radix-ui/themes | `packages/radix-ui-themes/src/components/callout.tsx` | A callout whose text part is the ordinary text component, so emphasis and links inside it work as anywhere. |
| R-02-31 | V-019 | adobe/react-spectrum | `packages/@react-spectrum/s2/src/Badge.tsx` | A badge with a restricted child set (text and an icon), kept to one line: the limit to copy for `Badge`. |
| R-02-32 | V-019 | ianstormtaylor/slate | `packages/slate-react/src/components/leaf.tsx` | Marks are drawn per leaf with no knowledge of the block around them: one run renderer for every container. |
| R-02-33 | V-022 | radix-ui/themes | `packages/radix-ui-themes/src/components/blockquote.tsx` | A quote as a text block with a side rule that takes the theme's size and colour steps. |
| R-02-34 | V-022 | tailwindlabs/tailwindcss-typography | `src/styles.js` | The measured defaults for quotes, figures and captions: rule width, indent, spacing above and below, caption size. |
| R-02-35 | V-022 | mdn/content | `files/en-us/web/html/reference/elements/figure/index.md`, `files/en-us/web/html/reference/elements/blockquote/index.md` | The content rules: a figure holds any content and at most one caption, first or last; a quote's attribution sits outside the quoted text. |
| R-02-36 | V-022 | zed-industries/zed | `crates/markdown/src/markdown.rs` | A native block quote in the same framework: a rule and an indent around child blocks, nested. |

## Reading notes

- **Markdown while streaming** has two workable designs: re-parse the whole body each time
  with a parser that is fast and total (R-02-11, R-02-12, R-02-14), or parse append-only
  (R-02-08, R-02-10). The body limit here is 16 KB, so re-parsing is affordable; what matters
  is that an unclosed construct at the end renders as its closed form (R-02-10's rule).
- **Raw HTML and images** are switches in every Markdown library (R-02-07 to R-02-09). The
  catalog already says "No images or raw HTML"; the reference to follow is an allow-list of
  constructs, not a deny-list.
- **Highlighting state per line** (R-02-17) is the property that makes a streamed code block
  cheap and stable: settled lines keep their colours.
- **Copy format** (R-02-23): blocks become lines and cells become tabs. That is the missing
  "tab between the cells of a row" in V-025.
- **Inline content is a child policy, not a component** (R-02-29 to R-02-32): where a
  reference lets styled text into a callout or a badge it does so by accepting the same
  text children, with a narrower allowed set for small parts. `Children::Inline` on more
  components, plus a "no links" variant for `Badge` and button labels, is the whole change.
- **Quote and figure are layout around existing content** (R-02-33 to R-02-36): neither
  needs new text machinery; the decisions are the caption's place and how nesting looks.
