# QA plans: conventions

One file per group (the engine and forms have two each). Each feature has a table of cases
`Q-<feature>-<case>`. A case is written so that someone who has never seen the engine can
run it: what to set up, what to do, and what must be true afterwards.

## Levels

| Level | Meaning | Where it runs |
| --- | --- | --- |
| U | Unit test in a headless crate | `cargo test` |
| P | Property test (generated inputs, an invariant) | `cargo test` |
| F | Fuzz target | by hand or nightly, never in the required checks |
| UI | Renderer test with the fixture host and clock, on the main thread | `cargo test --workspace` (needs a GPU or the software driver) |
| S | Screenshot of a corpus view, light and dark | `cargo xtask screenshots`; a person looks at every one |
| M | Manual pass in the playground | `cargo run -p views-playground` |
| V | Video (see [videos.md](videos.md)) | recorded on a machine with a display |

## Rules for every case

- **Hermetic** (rule 8): no network and no real timers. Time is the fixture clock; requests
  are settled by the test; images are granted bytes.
- **Both themes** for every S and V case.
- **Three ways in** for every UI case that has state: the view set whole (`set_source`),
  streamed (`append` in chunks of 1, 6 and 64 bytes), and after an unrelated edit
  (`apply_edits`). The expected result must be the same in all three. A case names an
  exception when it has one.
- **Wanted behaviour**: a case for a feature marked missing or partial describes the
  behaviour to build and is the acceptance test for it. Its Expected column starts with
  "Wanted:". A case that records today's behaviour where it differs from what is wanted
  starts with "Today:".
- **Undecided results**: where the spec does not say what happens, the case says "as
  documented" and the first job is to decide it and write it in `docs/spec/`. These are
  listed again at the end of each file under "Decisions needed".

## Passes

Every feature gets the passes below that apply to it; the per-feature tables hold the
specific cases, and these are the questions to ask of each.

1. **Function**: does it do what the catalog says, with every prop at its default, at each
   allowed value and at an illegal value?
2. **Data**: null, empty, one item, the limit, the limit plus one, the wrong type.
3. **Streaming**: every chunk boundary; the feature half-written; the feature arriving
   after the reader has started using the view.
4. **Edits**: an unrelated edit, an edit to this node's props, the node removed, the node
   wrapped.
5. **Pointer**: hover, press, drag off, release, double click, right press, wheel.
6. **Keyboard**: Tab order, activation, arrows, Escape, Home and End, typing to find.
7. **Focus**: where it starts, where it goes on open and close, whether it survives
   streaming and edits.
8. **Themes and tokens**: light, dark, no raw values.
9. **Limits and abuse**: 500 of it, 2,000 nodes around it, a `Timer` driving it at 0.1 s.
10. **Host**: denied, granted, slow, failing.
11. **Accessibility**: role, name, value, state (once V-094 exposes them).
