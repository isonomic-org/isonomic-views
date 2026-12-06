# Views research sweep, batch 1

Feature research for the Isonomic Views engine: what every feature and interaction is, how the
best existing codebases build the same thing, how this engine should build or harden it, and
how to test it. Written 6 December 2026 against `main` at `1fc9609` (catalog 0.1, component
library pin `5c64ff5`).

This folder is research. It changes no behaviour; `FEATURES.md`, `docs/parity.md` and
`docs/status.md` stay the record of what the engine does.

## Layout

| Folder | Holds | One file per |
| --- | --- | --- |
| [features/](features/) | The inventory: behaviour, interactions, edge cases, source and tests, gaps | group |
| [references/](references/) | Feature-for-feature references in other codebases, with paths | group, plus [repos.md](references/repos.md) |
| [strategy/](strategy/) | How to build or harden each feature here, in order, with the rules it must keep | group |
| [qa/](qa/) | Test plans: numbered cases with steps and expected results | group, plus [videos.md](qa/videos.md) |

Third-party project names appear only under `references/` and in `qa/videos.md`; the other
folders point there by reference number (`R-...`).

## Identifiers

- A feature is `V-NNN`, where `NNN` is its row in `FEATURES.md` (1 to 100). Features found by
  this sweep that have no row there are `V-1NN` and are listed in the group file under
  "Not in the checklist".
- A reference is `R-<group>-NN`. A test case is `Q-NNN-NN` (feature, then case).
- Marks are those of `FEATURES.md`: **done**, **partial**, **missing**.
- Priority: **P0** shipped behaviour every view depends on (harden and test first); **P1**
  next in "Order of work" of `docs/parity.md` (steps 3 to 7); **P2** steps 8 to 10; **P3**
  step 11 and anything waiting on another project.

## Groups

| # | Group | Features | Inventory | References | Strategy | QA |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Engine | V-001 to V-016 | [features](features/01-engine.md) | [references](references/01-engine.md) | [strategy](strategy/01-engine.md) | [qa](qa/01-engine.md) |
| 2 | Text and content | V-017 to V-027 | [features](features/02-text.md) | [references](references/02-text.md) | [strategy](strategy/02-text.md) | [qa](qa/02-text.md) |
| 3 | Media and drawing | V-028 to V-033 | [features](features/03-media.md) | [references](references/03-media.md) | [strategy](strategy/03-media.md) | [qa](qa/03-media.md) |
| 4 | Forms | V-034 to V-052 | [features](features/04-forms.md) | [references](references/04-forms.md) | [strategy](strategy/04-forms.md) | [qa](qa/04-forms.md) |
| 5 | Layout | V-053 to V-059 | [features](features/05-layout.md) | [references](references/05-layout.md) | [strategy](strategy/05-layout.md) | [qa](qa/05-layout.md) |
| 6 | Overlays and feedback | V-060 to V-068 | [features](features/06-overlays.md) | [references](references/06-overlays.md) | [strategy](strategy/06-overlays.md) | [qa](qa/06-overlays.md) |
| 7 | Data display | V-069 to V-075 | [features](features/07-data.md) | [references](references/07-data.md) | [strategy](strategy/07-data.md) | [qa](qa/07-data.md) |
| 8 | Behaviour | V-076 to V-090 | [features](features/08-behaviour.md) | [references](references/08-behaviour.md) | [strategy](strategy/08-behaviour.md) | [qa](qa/08-behaviour.md) |
| 9 | Quality | V-091 to V-100 | [features](features/09-quality.md) | [references](references/09-quality.md) | [strategy](strategy/09-quality.md) | [qa](qa/09-quality.md) |

## Coverage

Filled in as each group lands; see the end of this file.

Batch 1 covers every row of `FEATURES.md` and fourteen further features the sweep found.
Counts: 114 features in the inventory; 292 reference rows over 99 repositories with 549
paths, each checked against the repository's tree; 9 strategy files; 12 QA files with about
810 numbered cases; 16 reference clips recorded and 18 engine clips scripted.

### Covered in full (inventory, references, strategy, QA cases)

| Group | Features |
| --- | --- |
| Engine | V-001 to V-011, V-013, V-014, V-016 |
| Text and content | V-017, V-018, V-020, V-021, V-023 to V-027 |
| Media and drawing | V-028 to V-033 |
| Forms | V-034 to V-044, V-046, V-047, V-049 to V-052 |
| Layout | V-053 to V-059 |
| Overlays and feedback | V-060 to V-068 |
| Data display | V-069 to V-075 |
| Behaviour | V-076 to V-090 |
| Quality | V-091 to V-098, V-100 |

### Covered in part

| Feature | Has | Lacks |
| --- | --- | --- |
| V-012 Host clock | inventory, strategy, QA | a reference row (no project studied passes time in through the host) |
| V-015 `random()` | inventory, strategy, QA | a reference row |
| V-019 Inline tags in more places | inventory, strategy, QA inside Q-068-04 and Q-018 | its own QA table and reference rows (it reuses V-018's) |
| V-022 Quote, figure | inventory, strategy, one reference, one QA case | a full QA table (P3) |
| V-045 `isEmail()`, `endsWith()` | inventory, strategy note, QA | a reference row |
| V-048 Invalid ring | inventory, strategy, one QA case | a reference row; needs a component library change first |
| V-099 Headless crates | inventory, QA | a reference row and a strategy entry (nothing to change) |
| V-101 to V-103 | inventory, strategy notes, QA | reference rows |
| V-105, V-106, V-111, V-114 | inventory, strategy, a reference or a QA case each | full QA tables |

### Not covered

| Item | Why |
| --- | --- |
| V-104 Maps, audio, video, embeds | by design a host `Slot`; nothing to research in the engine beyond V-031 |
| V-107 Unknown-tag placeholder, V-108 sticky header, V-110 circular progress, V-112 security posture, V-113 CI hygiene | inventory entry only; touched in passing by other features' strategy |
| V-109 Large tables through the grid engine | belongs to the grid engine's research |
| Engine clips (qa/videos.md section B) | not recorded: the renderer could not be built on the job machine; exact capture scripts are listed |
| Reference clips for 12 further pages (qa/videos.md section D) | pages checked to load; step lists given, not yet recorded |
| "Decisions needed" lists at the end of each QA file | about 70 behaviours the spec does not define; each needs a decision before its case can pass or fail |
| The research repository's own layout | this folder follows the layout named in the brief; the research repository had no `views/` folder to copy from on 6 December 2026 |

## Findings worth acting on first

1. The component library at `UI_REF` already holds most widgets marked missing in groups 4
   to 8 (see [references/repos.md](references/repos.md)); the work is catalog entries,
   bindings and tests.
2. Floods are the open safety gap: a `Timer` can drive unlimited `notify`, `query` and
   state growth (strategy V-005, V-010, V-065).
3. Keyed loop instances (strategy V-002, V-080) unblock table sorting, reordering,
   virtualization and transitions; do them before any of those.
4. One layer list for dialogs, popovers, menus and questions (strategy group 6) replaces
   three special cases and fixes Escape and focus return everywhere.
5. Several corpus views are the only example of a component (`Timer`, `Tabs`, `Slot`,
   `ScrollArea`, `Kbd`, `Else` each appear in one view); the corpus should grow with the QA
   cases.
