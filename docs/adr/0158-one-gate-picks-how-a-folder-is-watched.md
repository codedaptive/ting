# 0158. One gate picks how a folder is watched, and dirty edits are checked when a call comes

- Date of the decision: 2026-12-21; approved by Bob 2026-12-21
- Decided by: Bob, step 2 (Director-Ting #31111). The designer drafted the text and made the choices marked below.
- Status: **Accepted.** Bob approved the revision as submitted (creator #31642, 2026-12-21 23:35 CST: "he approved
  the 1.2 spec revision when it was submitted ... nothing waits on him for it. Proceed."). The choices marked below as
  the designer's are approved with it.

## What changed in the spec

- **New rule 79.** `CCTING_WATCH` in the server's environment is one of:
  - `auto`, the default;
  - `filesystem`: the tree watcher, as today, plus the lineage watch paths;
  - `vcs`: no tree watcher; the builder watches only ccvcslib's lineage watch paths between calls, and uncommitted
    edits are checked when a call comes.

  `auto` picks `vcs` for a folder with layers and `filesystem` for a flat folder. A flat folder is always watched by
  `filesystem`. A folder's `ccting.json` may set its own kind with `"watch"`, which wins for that folder. The server
  decides the kind in one place, when it takes the folder's hold, and both kinds feed the same jobs, queue, deadlines,
  maintenance and records. The uncommitted paths `vcs` checks include untracked files in scope.
- **New rule 78, dirty and clean.**
  - On each call, the server checks the lineage watch paths and asks for the lineage again when one changed; a
    changed required chain queues the pin move.
  - Under `vcs`, the call asks ccvcslib for the folder's uncommitted paths and syncs those that differ before it
    answers, within the call's time bound (rule 36). A file not synced by then is listed as stale.
- **Rule 2.** The hold starts the folder's watch of the kind rule 79 picks.
- **Rule 76.** Both kinds are measured, on the same folders, from an edit, a commit, a tip move and a rebase to the
  first answer that shows it, and by the waits callers see. `auto`'s choice follows the result.

## Why

- **Bob's step 2, verbatim:** "ONE watcher selection gate: auto by default, overridable filesystem or VCS, same
  maintenance pipeline; use ccvcslib revision watch paths between queries and verify dirty changes at query time,
  benchmark both" (#31111).
- **The tree watcher's cost grows with the tree.** A watcher per held folder covers every folder below it, so its cost
  grows with the tree (omega has 34k folders). Under `vcs`, the cost between calls is a handful of files (HEAD, the
  config, each branch's ref path), whatever the tree's size.
- **The answer must still be right for a dirty folder.** So `vcs` asks for the uncommitted paths at query time and
  syncs the ones that changed, inside the bound the call already has.

## Choices the designer made

- **One environment variable, read by the server, and one `ccting.json` key.** One gate, as Bob asked, decided in
  the one place the hold is taken. The folder's key wins, and a change to it takes effect at the folder's next hold.
- **Flat folders always use `filesystem`.** They have no revision to watch, so `vcs` would see no change at all.
- **The gate changes when an edit is seen, never what the answer is.** Both kinds share one pipeline, so the
  benchmark compares like with like, and a wrong pick costs time, not correctness.
- **`auto` starts as `vcs` for layered folders.** That is what the brief points to. The benchmark may move it; that
  is a spec change.

## Bob's rulings (2026-12-21, Director-Ting #31266)

5. "One auto/filesystem/vcs gate with per-folder override." Rule 79: `"watch"` in `ccting.json`.
6. "Include in-scope untracked files." Rules 78 and 79.

## What is left

- The benchmark in rule 76, by validation (measures and thresholds are Orc-Ting's).
- ccvcslib 1.2.0, which ships `lineage_watch_paths` (creator #31652, Orc-Ting #31655); the `vcs` watch waits for its
  tag.

## After the blind review of a58a9721c9

- **The working copy is reconciled, not only listed** (finding 8). A path the own layer took in while it was
  uncommitted drops out of ccvcslib's uncommitted list when it is reverted or deleted, and no lineage watch path moves
  for it. So a generation records the paths it holds for uncommitted content, and a call reconciles those together
  with the ones uncommitted now (rule 78, Dirty).
- **A quiet revision watch never says the tree is clean** (finding 29). `status` and `project list` still queue and
  wait on nothing (rule 10), and they read the working copy themselves within their bound.
- **Both watches answer for what they have not reconciled** (finding 30). Under `filesystem` too, a call reconciles
  the paths the watcher has seen change and not yet synced. A path not reconciled within the call's time bound makes
  the answer `stale`, whether or not the answer used it, since a caller in that file may be missing from the answer.
  Bob's #31111 named query-time checks for `vcs`; this extends them to `filesystem` only to close that gap, and changes
  none of his rulings.

## Bob's follow-up to the blind review (2026-12-21, Director-Ting #31426)

Director-Ting asked to reconcile rule 10's quiet-watch skip (`status` may skip counting the changes when the watch has
nothing pending) and rule 40's sync without a job with rule 79's `vcs` watch, which has no tree watcher: a quiet `vcs`
watch cannot show the working copy clean. Proposed by the designer, not ruled:

- Rule 10: the skip and the watch's narrowing hold only under the `filesystem` watch. Under `vcs`, `status` reads the
  changes as rule 78's Dirty does, from ccvcslib's uncommitted paths and the paths the generation records.
- Rule 40: the sync with nothing to do inherits that, and never takes a quiet watch as showing no changes.
- Rule 78, No list of uncommitted paths: when ccvcslib gives no list in time, the call reconciles the recorded paths,
  compares the tree with the own layer for what is left of its bound, and, when that does not finish, gives `stale`
  with a detail saying the uncommitted changes were not all read, never `Complete.`. No new rule 46 reason is added.
