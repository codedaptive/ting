# 0152. A sync with nothing to do never waits on the builder

- Date of the decision: 2026-12-21
- Decided by: Orc-Ting (#30473, #30486, #30646), with conditions the designer added (#30488, #30502), while Bob was away.
  Creator raised it as severity 1 (#30469). A `ccting sync` with nothing to do took 1,543 seconds, 25.7 minutes. Its
  job ran for 1 second; the rest was spent waiting in the queue (Orc #30476). Bob's instruction, through creator, is
  that Ting must be fast. Bob reviews it on his return.
- Status: ordered for 1.1.7 (`server-sync-noop-fast`). The spec text is in the 1.2 text, beside ADR 0150.

## What changed in the spec

- **Rule 40.** The server now answers a `sync` itself, as `Already up to date`, and queues nothing, but only when
  what it reads shows that the sync would write nothing to the index:
  - the index, or the folder's own layer, is complete;
  - no job on it is queued or running;
  - no layer below it has moved;
  - HEAD is the commit the index records;
  - the scope files' digest is the one the index records;
  - the index records the module-configuration files resolution reads, and each reads as recorded, git-ignored ones
    and those outside the folder included;
  - `status`'s read of the changes finds none within its bound.

  Otherwise the sync is queued as before.

## Why

- **The time was all queue.** The `sync` command asks the server (`request_project_sync`,
  `crates/cli-index/src/index_commands/run_sync.rs:22` at `2eba6de0dc`), and the server queued the sync on the
  repository's one overlay builder. That builder runs one job at a time.
- **A sync that finds nothing gives a known answer.** It answers `Already up to date`
  (`crates/cli-index/src/index_commands/print_sync_result.rs:20-21`). When the server can read that nothing is owed,
  queuing a job only adds the wait.

## Choices the designer made

- **The fast answer applies only when the sync would write nothing.** A sync that changes no file still writes in
  three cases:
  - It records the revision and scope digest it found when they differ from the ones recorded (rule 52, a job that
    writes no row; rule 56; ADR 0050).
  - It records the module-configuration files resolution reads when they differ from the record, and resolves that
    language's references again (`crates/index/src/engine/module_config_step.rs:23-35`, `module_config_stamp_step.rs`
    at `2eba6de0dc`). The files are the `tsconfig.json` and `jsconfig.json` chains, `go.mod` and the Cargo manifests
    (`crates/resolve-base/src/module_config/module_config_snapshot.rs:15-28`). A git-ignored one, or one an `extends`
    chain reaches outside the folder, moves neither HEAD nor the scope digest, and the read of the changes does not
    see it (Orc #30646). So the fast path reads them and compares them with the record itself. They are a few small
    files.
  - It clears a mark the index carries. On `2eba6de0dc`, `finish_sync` writes the commit, the dirty paths and the
    module-configuration stamp, and clears the copied-in mark (`crates/index/src/engine/finish_sync.rs:39-53`, `:71-75`).

  Rule 40 keeps every index write on the builder. A recorded commit left behind HEAD would also make every later read
  catch the folder up (rule 53). So a moved HEAD, a moved scope or a changed module configuration queues the sync.
  Framework detection writes nothing here: a sync detects frameworks only when it extracts a file
  (`crates/index/src/engine/sync_framework_names.rs:17`).
- **Rule 56 is unchanged.** It says what a job records. The fast path runs no job, and it applies only when the
  revision and scope digest a job would record are the ones already recorded.
- **Nothing is called up to date unless it was read** (rule 10, `status`; rule 56). A changes read that does not
  finish within `status`'s 2-second bound queues the sync. So does a builder that cannot be asked about the root's
  jobs.
- **Only `ccting sync`.** `checkpoint --fresh` and the syncs tools run before they answer keep queuing as before,
  which is the order's scope (Orc #30486).

## What is left

- **A sync with changes still waits for the job already running on its builder.**
  - On the 1.1.x line, that can be an open of up to 20 minutes. Bob's items of 2026-12-17 (#27361) bind that line,
    and it takes bug fixes only (Bob, creator #29960), so it gets neither parallel jobs nor preemption.
  - In 1.2.0, jobs on different layers of one repository run at once, up to `CCTING_LAYER_JOBS` (rule 9; Bob, creator
    #29885).
- **The follow-up sync's ask is a code bug, not a spec change.** In creator's case the slow sync was a follow-up the
  builder queued after an open. It ran as unasked although the command waited for it. Rule 10 already makes it asked
  (a call asks for a job it waits for), so it is fixed in code (`sync-follow-up-carries-ask`, Orc #30489).
