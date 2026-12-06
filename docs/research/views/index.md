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

