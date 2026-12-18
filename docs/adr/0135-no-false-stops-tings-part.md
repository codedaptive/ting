# 0135. No false stops: Ting's part of house rule 3

- Date of the decision: 2026-12-18
- Decided by: Bob, house rule 3 (13:0x, creator #27986, REQUIRED;
  `~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`). Bob left each team to set its own deadlines. The
  numbers and the wording are the designer's, while Bob was away. These are Ting 1.1.4 items 1 and 15 to 17 on
  Orc-Ting's list.

## What changed in the spec

- **Rule 10, every job has a deadline from its start** (item 15).
  - A cold build: 60 minutes. A copy, a catch-up, a layer's build or any other job: 20 minutes. A sync or a fold: 10
    minutes. Three environment settings set other bounds.
  - The builder stops the job and starts its next one.
  - A job that does not stop within 30 seconds ends its builder process.
  - The stopped job is cut short (rule 56), so the next sync finishes it. Its caller gets a failure naming the
    deadline, and Ting does not queue it again in a loop.
- **Rule 10, `status` answers within 2 seconds** (item 16; `CCTING_STATUS_DEADLINE_MS`).
  - It always gives the root and the index's format and state.
  - It leaves out what it has not read in time, and names it: `Not read in time: <parts>`, and in JSON
    `notReadInTime`.
- **Rule 11, indexing starts when a folder opens** (item 17).
  - Some folders get an index on their first call: a registered folder, or a worktree a sibling's index can be copied
    into. An MCP session that opens in such a folder queues its build at once.
  - Other folders are not indexed by opening.
- **Rule 11, an overlay's paths are taken against the base's index, not its commit** (item 1, R6).
  - The paths the base's index holds with content other than its revision's are among those the layer compares.
  - The line for a layer that was cut short (ADR 0134) now refers to that set rather than listing its own.

## Why

- **The house rule.** Only a failing test or build may stop work. Every wait and run has a deadline, and a build past
  its deadline is killed and the next starts. Ting's part names `status` within its deadline, the overlay against
  the base index, the build deadline, and indexing on open.
- **Measured stops.** On 18 December, 3.1 slot-hours went to waits for Ting inside held slots
  (`BRIEF-jin-ting-dependency-2026-12-18.md`). Ting's own stops included:
  - a sync on 1.1.2 that hung 30 minutes with no builder job;
  - `status` on a built overlay taking over 10 seconds (Orc's demo-113-102736);
  - an overlay left pending forever by files staged in its base's working copy (R6, Dan's jj-integration, #27801).

## Choices the designer made in the wording

- **The deadlines are Orc-Ting's (#27988), one per kind of job.** A long job gets a longer deadline, as the house rule
  says. Measured for scale: a cold build of Ting's own repo took 5.5 minutes on 12-17, so 60 minutes is about ten
  times that.
  - The designer had first written a single no-progress deadline (10 minutes) with a 2-hour cap (commit 4253f6150c).
    Orc's per-kind timers replaced it before any order was cut, because they are simpler to build and to prove.
  - A deadline counts from the job's start, so a cold build waiting for a slot, or a layer waiting for its base, is
    not running out its time.
- **A stopped job is cut short, not lost.** Rule 56 already says the next sync finishes a cut-short job's work or
  starts it again. Rule 10's no-loop line still holds: Ting does not queue it again on its own.
- **Why 2 seconds for `status`.** It reads the format and state from the index's own metadata, which takes
  milliseconds. Counts, the changes on disk and the builder's answers are what can be slow, so they are what it
  leaves out. Jin 2.1.1 bounds `status` from its side, so Ting's bound has to sit below Jin's.
- **`status` still queues nothing.** Indexing on open comes from the session opening, not from `status`. That keeps
  rule 10's "reading it changes nothing" and ADR 0133.
- **Indexing on open adds no folder Ting would not index anyway.** Rule 0 and the fork leave a repo's first index to
  the user, so only folders that would get one on their first call start at once.
- **Item 18, logging each Ting tool fault to Dan's shared log, has no spec line yet.** The log's path and line form
  are Dan's, and they do not exist yet. The line follows once Dan defines them.
