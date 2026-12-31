# 0124. Registering a folder as an overlay drops its own index and cancels that index's jobs

- Date of the decision: 2026-12-18
- Decided by: creator (#27526, from Ting-Creator, a design ruling on #27523), for Ting 1.1.2. Written in by the
  designer, who chose the wording below where the ruling leaves it open; those choices are listed last.
- Replaced by 0150 (2026-12-20) for Ting 1.2.0, where `project register` records nothing and no job is cancelled for
  a registration; Ting 1.1.x still follows this record.

## What changed in the spec

- Rule 10, under `project register`: registering a folder as an overlay drops the folder's own index, and every job
  queued or running on that index is cancelled. The layer's build waits only for a cancelled job to stop, never for it
  to finish. A cancelled cold build gives up its slot, or its place in the line for one, and rule 56 queues no sync on
  the dropped index.
- Rule 10, "Each builder runs one job at a time": a registration as an overlay is the one thing that cancels a job. Any
  other registration that moves a root to its repo's other builder still makes the root's new job wait for one running.
- Rule 10: the layer's build replaces a build of that layer still queued and waits behind one already running. It no
  longer waits behind any other job on the root.
- Rule 56: a folder registered as an overlay while its full rebuild waits or runs has that rebuild cancelled and
  rebuilds only its layer.
- Amends 0123's choice that the layer build queues behind a job running on the root.

## Why

- Dan could not register `zwt/tools`, `zwt/resolve` and `zwt/orc` as overlays while their cold builds held the folders
  (#27523). Rule 10 already said `project register` never fails or waits for what the root's builder is doing, but the
  layer's build still queued behind the running cold build.
- Under that wording a folder paid for a full build it was about to throw away. The build held one of the machine's 3
  cold-build slots (about 4 GB each) that other repos were waiting for, and the layer waited behind a base build, which
  Bob's item 2 (rule 9) rules out.
- The folder's own index is disposable (Bob, 2026-12-17), so dropping it loses nothing: once the folder is an overlay,
  its base answers for every path its layer does not hold.

## Choices the designer made in the wording

- "Its queued or running full build" is read as every job queued or running on the folder's own index: a cold build, a
  copy and its catch-up, a sync, a rebuild, or maintenance. All of them write the index that registration drops, so
  none is worth finishing. Jobs on the folder's base and on other folders are not touched.
- The layer's build waits for a cancelled job to stop, because a root has one job at a time (rule 10) and the dropped
  index must be let go before it is removed. A cancel is meant to stop the job promptly, so the wait is short.
- The reverse move is not covered by the ruling. A folder registered with an index of its own after it was an overlay
  keeps the old wait: its new job waits for one still running on the root.
