# 0156. A folder is gone when nothing is at its path

- Date of the decision: 2026-12-21
- Decided by: the designer, on Orc-Ting's question (#30791) from Kong's review of sync's H3b (sync #30790), while Bob
  was away. Bob reviews it on his return.
- Status: two texts, one record. Develop's 1.1.x text takes its lines from the orc folder `spec-gone-base-1-1`
  (Orc-Ting #30806); on the 1.1.x line they ride H3 and H3b in 1.1.8. 1.2.0's text takes its lines, beside ADR 0150,
  from the orc folder `spec-layers-follow-ancestry`, which joins after it and replaces develop's text. Both folders
  carry this record word for word, so it lands with the first of the two (Orc-Ting #31013, Kong via sync #31011).

## What changed in the spec

- **1.2.0's text, rule 10, Jobs for a folder that is gone are dropped** (folder `spec-layers-follow-ancestry`). Two
  new lines:
  - a folder is gone when nothing is at its path: there is no entry there, or a part of the path is not a folder. A
    link is an entry, so a link that leads nowhere is not gone. The same test decides every removal of a gone folder's
    layer and record, whether a job, an open or the maintenance window finds it;
  - an open of a gone folder fails naming it, and so does a call that would build its own layer (rule 11, A folder
    with no own layer gets one on its first call: the code's `ensure`, Orc-Ting #30812). No job, open or call makes
    anything at a gone folder's path.
- **Develop's 1.1.x text** (folder `spec-gone-base-1-1`):
  - rule 10 takes Bob's line on jobs for a gone folder and the two lines above, the call there being one that would
    give the folder an index (dev rule 11, A folder with no index gets one on its first call). Its sweep keeps the
    fork's judgement, so there a folder is gone too when its repository lists no working tree at its path;
  - rule 10 gains "A base that is gone is no base" and "An open over a gone base fails" (below);
  - rule 11, Cleanup, points at rule 10 for what gone means.

## Why

- **The text said "gone" and never said what it was.** Dev rule 11 :147 removes a gone folder's layer and registration
  "as copied indexes are", and the copied-index cleanup is the fork's teardown judgement, ported as `judge_root`
  (`crates/builder/src/registry/judge_root.rs:19-39` at `2eba6de0dc`). It answers gone without asking git when lstat
  finds nothing at the root (`is_absent.rs:9-11`, the fork's `isAbsent`). That is a positive observation, and the one a
  job can afford to make when it is taken.
- **A dangling link is an entry.** lstat finds it, and the fork keeps such a root rather than removing it
  (`teardown_verdict.rs:3-5`: gone "only on positive evidence").
- **An open, or a call that would index the folder, answers as a waiting caller does.** Bob's line gives a caller that
  waited the failure that names the gone folder (rule 10, creator #29885), and an open of the same folder gets the same
  answer. So does the call that would start its index, since a gone folder has nothing to index and starting it would
  make the folder again. Nothing is made at the path:
  creator's severity 1 (#29991) was a `.ccting` folder reappearing at a removed work order's path, which blocked the
  name's reuse (the builder's `create_dir_all` at `try_acquire_writer_lock_in.rs:21-22`, sync #29996).
- **One test for every removal.** Kong found maintenance judging a dangling link vanished
  (`crates/builder/src/builder/maintenance/release_vanished_roots.rs:19-22`, the fork's `indexVanished`, whose
  `exists()` follows the link). That step only releases holds and deletes nothing, so it may stay as the fork has it.
  A removal of a layer or a record uses the test above, so a job, an open and maintenance never disagree about whether
  a folder's records go.

## Choices the designer made

- **One observation is enough.** An unmounted volume reads as gone and loses its records; a folder back at its path
  gets its layer again on its next call (rule 11). That costs a build, never a wrong answer (Orc-Ting #30718).
- **On the 1.1.x line, an overlay over a gone base fails naming it.** Dev rule 10 :72 ("a layer waits for its base and
  never fails for want of it") covers a base that is there with no finished index. A gone base's build is dropped
  (rule 10 above), so a layer waiting for it would wait on a build nobody will run, which dev :98 ("the building note
  never waits on a build that nobody will run") and :279 ("It never hangs") rule out. Dropping the overlay's
  registration was the other choice: it would unmake a registration the caller made (dev :113, "Registration is
  explicit") on a folder that is not gone, and its next call would copy in a full index (dev :105). So:
  - a layer's build, queued or waiting, whose base or any folder below it in the stack is gone, fails with a message
    naming that folder, and `status` shows `layerBuild` failed with it;
  - an open through the folder meanwhile answers that failure and queues nothing;
  - once a folder is back at that path, the next open goes on as dev :98 says;
  - the registration and the layer stay until the caller registers the folder again or the folder itself is gone.
- **That case has no 1.2 text, and the 1.1.x lines are in develop's text.** In 1.2 the layers below a folder come from
  commits, kept in the state folder (rule 11, The chain and Where layers come from), so no folder below a layer can
  go. A branch that goes changes the chain's shape (rule 11). The spec names no release in what it says Ting does
  (ADR 0102), so the 1.1.x lines live in develop's 1.1.x text, and ADR 0150's rewrite takes their place when it
  joins.

## What is left

- The code is sync's, in H3b for 1.1.8: the gone-base failure in the layer's wait for its base (`wait_for_bases.rs`)
  and in the open; maintenance removals through `is_absent`.
