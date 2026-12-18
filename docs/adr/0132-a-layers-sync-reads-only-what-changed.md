# 0132. A layer's sync reads only what may have changed since it last finished

- Date of the decision: 2026-12-18
- Decided by: the designer while Bob was away (#27899, Coord-sync's question for Ting 1.1.4 item 13, "one new file
  in a built overlay is indexed in seconds"). This makes plain a reading of rule 11: "The overlay is built by the
  existing sync".

## What changed in the spec

Rule 11 gets a new sub-bullet under "The overlay is built by the existing sync".
- A sync of a layer that is current over its base never clears the layer.
- It reads a file again only when the file differs from what the layer last recorded for its path.
- It looks at three sets of paths:
  - those version control reports as changed since the layer's recorded revision;
  - the uncommitted changes;
  - every path the layer holds.
- A path that no longer differs from the base leaves the layer.
- A watcher's sync of named paths looks at those paths only.

## Why

- **The slow sync.** In 1.1.3, `Sync` and `WatchSync` on an overlay both ask for a refresh (`crates/builder/src/builder/sync_job.rs:54`). The catch-up then:
  - clears the whole layer (`crates/index/src/overlay/catch_up_overlay.rs:82-86`, `clear_overlay_removing`);
  - re-extracts every path that differs from the base.
  
  One new file took 5 minutes.
- **What the rule already said.** Rule 11 says the layer is built by the existing sync, and one index's sync reads
  again only the files that changed since it last finished. A layer's sync is that sync over the layer's paths.
- **Why the refresh was there.** It caught a working-copy edit reverted to its committed content, which the changed
  set no longer names (`catch_up_overlay.rs:51-52`). Looking at every path the layer holds catches that edit without
  a clear: the reverted file differs from what the layer recorded, so it is read again.
- **Why the reverted path leaves.** An overlay holds only the paths that differ from its base (rule 11). A rebuild
  already drops such a path today, so dropping it in the sync changes no answer.

## Choices the designer made in the wording

- **A layer whose base has moved, or whose scope files changed, is not covered.** It is still brought up to date as
  rule 11's "No mixed revisions" and "Scope files" say; this decision changes neither.
- **How the sync tells that a file differs is the sync lane's choice.** For example, a stat check before the hash.
