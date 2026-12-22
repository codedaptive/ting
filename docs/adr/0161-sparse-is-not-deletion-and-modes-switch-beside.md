# 0161. A path a sparse folder leaves out is never deleted; a folder that gains or loses version control switches beside

- Date of the decision: 2026-12-21; approved by Bob 2026-12-21
- Decided by: Bob, step 2 (Director-Ting #31111). The designer drafted the text and made the choices marked below.
- Status: **Accepted.** Bob approved the revision as submitted (creator #31642, 2026-12-21 23:35 CST: "he approved
  the 1.2 spec revision when it was submitted ... nothing waits on him for it. Proceed."). The choices marked below as
  the designer's are approved with it.

## What changed in the spec

- **Rule 3, new bullet.**
  - A path a folder's sparse set leaves out (ccvcslib's `sparse_leaves_out`) is unmaterialized. It narrows which paths
    Ting reads from the disk, and nothing else.
  - No layer records it as deleted, no answer lists it as stale or pending, and a change to the sparse set is never
    synced as deletions or edits.
  - With no chain, such a path leaves the index as an out-of-scope path does.
  - A path the sparse set holds that is gone from the disk is deleted.
- **Rule 11, Scope files.** The sparse set is not a scope file. A path it leaves out is neither held nor tombstoned
  for that; the own layer reads it from HEAD's commit where HEAD changed it, and the graphs answer it elsewhere.
- **Rule 46.**
  - `not-indexed` names the paths a sparse folder with no chain leaves out.
  - A sparse-set change without a walk keeps the last counts, and is never read as deletions.

  This replaces "a sparse-checkout change syncs as deletions".
- **Rule 11, progressive modes.** A folder whose ccvcslib answer changes between `flat` and layers gets its new index
  built beside the old one, and the old one answers until the switch. A repository with no commit yet is in version
  control from the moment Ting finds it, with every path in its scope uncommitted until the first commit.

## Why

- **Bob's brief:** "Wuji sparse changes scope only; distinguish unmaterialized paths from deletions". Step 2 adopts
  "sparse scope" and "progressive modes" (#31111).
- **The installed plain index deletes them.** `index/src/engine/classify_path.rs:19-21` returns `Removed` for any
  held path not on disk (step-1 report, objective 6). The layered path already keeps them, through ccvcslib's
  skip-worktree read (`repo-state/src/engine/left_out_paths.rs:16-19`). The rule now says so for every folder.
- **Progressive modes need no third design.**
  - A plain directory is one index with the tree watcher.
  - A repository alone is its own layer, read whole from its disk.
  - A folder with ancestry is the view.

  The only new case is the switch between them, which follows the same prepare-beside-and-switch rule as a pin move
  (ADR 0157).

## Choices the designer made

- **The sparse set is not a scope file.** Calling it scope in the spec's sense would make a left-out path a
  tombstone, which says the path is absent: the opposite of what Bob asked. The text says the sparse set narrows
  Ting's disk reads only.
- **No fallback to HEAD's commit for a sparse folder with no chain.** Rule 3 keeps the fork's answer there: left-out
  paths are not in its answers. Reading them from the commit would answer for paths the fork does not.
- **The old index answers until the switch,** because a flat index of the same disk is complete and consistent, and
  speed comes first.

## Bob's ruling (2026-12-21, Director-Ting #31266)

10. "VCS mode on detection even before first commit; in-scope files uncommitted until then." Rule 11, A repository
    with no commit yet is in version control. Such a folder is a lineage of one layer from the moment Ting finds it,
    and is watched as rule 79 picks for a folder with layers. Every path in its scope is uncommitted until the first
    commit.

## What ccvcslib answers (creator #31652, through Orc-Ting #31655, 2026-12-22)

- `lineage`, `lineage_along` and `lineage_watch_paths` ship in ccvcslib 1.2.0, not 1.1.0, with no date yet.
- An unborn HEAD answers `Failed("no commit")` to `lineage` and `lineage_along`, never `Flat`. Ting reads that answer
  as rule 11's lineage of one layer (A repository with no commit yet is in version control), with every path in its
  scope uncommitted. So the case this record left for the reviewers needs no ccvcslib change, and rule 11 names the
  answer.
- A folder no repository holds answers `Lineage::Flat` (depth 0, no watch paths); a missing folder answers
  `NotAWorkingCopy`; a layer that shares no history with the layer above has base `None` (rule 80, A commit that
  cannot be read).

## What is left

- ccvcslib 1.2.0's tag. Orc-Ting holds the orders that need `lineage` for it and pins no ccvcslib develop commit
  (#31655).

## After the blind review of a58a9721c9

- **Leaving a path out is never a deletion, and a deletion is still a deletion** (finding 9). The draft barred any
  tombstone for a path the sparse set leaves out, which also barred a deletion HEAD actually committed there, while a
  catch-up that compared the disk could still tombstone a path only left out. At such a path the own layer's content
  is now HEAD's, so a committed deletion is a tombstone and a path left out alone is not, in every comparison
  (rule 11, the sparse set).
- **A change of sparse membership needs a trigger** (finding 32). ccvcslib's `head_watch_paths` names no
  sparse-checkout file (`330d79b9`, question 44), so a sparse watch path or a sparse-set digest from ccvcslib is one
  more precondition.

## Bob's follow-up to the blind review (2026-12-21, Director-Ting #31426)

Director-Ting asked how sparse membership is verified when a change event is missed, and how staged changes outside the
sparse set are handled. Proposed by the designer, not ruled:

- A watch event only makes the check sooner. Every freshness check (rule 78) and each hold's catch-up reads the sparse
  set again through ccvcslib and compares it with the generation's record, so a missed change is found at the next call
  or hold. ccvcslib gives the set as no one value today (`sparse_leaves_out` reads `<git dir>/info/sparse-checkout` per
  path, `330d79b9`), so a read of the whole set is a precondition beside the watch path (finding 32).
- The designer proposed reading a file on the disk outside the sparse set (question R12-SPARSE-PRESENT). Bob ruled the
  other way (Director-Ting #31439): "respect the sparse boundary even if a local file exists outside it. Ignore that
  local copy until the driver explicitly widens through Wuji; retain committed inheritance and ordinary graph
  exclusions." So a path the sparse set leaves out is unmaterialized whatever is on the disk there: its content is
  HEAD's, and no watch, uncommitted or untracked listing, stale list or count takes the local file in, until a widening
  of the sparse set takes the path in, which Ting sees through ccvcslib. Direct Wuji-to-Ting integration is a later
  feature, out of scope. That Ting never reads the staging area stays the designer's, proposed.
