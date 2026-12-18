# 0135. No false stops: Ting's part of house rule 3

- Date of the decision: 2026-12-18
- Decided by: Bob, house rule 3 (13:0x, creator #27986, REQUIRED;
  `~/dev_docs/code-chi.ai/work/METHOD-no-false-stops-2026-12-18.md`). Bob left each team to set its own deadlines. The
  numbers and the wording are the designer's, while Bob was away. These are Ting 1.1.4 items 1 and 15 to 17 on
  Orc-Ting's list.

## What changed in the spec

- **Rule 10, every job has a deadline** (item 15).
  - A job is past it after 10 minutes with no progress, or after 2 hours in all. `CCTING_JOB_STALL_MS` and
    `CCTING_JOB_MAX_MS` set other bounds.
  - The builder stops the job and starts its next one.
  - A job that does not stop within 30 seconds ends its builder process.
  - The stopped job is cut short (rule 56). It fails with a message naming the deadline, and is not queued again in a
    loop.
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

- **Why a no-progress deadline as well as a total one.** A slow build that keeps reading and writing is not stopped
  at 10 minutes; a hung one is. The 2-hour total is a backstop, about 20 times Ting's own repo's cold build (5.5
  minutes on 12-17). Long builds set longer bounds through the environment, as the house rule allows.
- **A job killed for its deadline has failed.** Rule 10's no-loop line applies to it, so a build that always hangs is
  not run again and again on its own.
- **Why 2 seconds for `status`.** It reads the format and state from the index's own metadata, which takes
  milliseconds. Counts, the changes on disk and the builder's answers are what can be slow, so they are what it
  leaves out. Jin 2.1.1 bounds `status` from its side, so Ting's bound has to sit below Jin's.
- **`status` still queues nothing.** Indexing on open comes from the session opening, not from `status`. That keeps
  rule 10's "reading it changes nothing" and ADR 0133.
- **Indexing on open adds no folder Ting would not index anyway.** Rule 0 and the fork leave a repo's first index to
  the user, so only folders that would get one on their first call start at once.
- **Item 18, logging each Ting tool fault to Dan's shared log, has no spec line yet.** The log's path and line form
  are Dan's, and they do not exist yet. The line follows once Dan defines them.
