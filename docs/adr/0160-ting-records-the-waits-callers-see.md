# 0160. Ting records the waits callers see and every job's stages

- Date of the decision: 2026-12-21; approved by Bob 2026-12-21
- Decided by: Bob, step 2 (Director-Ting #31111), and his rulings on the command, its form and the keeping (Director-Ting
  #31266). The designer drafted the text and made the choices marked below.
- Status: **Accepted.** Bob approved the revision as submitted (creator #31642, 2026-12-21 23:35 CST: "he approved
  the 1.2 spec revision when it was submitted ... nothing waits on him for it. Proceed."). The choices marked below as
  the designer's are approved with it.

## What changed in the spec

- **New rule 82.** `ccting-telemetry.db` in the state folder, written by the server and the builder off the answer
  path. A call never waits for it, and a row that cannot be written is dropped, as rule 74 drops a fault line.
  - **Waits:** one row per call that waited. It records when, the repository, the tool or command, the folder, the test
    and run, how long, the cause, the job and how the call ended. The causes:
    - `building`;
    - `pin-move`;
    - `dirty-sync`;
    - `queue`;
    - `cold-slot`;
    - `graph-below`;
    - `writer-lock`.
  - **Jobs:** one row per job. It records the kind, the graph or own layer, the folder, the queued, started and
    finished times, the outcome, whether a caller asked for it, each stage's time (scan, extract, resolve, synthesis,
    write, publish), and the file and reference counts.
  - **Tests and runs:**
    - a caller names its test and run with `CCTING_TEST` and `CCTING_TEST_RUN`, or the `Ccting-Test` and
      `Ccting-Test-Run` headers over HTTP;
    - a test is its repository and its name, and a run is the test and a run identity;
    - a run's waits are the rows that carry both.
  - **Keeping:** rows are kept for the repository's window, 30 days unless its `ccting.json` sets
    `"telemetry": {"windowDays": <n>}`. Past it, the wait rows of each test's newest runs are still kept, at least 5
    runs per test unless `"telemetry": {"minTestRuns": <n>}` sets another number.
  - **`ccting telemetry`** prints CSV: one header line, then one line per wait for the repository of the folder it
    runs in. `--jobs` prints the job rows instead.
- **Rule 17.** The maintenance window removes telemetry past its keeping.

## Why

- **Bob's step 2:** "caller-wait telemetry" (#31111). The brief: "minimize waits, independent maintenance, and
  telemetry DB tracking wait causes, stages, frequency and time".
- **Bob's rulings, verbatim:** "telemtry the command is "ting telemetry" and it's report is csv format; a minimum of
  the last 5 test runs retained for a test; and 30 day window both as per repo configuration values." (#31266).
- **The fault log counts failures, not waits.** Rule 74 logs a call that got guidance, or a job past its deadline.
  A call that waited 9 seconds and then answered leaves no trace today, and that is the wait Bob wants to drive down.

## Choices the designer made

- **How a test and its runs relate to caller waits, without assuming Jin.** Director-Ting asked for this to be made
  explicit (#31266).
  - Ting cannot tell that a caller is a test, so the caller says so. A test runner sets two values, the test's name and
    one run's identity, and every wait row records them.
  - Jin, make, cargo, pytest or a script may set them alike, and Ting reads no runner's records.
  - The names `CCTING_TEST`, `CCTING_TEST_RUN`, `Ccting-Test` and `Ccting-Test-Run` follow rule 0's `CCTING_*` and
    `Ccting-*` forms.
  - A call with a test and no run identity belongs to that test's run of the empty identity, so its rows are still
    kept as a run.
- **Both guarantees hold at once.** The window removes rows by age, but never the wait rows of a test's newest runs
  up to the minimum, so a test that last ran two months ago keeps its last 5 runs.
- **The repository's values come from its `ccting.json`,** under one `"telemetry"` object, as Bob said "as per repo
  configuration values". The defaults are Bob's numbers.
- **The CSV lists rows, not totals.** Bob asked for a CSV report. Rows let any tool sum by cause, test or run, where a
  fixed summary would choose the sums. `--jobs` gives the job rows the same way.
- **A database, off the answer path, lossy.** Bob's brief says DB. A telemetry write never slows or fails a call.
- **The causes are a closed list** tied to the rules that make a call wait. A new cause is a change to rule 82.

## For the reviewers

- **The command's name.** Bob wrote "ting telemetry". Ting's command is `ccting` (rule 0: one name everywhere; ADR
  0036), so the spec writes `ccting telemetry`. No existing command is called `telemetry`, and the draft's earlier
  `ccting waits` is gone. If Bob meant a separate `ting` command, that conflicts with rule 0.

## What is left

- Nothing in the text: Bob approved the revision (creator #31642).

## Bob's follow-up to the blind review (2026-12-21, Director-Ting #31426)

Bob's rulings, quoted as Director-Ting relayed them:

- "retain the last five runs per test plus the 30-day window, per-repo configuration". This settles question
  R12-TELEMETRY-FLOORS: the numbers are set per repository, as rule 82 already said. A value that is not a positive
  integer falling back to the default stays the designer's, proposed.
- "purge all records for a removed test file, not mere sparse absence". Rule 82 now purges a removed test's records,
  its newest runs included.

Proposed by the designer, not ruled: Ting cannot know a test's file from its name, since it assumes no runner, so a
runner names it in `CCTING_TEST_FILE` (`Ccting-Test-File` over HTTP, rules 0 and 21). A file counts as removed when the
commit at HEAD of the repository's main working tree no longer has it, read through ccvcslib, so a path a sparse set
leaves out never counts as removed.
