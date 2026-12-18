# 0127. A full index in an overlay's folder is dropped, and a failed open is never queued again in a loop

- Date of the decision: 2026-12-18
- Decided by: creator (#27672, from Ting-Creator, on a loop seen in use), for Ting 1.1.3. Written in by the designer
  while Bob was away; the designer's choices in the wording are listed last.

## What changed in the spec

- Rule 11, "A folder registered as an overlay never has a full index in its own folder": a full index found there is
  never a failure. The open that finds it drops it, as registration drops the folder's own index (rule 10), and queues
  the layer's build; answers give the building note until the layer is built. This replaces 0125's choice that the
  spec gives such an index no behaviour of its own.
- Rule 10, new bullet after the one on a failed layer's build: a failed open or build is never queued again in a loop.
  Ting never queues it again on its own: the builder retries no failed job, and the pinned pass does not open again a
  pinned root whose open failed while the server runs. Only an open or a command a caller asks for queues it again,
  once for that call.
- Rule 13: the pinned pass does not open again a standing worktree whose open failed.

## Why

- From 07:44Z to 10:38Z on 2026-12-18 the builder ran `open /Users/bob/devlop/team-jin/zwt/core` about every 30
  seconds, 224 times, each ending `failed: the index at /Users/bob/devlop/team-jin/zwt/core/.ccting/ccting.db is not
  an overlay` (`builder.log`). The folder was registered as an overlay but held a full index in store format 9
  (Orc-Ting, #27673).
- Two pieces made the loop. The server's pinned pass opens every pinned root that is not open and held, and retries
  a root that stays unopenable on every pass (`crates/server-host/src/pinned_open/pinned_opener.rs:19-22`, run by
  the housekeeping timer in `crates/server-host/src/daemon/daemon_housekeeping_start.rs:42-53`). The builder discards
  a failed hold and queues a new open on every request (`crates/builder/src/builder/hold_root.rs:30-32`).
- Orc-Ting cleared it by hand at 10:38Z (`ccting uninit --force`, then registered the folder again over
  `/Users/bob/devlop/jin`). The next open, at 10:39:08Z, ended `ok`, and `status` shows `"layerBuild":
  {"state":"built"}`.
- The index is disposable (Bob, 2026-12-17; 0124), so dropping it loses nothing. Creator's #27621 showed the same
  kind of loop on an index in an older store format.

## Choices the designer made in the wording

- The drop is the one registration makes (rule 10): every job queued or running on the dropped index is cancelled,
  and nothing of it is kept.
- "A loop" is read as Ting queuing the same failed job again on its own, with no caller asking. A caller's open or
  command still queues it again once, as rule 10 already said for a failed layer's build, so the building note never
  names a build nobody will run.
- The pinned pass forgets a failed open when the server stops, so a new server opens every pinned root once in its
  first pass.
- A catch-up that waits out a backoff because another writer holds the index has not failed (rule 16), so its retry
  stays.
