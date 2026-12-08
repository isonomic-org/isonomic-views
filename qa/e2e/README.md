# Views end-to-end checks

`examples/host-demo/tests/e2e.rs` (cases in `tests/e2e_cases/`, one file per area) drives
the demo app the way a reader does: the pointer (press, hover, right and double click, a
drag that selects text), the keyboard and the focus order (Tab, Enter, space, stray keys),
the wheel, window sizes from 1 by 1 to 1600 by 1000, quick repeated input, source that
streams in or is edited, and a lot of data (500 and 10 000 orders). Each case starts a new
app in a headless window.

The cases are part of `cargo test`. A case that waits on a known issue names the issue
and is skipped; `--include-ignored` runs it too and `--ignored` runs only those, and their
results are reported without failing the run. No case asserts on how long something takes,
so a slow or busy machine passes too; the time of each case is in `status.md`.

The runner reads `cargo test`'s own arguments: name filters, `--exact`, `--skip <name>`,
`--list`, `--ignored` and `--include-ignored`. Flags such as `--test-threads 1` are
accepted and change nothing (the cases run one at a time on the main thread); a flag it
does not know stops the run with exit code 2.

```
cargo test -p views-host-demo --test e2e                       # what CI runs
cargo test -p views-host-demo --test e2e -- --include-ignored  # known issues too
cargo test -p views-host-demo --test e2e -- tab                # cases named *tab*
cargo test -p views-host-demo --test e2e -- --list             # the case names
```

## A recorded run

```
qa/e2e/run.sh <out-dir> [--include-ignored] [case-filter]
```

builds the release profile (`QA_E2E_PROFILE=debug` for the other), runs the cases with
`HOST_DEMO_E2E_OUT` set, and writes:

| Path | What |
| --- | --- |
| `status.md` | one row per case: result, issue, time or failure and the last step |
| `cases/<case>/frame-NNN.png` | what the window showed after each step |
| `cases/<case>/steps.txt` | the steps, one per frame |
| `cases/results.tsv` | the table behind `status.md` |
| `videos/<case>.mp4` | the frames at two a second, when `ffmpeg` is installed |
| `e2e.log` | the build and test output |

## On every system

`.github/workflows/views-qa.yml` runs `run.sh` nightly and by hand on the machines in the
repository variable `ISONOMIC_QA_MACHINES` (Linux, macOS and Windows, as JSON:
`[{"name": "mac-1", "os": "macos", "labels": ["self-hosted", "mac-1"]}]`), and on GitHub's Linux and Windows machines for a system with none
listed. Each machine's output folder is a run artifact for 7 days, and the Report job
shows every machine's table in the run's summary. All machines run the same job, so the
steps cannot drift apart between them.

Where no headless renderer starts, the cases still run and `steps.txt` is written, but no
frames or videos.

## Adding a case

Write a function in the file of its area in `tests/e2e_cases/` (or a new file, listed in
`AREAS` in `e2e_cases/mod.rs`) that opens a `Demo`, acts through its helpers (each one draws
and records a step), and asserts on the app's state, the host and the drawn elements. Add
it to that file's `CASES`. Keep it free of wall-clock limits. If it fails because of a product bug, file the issue and set `known` to its
link.
