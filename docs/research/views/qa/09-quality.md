# QA plan: quality (V-091 to V-100)

Conventions: [README.md](README.md).

## V-091 Tokens only

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-091-01 | U | `class` values `p-[13px]`, `w-[50%]`, `text-[#ff0000]`, `bg-[url(x)]`, `gap-[var(--x)]`. | `bad-class` each; nothing reaches the renderer. |
| Q-091-02 | U | Props: `color="#ff0000"`, `color="rgb(1,2,3)"`, `tone="pink"`, `height="37"`, `size="13px"`, `rounded="7"`. | `bad-value` each with the allowed words in the hint. |
| Q-091-03 | U | `style="color:red"`, `className="x"`, `id="x"`, `onclick="..."`. | `unknown-prop`; no effect. |
| Q-091-04 | UI | `tone={local.t}` with `t` = `"pink"`; `color={local.c}` with `c` = `"#f00"`. | Neutral or default colour; a diagnostic; no raw colour drawn. |
| Q-091-05 | U | Every tone, palette name, height word, size step and radius. | Accepted by the validator and mapped by `style.rs` (a test walks the token tables). |
| Q-091-06 | U | Scan `crates/views-gpui/src` apart from `style.rs` for theme reads, icon names and raw colour, size or duration literals. | Wanted: none (the xtask check). Today: by review. |
| Q-091-07 | U | Every corpus view. | No bracketed class, no hex colour, no pixel value. |

## V-092 Light and dark

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-092-01 | S | `cargo xtask screenshots`: all 66 corpus views in both themes. | A person looks at every shot: no unreadable text, no light surface left in dark, no missing borders. |
| Q-092-02 | UI | Switch the theme with a dialog, a popover, a menu, a toast, a tooltip and a `confirm` open. | Each re-colours; none closes. |
| Q-092-03 | U | Contrast of each text token on each surface token it is used with, both themes. | Wanted: at least 4.5 to 1 (3 to 1 for large text and marks), exceptions named. |
| Q-092-04 | S | A transparent PNG in `Image` in both themes; chart series on dark. | Looked at. |
| Q-092-05 | UI | A text selection over each tone background (callouts, badges). | The selected text stays readable. |

## V-093 Cursors, hover and pressed states

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-093-01 | UI | `tests/cursors.rs`: button, link, checkbox, switch, segmented control, radio, tab, accordion header, menu button, popover button, "show more" link. | The hand when enabled; the arrow when disabled. |
| Q-093-02 | UI | Text fields; selectable text; `select-none` text. | Text cursor; text cursor; arrow. |
| Q-093-03 | UI | A sentence link: rest, hover, pressed; over a gap inside the link. | `LinkLook` values; the hand holds over the gap. |
| Q-093-04 | UI | Rating stars and the date picker's field. | Today: not observable (library). Wanted: the hand. |
| Q-093-05 | UI | Tab to each control; click each control. | A focus ring after Tab; none after a click (text fields excepted). |
| Q-093-06 | UI | Hover, then the control becomes disabled by state. | The hover look goes; the cursor becomes the arrow without moving the pointer (next frame). |
| Q-093-07 | UI | Press and hold a button while an unrelated edit applies. | The pressed look holds; release clicks once. |

## V-094 Accessibility: keyboard table

Each row is a UI case `Q-094-K<n>`: focus the control with Tab, press the keys, check the
result. "Today" notes known gaps.

| Case | Control | Keys | Expected |
| --- | --- | --- | --- |
| K01 | Button, Menu button, Popover button | Space, Enter | Activates. |
| K02 | Link (alone) | Enter | Follows. |
| K03 | Link in a sentence | Tab, Enter | Wanted: focusable, follows. Today: not focusable. |
| K04 | TextField, TextArea | typing; Enter; Ctrl or Cmd+Enter; Escape in search | Edits; submit; submit in a text area; clears. |
| K05 | NumberInput | arrow up, down; Enter | Steps; submits held to the range. |
| K06 | Checkbox, Switch | Space | Toggles. |
| K07 | Slider | arrows, Page keys, Home, End | Step, large step, ends. |
| K08 | Select | Space, Enter, arrows, typing, Escape | Opens, picks, moves, jumps, closes. |
| K09 | SegmentedControl, RadioGroup | arrows; Tab | Moves and selects; one tab stop. |
| K10 | Rating | arrows, Home, End, digits | Wanted. Today: none. |
| K11 | DatePicker | Enter or Space; arrows; Page keys; Escape | Opens; day and week; month; closes. |
| K12 | Tabs | arrows, Home, End; Tab | Between tabs; into the panel. |
| K13 | Accordion header | Space, Enter | Toggles. |
| K14 | Menu | arrows, Home, End, typing, Enter, Escape | Moves, jumps, chooses, closes. |
| K15 | Dialog | Tab, Shift+Tab, Escape | Cycles inside; closes when dismissible; focus returns. |
| K16 | Popover | Escape | Closes; focus returns to the button. |
| K17 | `confirm` question | Enter, Escape | Agrees, declines. |
| K18 | Tooltip child | focus | Wanted: shows. |
| K19 | "Show more" link | Enter | Expands. Record whether it is a Tab stop today. |
| K20 | ScrollArea | arrows, Page keys, Home, End | Scrolls when focused. |
| K21 | Toast | (none needed) | Does not take focus. |

## V-094 Accessibility: other cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-094-01 | UI | Tab through `corpus/workspace-form.view` from the start to the end and back. | Order equals document order; every enabled control is reached once; disabled ones are skipped. |
| Q-094-02 | UI | Focus a field in the middle; stream more content above and below; apply an unrelated edit. | Focus and caret stay. |
| Q-094-03 | UI | Remove the focused node by an action. | Wanted: focus moves to the next focusable node. Record today. |
| Q-094-04 | UI | Focus inside a closed accordion section, a hidden tab, an `If` that is false. | Not reachable. |
| Q-094-05 | U | Every catalog component has a role; every input has a way to get a name. | A catalog test. |
| Q-094-06 | U | The headless tree for `corpus/seat-cost-calculator.view`. | Wanted: a text snapshot with role, name, value and state per node; stable across streaming. |
| Q-094-07 | U | Validator: an icon-only button with no label; a field with no label; headings 1 then 3; an image whose alt is its asset name. | Wanted: one warning each. |
| Q-094-08 | M | Platform screen reader over `corpus/account-signup.view`: read through, fill, submit with an error. | Wanted: every control named; the error announced once; the toast announced. |
| Q-094-09 | UI | 2,000 nodes. | Wanted: tree build within the frame budget; updates are diffs. |

## V-095 Right to left, zoom, reduced motion

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-095-01 | S | Each corpus view with the host direction right to left. | Wanted: rows reversed; start and end swapped; text aligned to the right by default; looked at. |
| Q-095-02 | UI | `text-left` under right to left; a number and a Latin name inside Arabic text. | Wanted: stays left; the run order is correct. |
| Q-095-03 | UI | Slider, progress, tabs and menu arrows under right to left. | Wanted: fill from the right; arrow keys follow the visual direction. |
| Q-095-04 | S | Scale 0.75, 1, 1.5, 2 on `corpus/pricing-page.view` at a 480 px pane. | Wanted: every token scales together; nothing overlaps; with V-057 the layout drops columns. |
| Q-095-05 | UI | Reduced motion on: skeleton, spinner, accordion, dialog, chart. | Wanted: no movement; state changes are instant. Headless shots already do this. |

## V-096 Export, V-097 Performance

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-096-01 | U | `views-shots` on a corpus view. | A PNG cropped to content, light and dark; byte-identical across two runs on one machine. |
| Q-096-02 | UI | Export a view taller than the window with a `ScrollArea`. | Wanted: the whole content, the scroll area expanded or cut as documented; no focus ring, caret or hover look. |
| Q-096-03 | UI | Export while a dialog is open. | Wanted: the view without the dialog, or with it, as the options say. |
| Q-097-01 | U | `cargo xtask report` on the 2,000-node view. | Prints parse, evaluate and build times; record them (24.2 ms total on the software renderer today). |
| Q-097-02 | UI | Drag a slider in the 2,000-node view with a counting clock. | Bindings evaluated per frame equal the readers of the path; record nodes built per frame (wanted: only dirty subtrees). |
| Q-097-03 | UI | Stream a 256 KB view at 200 chunks a second of fixture time. | At most one build per frame; no frame over budget without the notice. |
| Q-097-04 | UI | `For` over 500 rows with a text field each, inside a `ScrollArea`. | Record frame cost. Wanted: built rows are about the visible ones. |
| Q-097-05 | UI | A `Timer every={0.1}` updating one `Stat` in a 2,000-node view. | One binding evaluated per tick. |
| Q-097-06 | M | The same five on a real GPU machine. | Recorded in `docs/status.md`. |

## V-098 to V-100 Test estate

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-098-01 | U | Run the whole suite with the network disabled and a clock that panics on real sleeps. | Passes. |
| Q-098-02 | U | Run each UI test twice and in random order. | Same results (no shared state between tests). |
| Q-099-01 | U | `cargo xtask deps`. | The five headless crates' closure is inside the allow-list; views-expr has no dependency on a crate of this repository. |
| Q-099-02 | U | `cargo test` with default members on a machine with no GPU. | Passes. |
| Q-100-01 | U | Every corpus view validates; every catalog component appears in at least one. | Passes; the map from component to views is printed. |
| Q-100-02 | S | Every `.drag` file. | The press or drag lands on its target (the shot shows the opened state). |
| Q-100-03 | S | Each corpus view at 5 evenly spaced prefixes. | Wanted: half-written states look intentional: no raw syntax, no jumps between prefixes. |
| Q-100-04 | U | Baselines. | Wanted: unchanged shots match their baseline within tolerance; changed ones are listed for review. |

## V-099 Headless crates: further cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-099-03 | U | Add a dependency on views-markup to views-expr in a scratch copy; run `cargo xtask deps`. | Today: passes (the list allows it). Wanted: fails, naming rule 4. |
| Q-099-04 | U | Add `use std::{fs, net};` to a headless source file in a scratch copy. | Today: passes (the text search misses grouped imports). Wanted: fails with the file name. |
| Q-099-05 | U | Add a crate outside the list as a normal, a build and a dev dependency. | Fails; passes today (only normal dependencies are followed), as documented; passes. |
| Q-099-06 | U | `Instant::now`, `SystemTime::now`, `thread::sleep` in a headless `src` or `tests` file. | Wanted: fails (rule 8). |
| Q-099-07 | U | The checker's own test: a fake graph with a forbidden edge. | Wanted: the check fails on it; the real graph passes. |

## V-112 Security posture

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-112-01 | U | Every prop of kind asset or slot name with `https://x`, `/etc/x`, `./x`, `../x`, `data:x`, `www.x`, `a\b`. | `url-not-allowed` each; the host is never asked. |
| Q-112-02 | U | The same values arriving by expression at run time. | Refused at run time with a diagnostic; the host is never asked. |
| Q-112-03 | U | `onLoad` and a `Timer` list with `call` and `open`; the same after a reader's press; after a confirmed question. | Refused without asking the host; allowed; allowed. |
| Q-112-04 | U | The default `Host`: every method. | Denies each; `time` is none; a view still renders. |
| Q-112-05 | U | A view at each limit and one past it (nodes, depth, source, text, list, formula steps). | Cut with the limit's diagnostic; no panic; the time to answer is bounded. |
| Q-112-06 | UI | A `Timer` at 0.1 s that calls `notify`, `confirm`, `query`. | Today: every one reaches the host. Wanted: capped per view with one diagnostic. |
| Q-112-07 | UI | A `Link` whose text is one address and whose `to` is another. | The host is asked with the real target. Wanted: the host's duty to show it is written in the contract. |
| Q-112-08 | U | `<script>`, `on*=` attributes, `style=`, `href=`, `src=` on catalog components. | `unknown-component` or `unknown-prop`; nothing has an effect. |
| Q-112-09 | U | Markdown with raw HTML, an image by address, a `javascript:` link. | Shown as text or dropped; nothing loads; the link is refused or asks the host, as documented. |
| Q-112-10 | F | Fuzz the parser, the expression evaluator and the location check. | No panic; no host call for a location. |
| Q-112-11 | U | `SECURITY.md` lists each "cannot do" line with the test that holds it. | Wanted: every line names a passing test. |

## V-113 CI hygiene

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-113-01 | U | A tracked `.md` of 20,480 bytes; of 20,481. | Passes; the size check fails and names the file. |
| Q-113-02 | U | A 30 KB `.view`, `.txt` or `.svg`. | Today: passes (six extensions are checked). Wanted: fails. |
| Q-113-03 | U | The older name in a file, in mixed case, inside a longer word, and in a commit message. | Fails each time, naming the file and line or the history. |
| Q-113-04 | U | A twelve-digit account number, a storage address, a private key header and a home-directory path in a tracked file. | Today: passes. Wanted: `cargo xtask tidy` fails with the file and line. |
| Q-113-05 | U | The component library's name in a file outside `crates/ui`; a theme read outside `style.rs`. | Today: found by review only. Wanted: `tidy` fails (rule 5). |
| Q-113-06 | U | A raw colour, a pixel size and a duration literal in `views-gpui/src/widgets.rs`. | Wanted: `tidy` fails (rule 6); the same in `style.rs` passes. |
| Q-113-07 | U | A dependency with a licence outside the allow-list. | The licence job fails and names it; the test job's result is still shown. |
| Q-113-08 | U | `tidy`'s own tests: one bad file per rule. | Wanted: each rule fails on its file and passes on the repository. |

## V-114 Visual regression (missing): acceptance cases

| Case | Level | Steps | Expected |
| --- | --- | --- | --- |
| Q-114-01 | S | Render the corpus twice on one machine. | Identical pictures (the precondition for everything below). |
| Q-114-02 | S | A corpus view that shows `now()` or `today()`. | Wanted: identical between runs (the fixture clock is pinned). |
| Q-114-03 | S | Change one token's colour. | Wanted: every shot that uses it is listed as changed with before, after and difference; the others pass. |
| Q-114-04 | S | Move one view's content by one pixel; change one glyph. | Wanted: both found (the tolerance does not hide them). |
| Q-114-05 | S | The same commit on the CI machine and on a laptop. | Wanted: CI is strict; the laptop reports differences and never fails the run. |
| Q-114-06 | S | Add a corpus view; delete one. | Wanted: listed as new and as removed; neither passes silently. |
| Q-114-07 | U | Approve a change. | Wanted: `baselines.toml` gains the hash, the name and the date; the next run passes. |
| Q-114-08 | S | A font missing on the machine. | Wanted: the run fails with the font's name, not 132 differences. |
| Q-114-09 | U | `baselines.toml` with 132 entries. | Under 20 KB (rule 9), or split per theme. |

## Decisions needed

- Q-099-05: whether build dependencies of the headless crates are inside the allow-list.
- Q-112-09: the Markdown link and image policy (also Q-020-02 to Q-020-04).
- Whether third-party names may stay under `references/` (rule 10): the owner's decision.
