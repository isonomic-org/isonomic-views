# Views research sweep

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
| 1 | Engine | V-001 to V-016, V-101 to V-103 | [features](features/01-engine.md) | [references](references/01-engine.md) | [strategy](strategy/01-engine.md) | [qa](qa/01-engine.md), [qa b](qa/01-engine-b.md) |
| 2 | Text and content | V-017 to V-027 | [features](features/02-text.md) | [references](references/02-text.md) | [strategy](strategy/02-text.md) | [qa](qa/02-text.md) |
| 3 | Media and drawing | V-028 to V-033, V-104 to V-106 | [features](features/03-media.md) | [references](references/03-media.md) | [strategy](strategy/03-media.md) | [qa](qa/03-media.md) |
| 4 | Forms | V-034 to V-052 | [features](features/04-forms.md) | [references](references/04-forms.md) | [strategy](strategy/04-forms.md) | [qa](qa/04-forms.md), [qa b](qa/04-forms-b.md) |
| 5 | Layout | V-053 to V-059, V-107, V-108 | [features](features/05-layout.md) | [references](references/05-layout.md) | [strategy](strategy/05-layout.md) | [qa](qa/05-layout.md) |
| 6 | Overlays and feedback | V-060 to V-068 | [features](features/06-overlays.md) | [references](references/06-overlays.md) | [strategy](strategy/06-overlays.md) | [qa](qa/06-overlays.md) |
| 7 | Data display | V-069 to V-075, V-109 to V-111 | [features](features/07-data.md) | [references](references/07-data.md) | [strategy](strategy/07-data.md) | [qa](qa/07-data.md) |
| 8 | Behaviour | V-076 to V-090 | [features](features/08-behaviour.md) | [references](references/08-behaviour.md) | [strategy](strategy/08-behaviour.md) | [qa](qa/08-behaviour.md) |
| 9 | Quality | V-091 to V-100, V-112 to V-114 | [features](features/09-quality.md) | [references](references/09-quality.md) | [strategy](strategy/09-quality.md) | [qa](qa/09-quality.md) |

## Coverage

Two passes, both on 6 December 2026. The first covered every row of `FEATURES.md`; the
second completed the rows the first left in part and covered the fourteen features the
sweep found (V-101 to V-114). Counts: 114 features in the inventory; 357 reference rows
over 130 repositories with 631 paths, each checked against the repository's tree; 9
strategy files; 11 QA files with 915 numbered cases; 16 reference clips recorded and 18
engine clips scripted.

### Covered in full (inventory, references, strategy, QA cases)

| Group | Features |
| --- | --- |
| Engine | V-001 to V-016, V-101 to V-103 |
| Text and content | V-017 to V-027 |
| Media and drawing | V-028 to V-033, V-104 to V-106 |
| Forms | V-034 to V-052 |
| Layout | V-053 to V-059, V-107, V-108 |
| Overlays and feedback | V-060 to V-068 |
| Data display | V-069 to V-075, V-109 to V-111 |
| Behaviour | V-076 to V-090 |
| Quality | V-091 to V-100, V-112 to V-114 |

Where the second pass's entries are: the inventory of a V-1NN feature is under "Not in the
checklist" in its group's file; its references are the last rows of the group's table; its
strategy and QA cases are sections near the end of the group's files.

### Limits of what "covered" means

| Item | Limit |
| --- | --- |
| V-109 Large tables through the grid engine | covered from this engine's side only (the limit, the hand-off, the boundary); the grid itself belongs to the grid engine's research, and who owns the adapter is open |
| V-048 Invalid ring | waits on a component library change; the strategy says which |
| V-013 Shared state | waits on a shared-state store (#9) |
| Cases marked "Wanted:" | acceptance tests for behaviour that does not exist yet; they cannot pass today |

### Not covered

| Item | Why |
| --- | --- |
| Engine clips (qa/videos.md section B) | not recorded: the renderer was not built for this sweep; exact capture scripts are listed |
| Reference clips for 12 further pages (qa/videos.md section D) | pages checked to load; step lists given, not yet recorded |
| Clips for the second pass's features | none recorded or scripted |
| "Decisions needed" lists at the end of each QA file | over 80 behaviours the spec does not define; each needs a decision before its case can pass or fail |
| What each reference file does in detail | paths were checked to exist; the "what to take" column is a reading note, not a line-by-line review |
| The research repository's own layout | this folder follows the layout named in the brief; the research repository had no `views/` folder to copy from on 6 December 2026 |
| Third-party names (rule 10) | they stay under `references/` and in `qa/videos.md` until the owner decides; the second pass added rows in the same places |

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
6. The hygiene check knows one older name; it does not look for account numbers, storage
   addresses or the wider names of rule 10, and the dependency check does not hold rule 4
   (strategy V-099, V-113). Both are small `xtask` additions.
7. A model has no way to learn that maps, players and embeds are a `Slot`: the guide does
   not say so and an unknown tag's hint cannot point there (strategy V-104, V-107).
