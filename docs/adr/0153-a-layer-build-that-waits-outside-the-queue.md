# 0153. A layer's build that waits outside the queue reads waiting

- Date of the decision: 2026-12-21
- Decided by: the designer, on Orc-Ting's question (#30657) about sync's fix (#30655), while Bob was away. Bob reviews
  it on his return.
- Status: ordered with `sync-open-other-writer` for 1.1.8. The spec text is in the 1.2 text, beside ADR 0150.

## What changed in the spec

- **Rule 10, `status`'s `layerBuild`.** It has a fifth state, `waiting`, beside queued, running, failed and built. In
  JSON it is `{"state": "waiting", "message": "<what it waits for>"}`. A layer's build is waiting when it is owed but
  no job of it is queued, because it waits for something outside the queue to end, such as another process that holds
  the index's writer lock, or a rebuild under way. It has no queue place.
- **Rule 56, `status` is not a first access.** `layerBuild` is given while a build of the layer is queued, waiting,
  running or failed.

## Why

- **Sync's fix makes the case common.** An overlay's open that finds another writer of a layer with no finished build
  now marks the build owed and queues no job. The builder opens the layer again when that writer ends
  (`crates/builder/src/builder/open_job.rs`, `hold_foreign`, at `2f27e2e668`).
- **`status` read it as queued with no place** (`crates/builder/src/builder/status_view_layer_state.rs:21` at
  `2eba6de0dc`: an owed build reads queued). The queued form promises rule 39's place, and a reader of the JSON may
  rely on it.
- **A place of 0 would be false.** Rule 39's place counts the jobs that will run before a job in the queue. No job is
  queued here, and the wait ends when another writer lets go, not when the queue moves.

## Choices the designer made

- **One state for every owed build with no job,** whatever it waits for. The message says what that is, in plain
  words, as the failed state's message does. A process that holds the writer lock is named as `uninit` names it
  (rule 40). So the spec names no list of causes the code must match. The open's wait for an earlier build of the
  same folder (`prior_build`) and an owed build on a hold being closed (`request_layer_build.rs:14-16`) read waiting
  too.
- **The wait never fails the build,** as a layer's wait for its base never does (rule 10). Its build is queued or run
  once the wait ends, and never queued again in a loop.

## What is left

- Nothing in the spec. The code change is sync's and server's, with `sync-open-other-writer`.
