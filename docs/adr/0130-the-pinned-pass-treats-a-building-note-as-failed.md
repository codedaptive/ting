# 0130. The pinned pass treats an open answered with the building note as failed, and opens the root once more when a build of it finishes

- Date of the decision: 2026-12-18
- Decided by: the designer while Bob was away, on server's question #27714 (the pinned pass's no-retry for Ting 1.1.3,
  rule 13, ADR 0127). Server's pick is accepted. This amends Orc-Ting's reading in #27716, which counted the building
  note as an open still under way.
- Replaced by 0150 (2026-12-20) for Ting 1.2.0; Ting 1.1.x still follows this record.

## What changed in the spec

- Rule 13, under "does not open again one whose open failed": an open answered with the building note counts as
  failed for the pass. The pass opens that root once more when a build of it finishes. So a root that was mid-build
  is open once it is built, and one whose build keeps failing waits for a caller's open or command.

## Why

- The pass opens a pinned root through `open_pinned`, which answers the building note whenever the builder's
  `ensure` answers that the root is building (`crates/server-host/src/engine/engine_open_pinned.rs:16-18`). The
  builder answers so for a build under way, but also for an overlay whose hold failed while its layer has no finished
  build (`crates/builder/src/builder/hold_indexed.rs:26-33` in sync's 1.1.3 head b8aea1b21e). For any other root it
  drops a failed hold and queues the open again on the request (`hold_root.rs:25-28`). From the pass, a failed build
  looks like a build under way.
- The team-jin loop was exactly that: the build kept failing "not an overlay", and every pass got the building note
  back (server, #27714). If the building note counts as an open under way, every pass opens again a root whose open
  failed, which rule 13 forbids, and where the open queues the failed build again, rule 10 forbids it too ("never
  queued again in a loop").
- If the pass skipped such a root for good, a pinned root that was mid-build when the server started would stay closed
  after its build finished, against rule 13's "always open and current".
- Opening once more when a build of the root finishes keeps both rules. A build that keeps failing never finishes,
  so the pass never opens that root again.

## Choices the designer made in the wording

- The rule names what the pass does, not how it learns that a build finished. Server's pick uses the builder's report
  of a hold on the root. A typed building-or-failed answer from `open_pinned` would serve as well.
- The open that first gets the building note may have queued a failed build once (through `hold_root`). That is one
  open of the root, not a loop, as a new server's first pass is (0127).
- 0127 cited `hold_root.rs:30-32` for the dropped failed hold; the lines are 25-28, unchanged from 1.1.2.
