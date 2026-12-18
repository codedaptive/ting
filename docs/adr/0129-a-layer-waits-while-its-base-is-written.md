# 0129. A layer waits while its base is written; the builder process ends with its server; `init` and `index` on an overlay; a sparse folder's left-out paths are never stale

- Date of the decision: 2026-12-18
- Decided by: Orc-Ting for a base being written (#27706, #27709, on sync's question about its Ting 1.1.3 head). The
  builder process ending with its server is from Orc-Ting's 1.1.3 order to sync (#27632, item c, under creator's
  design #27641). The line on sparse paths is creator's (#27622). The rest are readings of rules 9, 39 and 40 made
  plain by the designer while Bob was away, for what sync built for Ting 1.1.3 (head b8aea1b21e).

## What changed in the spec

- Rule 9, "One builder process per state folder": a builder process that finds another one holding the state folder
  stops it too, and takes the folder and runs its first job only once the old one has ended. Two builder processes
  never run jobs on one state folder. New sub-bullet: a builder process ends with its server.
- Rule 10: the one wait between a repo's builders is a layer's wait for its base. New sub-bullet: a layer's build or
  catch-up that finds a job under way on its base waits for that job as it waits for a base's build. It never fails
  for it, and it runs when that job ends.
- Rule 33: a path a sparse folder does not hold is never stale for being absent from the folder's disk.
- Rule 40: `init` and `index` on a folder registered as an overlay never queue a second build of its layer. While one
  is queued, they answer at once with the queued note and its place. While one runs, they wait for it. With none,
  `init` answers that the folder is initialized when its layer is built and otherwise builds it, and `index` builds
  the layer again.

## Why

- **A base being written.** Sync's 1.1.3 builder failed a layer whose base had a job under way ("the base of <root> is
  being written; its overlay is not current yet", `crates/builder/src/builder/layer_catch_up.rs:35-37` at
  b8aea1b21e), and the folder's next open queued it again. A base mid-job has no settled revision: its commit is not
  recorded, a fold is under way, or its content revision moved while it was read
  (`crates/index/src/overlay/base_claim.rs:24-34`). So the layer cannot pin it without mixing revisions (rule 11).
  Rule 10 already made a base with no finished index a wait and never a failure, and a base mid-job is the same want
  of a base to read. Sync asked (`workcrews/sync/ledger/reports/ting-1-1-3-sync-head.md`, "Question"). Orc-Ting chose
  the wait and puts the code in a fix-forward after 1.1.3, or in 1.1.3 if the in-use demo shows a layer failing for it.
- **The builder takeover.** Sync's builder process takes the state lock by stopping a live holder first
  (`crates/builder-process/src/builder_process/take_state_lock.rs:22-28`, `stop_stale_builder.rs`). In use on 1.1.2,
  after a server restart the old builder stayed up and the new one refused to start ("another index builder (pid
  35490) runs") until it was killed (Orc-Ting's 1.1.2 results to creator, 2026-12-18 02:37). Creator's rule that a
  new server never runs a builder beside the old one is kept in what it guards: a new process may start before the
  old one has ended, but it runs no job until then.
- **The builder ends with its server.** Orc-Ting's order said: "A builder exits with its server, or a new one replaces
  a builder whose server is gone (rule 9)." The process exits when its request pipe from the server closes, on every
  platform (`run_builder.rs:123`). On Unix it also exits when its parent changes (`listen_for_stop.rs:12-25`).
- **`init` and `index` on an overlay.** The review of sync's head found that `init` and `index` on an overlay hung
  (`ting-1-1-3-sync-head.md`, "Receipts"). A build of the layer that registration or an open queued is not theirs. So
  the queued note applies to them as to any command on a root whose layer's first build is queued (rule 39). Rule
  39's place-by-place print is for a job of their own.
- **Sparse paths.** In a sparse folder (`wo/orc/ting-overlay-switch`), Jin refused a join with "stale: 35 files differ
  on disk from the index: tests/program/...". Those were paths outside the sparse cone (creator, #27622). Rule 33
  called a file stale when the index holds it and it is gone from disk. A path a sparse folder leaves out is not
  gone: its base answers for it (rule 3). The stale list skips repo-state's left-out paths (`left_out_paths`, public
  in 1.1.3); that part is in tools' order (#27705).

## Choices the designer made in the wording

- "Being written" means any job under way on the base, not only its build.
- While a layer waits for a base being written, answers through a layer with a finished build follow rule 11's
  "No mixed revisions", and answers through a layer with none give the building note.
- `index` on an overlay with no build of its layer queued or running builds the layer again, as `index` rebuilds any
  index (rule 12).
- The spec promises the behaviour, not the function. The sync lane's document lists `left_out_paths` once it lands.
