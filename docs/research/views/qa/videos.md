# Videos

Two sets: clips of the reference behaviour, which were recorded on 6 December 2026, and
clips of the engine itself, which were not recorded (the renderer was not built for this
sweep) and are listed with exact capture scripts.

Video files are not committed (rule 9 keeps every file under 20 KB). Recorded clips are in
the research media store; each row gives the object name under
`<research-media-store>/views/`. The store's location is not written in this repository:
ask Omar for it. All clips are H.264 mp4, 1280 by 720, 15 frames a second,
6 to 15 seconds, 46 KB to 224 KB.

## A. Reference clips (recorded)

Each clip loads a public demo page and performs scripted steps. The scenarios are in
[videos/reference-clips.json](videos/reference-clips.json); the recorder is in section C.
Every step ran without an error, and a contact sheet of four frames per clip was looked at
to confirm that the clip shows the interaction named.

| Clip | Features, cases | Page | Steps | What it shows | Object |
| --- | --- | --- | --- | --- | --- |
| `ref-tabs-keyboard` | V-055, K12 | <https://www.w3.org/WAI/ARIA/apg/patterns/tabs/examples/tabs-automatic/> | click tab; press ArrowRight x3; press Home; press End; press ArrowLeft x2; press Tab | Arrow keys move between tabs and select; Home and End; Tab goes into the panel. | `20261206-080751-ref-tabs-keyboard.mp4` |
| `ref-dialog-focus-trap` | V-061, K15 | <https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/examples/dialog/> | click button "Add Delivery Address"; press Tab x7; press Shift+Tab x2; press Escape; wait 800 ms | Focus moves into the dialog, cycles with Tab and Shift+Tab, Escape closes and focus returns to the opener. | `20261206-080744-ref-dialog-focus-trap.mp4` |
| `ref-menu-button` | V-064, K14 | <https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/examples/menu-button-actions/> | focus button "Actions"; press Enter; press ArrowDown x3; press Home; press End; press Escape; press ArrowDown; type `d`; press Enter | Enter opens, arrows move, Home and End, Escape closes, a typed letter jumps, Enter chooses. | `20261206-080746-ref-menu-button.mp4` |
| `ref-combobox-filter` | V-049 | <https://www.w3.org/WAI/ARIA/apg/patterns/combobox/examples/combobox-autocomplete-list/> | click combobox; type `a`; press ArrowDown x3; press Enter; press Escape x2; type `ne`; press ArrowDown x2; press Escape | Typing filters the list, arrows move, Enter picks, Escape clears. | `20261206-080743-ref-combobox-filter.mp4` |
| `ref-slider-keys` | V-037, K07 | <https://www.w3.org/WAI/ARIA/apg/patterns/slider/examples/slider-color-viewer/> | focus slider; press ArrowRight x5; press PageUp x3; press End; press Home; drag slider #1; wait 500 ms | Arrow, Page, Home and End keys, then a pointer drag of a second thumb. | `20261206-080748-ref-slider-keys.mp4` |
| `ref-radio-group` | V-042, K09 | <https://www.w3.org/WAI/ARIA/apg/patterns/radio/examples/radio/> | click radio; press ArrowDown x3; press ArrowUp; press Tab; press ArrowRight x2 | Arrows move and select inside a group; Tab leaves it (one tab stop). | `20261206-080746-ref-radio-group.mp4` |
| `ref-accordion` | V-055, K13 | <https://www.w3.org/WAI/ARIA/apg/patterns/accordion/examples/accordion/> | click button "Billing Address"; click button "Shipping Address"; press Shift+Tab; press Enter; press Tab x3 | Headers open one section and close the other; Enter toggles from the keyboard. | `20261206-080741-ref-accordion.mp4` |
| `ref-table-sort` | V-070 | <https://www.w3.org/WAI/ARIA/apg/patterns/table/examples/sortable-table/> | click button "First Name"; click button "First Name"; click button "Company"; click button "Company"; wait 600 ms | Header buttons cycle ascending and descending with a direction mark. | `20261206-080750-ref-table-sort.mp4` |
| `ref-date-picker` | V-040, K11 | <https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/examples/datepicker-dialog/> | click button "Choose Date"; press ArrowRight x3; press ArrowDown x2; press PageDown x2; press Home; press Enter; wait 800 ms | Arrows by day and week, Page keys by month, Home, Enter picks and closes. | `20261206-080744-ref-date-picker.mp4` |
| `ref-tree-keys` | V-074 | <https://www.w3.org/WAI/ARIA/apg/patterns/treeview/examples/treeview-1a/> | click treeitem; press ArrowRight x2; press ArrowDown x3; press ArrowLeft x2; type `r`; press End; press Home | Right opens and enters, Left closes and leaves, typing jumps, Home and End. | `20261206-080752-ref-tree-keys.mp4` |
| `ref-spinbutton` | V-035, K05 | <https://www.w3.org/WAI/ARIA/apg/patterns/spinbutton/examples/datepicker-spinbuttons/> | focus spinbutton; press ArrowUp x4; press PageUp x2; press Home; press End; press Tab; press ArrowDown x3 | Arrow and Page keys step, Home and End go to the limits. | `20261206-080748-ref-spinbutton.mp4` |
| `ref-rating-slider` | V-043, K10 | <https://www.w3.org/WAI/ARIA/apg/patterns/slider/examples/slider-rating/> | focus slider; press ArrowRight x6; press ArrowLeft x2; press Home; press End | A rating operated by arrow keys, Home and End: the keys `Rating` lacks. | `20261206-080747-ref-rating-slider.mp4` |
| `ref-carousel` | V-075 | <https://www.w3.org/WAI/ARIA/apg/patterns/carousel/examples/carousel-1-prev-next/> | click button "Next Slide"; click button "Next Slide"; click button "Previous Slide"; wait 2500 ms | Next and previous buttons; rotation pauses on interaction. | `20261206-080742-ref-carousel.mp4` |
| `ref-toast-queue` | V-065 | <https://sonner.emilkowal.ski/> | click button "Render a toast"; click button "Render a toast"; click button "Render a toast"; click button "Render a toast"; wait 1500 ms; hover [data-sonner-toast]; wait 2500 ms | Four toasts stack with a visible limit; hovering expands the stack and pauses dismissal. | `20261206-080751-ref-toast-queue.mp4` |
| `ref-streaming-markdown` | V-020, V-003 | <https://thetarnav.github.io/streaming-markdown/> | wait 9000 ms; wheel 600; wait 3000 ms | Markdown rendered while it streams: text only ever appends, nothing re-flows above. | `20261206-080749-ref-streaming-markdown.mp4` |
| `ref-list-auto-animate` | V-087, V-083 | <https://auto-animate.formkit.com/> | wheel 900; wait 800 ms; click button #2; click button #3; click button #2; wait 1500 ms | List items animate on add, remove and reorder with no per-item configuration. | `20261206-080745-ref-list-auto-animate.mp4` |
How to use them: put a reference clip beside the engine clip of the same feature (section
B) and compare key by key. Differences are either a finding against the component library
(the control's own behaviour) or against the renderer (focus, layering, state).

## B. Engine clips (not recorded: capture scripts)

**Why not recorded**: the playground needs the renderer crates, which were not built for
this sweep. Record these on a machine that can run `cargo run -p views-playground` (Linux with Vulkan or
the software driver, or macOS).

**Common script** (Linux, virtual display). The playground window is 1280 by 820: a toolbar
on top with the example buttons on the left and "Replay as a stream" at the right end, the
source in the left 42 percent, the view on the right, 140 px of diagnostics at the bottom.

```sh
Xvfb :99 -screen 0 1280x900x24 & sleep 1
cargo build -p views-playground
DISPLAY=:99 target/debug/views-playground & sleep 4
win=$(DISPLAY=:99 xdotool search --name "" | tail -1)
DISPLAY=:99 xdotool windowmove "$win" 0 0

load() {   # load a corpus view into the source editor
  DISPLAY=:99 xclip -selection clipboard < "corpus/$1.view"
  DISPLAY=:99 xdotool mousemove 270 400 click 1 key ctrl+a key ctrl+v
  sleep 1
}
replay() { DISPLAY=:99 xdotool mousemove 1190 22 click 1; }   # "Replay as a stream"
pane()   { DISPLAY=:99 xdotool mousemove $((540 + $1)) $((44 + $2)); }  # pane-relative point
clip()   { ffmpeg -nostdin -loglevel error -y -f x11grab -video_size 1280x900 -framerate 15 \
             -i :99 -c:v libx264 -pix_fmt yuv420p "$1.mp4" & rec=$!; }
done_()  { sleep 1; kill -INT "$rec"; wait "$rec"; }   # then copy "$1.mp4" to the media store
```

Positions inside the view (`pane x y`) depend on the view's layout and the pane's width.
For views that have a `.drag` file, its first two numbers are the point the headless shot
presses in its own window: a starting guess here, to confirm. In every case take one
screenshot first
(`DISPLAY=:99 import -window root shot.png`) and read the point off it. Keyboard-driven
clips need only the first click into the pane.

| Clip | Features | Script (after the common script) | Must show |
| --- | --- | --- | --- |
| `eng-stream-dashboard` | V-001 to V-003, V-097 | `load sales-dashboard; clip eng-stream-dashboard; replay; sleep 25; done_ eng-stream-dashboard` | Content appears top to bottom; nothing already drawn moves; no raw markup; charts appear whole. |
| `eng-stream-keeps-state` | V-002 | `load todo-list; clip ...; replay; sleep 3; pane 200 120; xdotool click 1 type "milk"; sleep 20; done_ ...` | Text typed into the first field during the stream stays, with its caret, until the stream ends. |
| `eng-edit-keeps-focus` | V-002, V-101 | `load seat-cost-calculator; clip ...; pane 200 150; xdotool click 1; xdotool mousemove 270 80 click 1 key End type " "; sleep 2; done_ ...` | An edit in the source re-renders without resetting the slider. |
| `eng-diagnostics` | V-008, V-102 | `load todo-list; clip ...; xdotool mousemove 270 200 click 1 type "<Buton>x</Buton>"; sleep 3; done_ ...` | A diagnostic with line, column, code and a hint appears as the last character is typed; the view shows a placeholder. |
| `eng-slider-reactive` | V-006, V-037 | `load seat-cost-calculator; clip ...; pane 80 150; xdotool mousedown 1 mousemove_relative 300 0 mouseup 1; xdotool key Left Left Home End; done_ ...` | The stat follows the thumb in the same frame; keys step the value. |
| `eng-form-errors` | V-041, V-044 | `load account-signup; clip ...; pane <email field>; xdotool click 1 type "not-an-email" key Tab type "secret"; pane <submit button>; xdotool click 1; sleep 2; done_ ...` | Error text and the danger ring appear on the press and clear on the fixing keystroke; the password is masked. |
| `eng-radio-rating` | V-042, V-043 | `load account-signup; clip ...; pane <radio>; xdotool click 1 key Down Down Up; pane <star 4>; xdotool click 1; done_ ...` | Arrow keys move the radio choice; a click sets the rating; note that arrow keys do nothing on the rating. |
| `eng-dialog` | V-061 | `load task-dialog; clip ...; pane <x y from task-dialog.drag>; xdotool click 1; sleep 1; xdotool key Tab Tab Tab shift+Tab Escape; sleep 1; done_ ...` | The dialog opens over the window, focus cycles inside it, Escape closes it and focus returns. |
| `eng-confirm-toast` | V-062, V-065 | `load file-actions; clip ...; pane <x y from file-actions.drag>; xdotool click 1 key Down Down Return; sleep 1; xdotool key Escape; sleep 1; (repeat, then key Return); sleep 3; done_ ...` | The menu opens and closes; the question appears; Escape declines and nothing happens; Enter agrees and a toast shows. |
| `eng-popover` | V-063 | `load order-filters; clip ...; pane <x y from order-filters.drag>; xdotool click 1; sleep 1; xdotool key Tab space Escape; done_ ...` | The panel opens beside its button, a control inside works, Escape closes it. |
| `eng-select-text` | V-025 | `load selected-text; clip ...; pane <x0 y0>; xdotool mousedown 1 mousemove_relative 400 120 mouseup 1 key ctrl+c; done_ ...` (points from `selected-text.drag`) | One selection runs across blocks in the selection colour. |
| `eng-inline-links` | V-018, V-093 | `load inline-text; clip ...; pane <link>; sleep 1; xdotool mousedown 1; sleep 1; xdotool mouseup 1; done_ ...` | Hand cursor, hover look, pressed look on the link. |
| `eng-clamp-expand` | V-026 | `load reading-list; clip ...; pane <"Show more">; xdotool click 1; sleep 1; xdotool click 1; done_ ...` | The text opens and the link reads "Show less"; then closes. |
| `eng-timer` | V-079, V-012 | `load focus-timer; clip ...; pane <start button>; xdotool click 1; sleep 12; done_ ...` | The display changes once a second without skipping; the progress bar follows. |
| `eng-request-states` | V-011, V-066 | `load sales-report; clip ...; pane <x y from sales-report.drag>; xdotool click 1; sleep 3; done_ ...` | The button disables, a spinner and skeleton show while pending, then the report. |
| `eng-tabs-accordion` | V-055 | `load faq; clip ...; pane <first header>; xdotool click 1 key Tab space Tab space; done_ ...` | Sections open and close from pointer and keyboard. |
| `eng-table-select` | V-069, V-025 | `load open-tickets; clip ...; pane <cell>; xdotool mousedown 1 mousemove_relative 300 60 mouseup 1; done_ ...` | Table cells select as text across rows. |
| `eng-theme` | V-092 | Run each of the above again after switching the system theme to dark. | Same behaviour; tokens re-colour. |

A change that would make these scripts exact and repeatable: let the playground take
`--file <view>`, `--replay` and `--press x,y` arguments (strategy V-103), so no clipboard
or guessed coordinates are needed. With that, each row becomes one command.

## C. The recorder for section A

Run on any machine with Node and Playwright with its Chromium (`NODE_PATH` pointing at
Playwright's `node_modules`). It writes one `.webm` per scenario; convert with the `ffmpeg`
line below.

```js
// rec.js <scenarios.json> <out-dir> [id]
const { chromium } = require('playwright');
const fs = require('fs'); const path = require('path');
(async () => {
  const [file, out, only] = process.argv.slice(2);
  const list = JSON.parse(fs.readFileSync(file, 'utf8')).filter(s => !only || s.id === only);
  const size = { width: 1280, height: 720 };
  const browser = await chromium.launch();
  for (const s of list) {
    const tmp = fs.mkdtempSync(path.join(out, 'tmp-'));
    const context = await browser.newContext({ viewport: size, recordVideo: { dir: tmp, size } });
    const page = await context.newPage();
    const notes = [];
    try { await page.goto(s.url, { waitUntil: 'load', timeout: 45000 }); }
    catch (e) { notes.push('load: ' + String(e.message).split('\n')[0]); }
    await page.waitForTimeout(800);
    for (const [i, st] of s.steps.entries()) {
      try {
        if (st.wait) { await page.waitForTimeout(st.wait); continue; }
        if (st.press) {
          for (let k = 0; k < (st.times || 1); k++) {
            await page.keyboard.press(st.press); await page.waitForTimeout(st.gap || 450);
          }
          continue;
        }
        if (st.type) { await page.keyboard.type(st.type, { delay: 140 }); await page.waitForTimeout(400); continue; }
        if (st.wheel) { await page.mouse.wheel(0, st.wheel); await page.waitForTimeout(400); continue; }
        let loc = st.css ? page.locator(st.css)
          : st.text ? page.getByText(st.text, { exact: !!st.exact })
          : page.getByRole(st.role, st.name ? { name: st.name } : {});
        loc = loc.nth(st.nth || 0);
        await loc.scrollIntoViewIfNeeded({ timeout: 5000 });
        if (st.do === 'hover') await loc.hover({ timeout: 5000 });
        else if (st.do === 'focus') await loc.focus({ timeout: 5000 });
        else if (st.do === 'drag') {
          const b = await loc.boundingBox();
          await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2); await page.mouse.down();
          await page.mouse.move(b.x + b.width / 2 + st.dx, b.y + b.height / 2 + (st.dy || 0), { steps: 20 });
          await page.mouse.up();
        } else await loc.click({ timeout: 5000 });
        await page.waitForTimeout(st.after || 700);
      } catch (e) { notes.push('step ' + i + ': ' + String(e.message).split('\n')[0].slice(0, 110)); }
    }
    await page.waitForTimeout(600);
    const video = page.video(); await context.close();
    fs.renameSync(await video.path(), path.join(out, s.id + '.webm'));
    fs.rmSync(tmp, { recursive: true, force: true });
    console.log(s.id + ': ' + (notes.length ? notes.join(' | ') : 'ok'));
  }
  await browser.close();
})().catch(e => { console.error(String(e.message).split('\n')[0]); process.exit(1); });
```

```sh
node rec.js docs/research/views/qa/videos/reference-clips.json out
for f in out/*.webm; do
  ffmpeg -nostdin -loglevel error -y -i "$f" -c:v libx264 -preset veryfast -crf 28 \
    -pix_fmt yuv420p -r 15 -an -movflags +faststart "${f%.webm}.mp4"
done
```

## D. Reference pages not yet recorded

Worth a clip each when section A is extended; the step lists follow the same scenario
format.

| Features | Page | Steps to script |
| --- | --- | --- |
| V-070 | <https://tanstack.com/table/latest/docs/framework/react/examples/sorting> | click a header three times; shift-click a second header |
| V-070 | <https://tanstack.com/table/latest/docs/framework/react/examples/pagination> | next, last, change the page size |
| V-072 | <https://recharts.github.io/en-US/examples/StackedBarChart/> | hover across bars; click a legend entry |
| V-047 | <https://react-hook-form.com/get-started> | submit empty; fix one field; submit |
| V-049 | <https://react-spectrum.adobe.com/react-aria/ComboBox.html> | type, arrows, Enter; async example |
| V-050 | <https://react-spectrum.adobe.com/react-aria/DateRangePicker.html> | open; click a start; hover; click an end |
| V-059 | <https://react-resizable-panels.vercel.app/> | drag a handle; arrow keys on a focused handle |
| V-083 | <https://dndkit.com/> | drag an item; Space, arrows, Space on a focused item |
| V-060 | <https://www.radix-ui.com/primitives/docs/components/tooltip> | hover the trigger; move to a neighbour; focus by Tab |
| V-063 | <https://floating-ui.com/docs/flip> | scroll the demo so the popup flips |
| V-033 | <https://mermaid.live/> | type three nodes and edges; watch the layout change |
| V-057 | <https://tailwindcss.com/docs/responsive-design> | resize the container-query demo |
