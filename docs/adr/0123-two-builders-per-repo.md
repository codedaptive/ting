# 0123. Two builders per repo, a cap of 3 cold builds, and four requests that never queue

- Date of the decision: 2026-12-17
- Decided by: Bob (creator #27361, "the design for the builder fix", required while the fleet was halted), for the
  hotfix after Ting 1.1.1. Written in by the designer (Orc-Ting #27364), who chose the wording below where Bob's six
  lines leave it open; those choices are listed last.
- Replaced by 0150 (2026-12-20) for Ting 1.2.0; Ting 1.1.x still follows this record.

## What changed in the spec

- Rule 9 quotes Bob's six lines. Each repo has a base builder, which writes its indexes that are not overlays, and an
  overlay builder, which writes its overlays. A repo is a main working tree and its linked worktrees. A builder exits
  when its repo is idle: no job of its is queued or running and no index of the repo is open.
- Rule 10: each builder runs one job at a time; a repo's two builders and different repos' builders run side by side.
  At most 3 cold builds run at once on the machine; copies, catch-ups, syncs and every overlay job take no slot, and a
  base builder runs its other jobs while its cold build waits for one. `project register`, `status`, the open of a
  registered overlay and `project list` never wait on a builder's job; `register` answers at once and the layer is
  built after it.
- Rule 11: a pre-switch folder is registered as an overlay over its repository's main working tree when that has an
  index of its own. This is the one registration Ting infers.
- Rule 56: a pre-switch folder rebuilds only its layer. A rebuild follows the folder's registration as it stands when
  its job starts.
- Rules 1, 16, 39 and 40 name the builders in place of the one builder: the server stops them all when it exits,
  maintenance runs on the builder that writes the index, and a queued first build's place counts jobs on its builder
  and, for a cold build, the builds waiting ahead of it for a slot.
- Replaces 0096 (two runners in one builder) and the part of 0116 that sized the number of cold builds from cores and
  measured memory. Amends 0097 (the queued place), 0103 and 0114 (the server's builder) and 0120 (the rebuild of a
  pre-switch folder).

## Why

- Ting 1.1.0 ran every job of the machine on one builder. One slow overlay open (35 minutes) held up everything: by
  creator #27349, its log showed 2,484 cold builds, 2,466 syncs, 3,012 opens and 2,825 catch-ups since the switch,
  and teams' `project register` calls waited 1 h 28 min to 1 h 40 min, so no folder had become an overlay and every
  folder from before the switch was being cold-built.
- Per-repo builders mean one repo's work never waits on another's, and a layer never waits behind a base build. The
  cap of 3 bounds memory, since a cold build held about 4 GB.
- Bob ruled item 6 against the designer's answer of the same day (#27357), which had kept registration explicit only.

## Choices the designer made in the wording

- A builder is a worker, not a process (Coord-sync #27370, Orc-Ting #27378). The builders run in one builder process,
  which keeps the one state folder, queue and registry every repo shares; a repo's builders end when it is idle, and the
  process exits when no repo has one. Separate processes per repo would each need their own `builder.pid` lock, queue
  and holds, which the hotfix could not wait for. One process meets every behaviour in Bob's six lines. When the last
  repo goes idle, the process exit frees the memory.
- "Its clone" is always the main working tree, never a sibling worktree. Siblings come and go: a request folder is
  removed once it lands, and an overlay's base must outlive it. The main working tree's index need not be finished: if
  it is being built or rebuilt, the layer waits for it, so a repo costs one cold build rather than one per folder.
- While a registered overlay's layer has no finished build, answers through it give rule 39's building note. Once a
  layer has finished a build, a base that has moved gives rule 11's guidance (not caught up, reason `not-run`) when the
  catch-up outlasts the call, as before.
- A "pre-switch folder" is read as a linked worktree whose index is in an older store format: Ting's only sign of a
  folder from before the switch. A folder whose older index was already deleted and is being rebuilt copies from a
  sibling or cold-builds as before (rule 12); a folder its harness registers is an overlay by that registration. "Its
  clone" is the repository's main working tree, which every linked worktree has. A separate clone is not covered.
- "Cold/base builds" in item 4 is read as builds from nothing of an index that is not an overlay; a catch-up or sync of
  a base takes no slot, since only a full build holds that memory.
- Each builder runs one job at a time, so "one builder" means one worker. While its cold build waits for a slot, a base
  builder runs its other jobs, so item 1 holds: its catch-ups never wait on another repo's cold builds.
- A layer whose base has no finished index waits for that base's build, since its build reads through the base. Item 2
  is about the queue, so a layer still never waits behind any other base build.
- The small-root exception of 0096 is gone: a small root's cold build takes a slot like any other.
- The edges of item 3 (Coord-sync #27390): `register` fails only when it cannot record the registration, never for
  what the root's builder is doing. The layer build queues behind a job running on the root, and a stopping builder
  process's build is queued on the next one. `status` shows a failed layer build with its message until a newer build
  starts. An unbuilt overlay's open answers the building note at once.
- A layer build that failed is run again on the next open of the folder when none is queued or running, as rule 56
  runs any job that did not finish (Orc-Ting #27468). Without that, the building note would promise a build nobody
  runs. Other commands on a root whose first build failed answer as rules 39 and 56 already say.
- A queued build's place counts only jobs waiting ahead of it, as 0121 has it, never one running (Coord-sync #27395).
  The builder process waits 60 seconds with no builder left before it exits, so a quick next request finds it running
  (`CCTING_BUILDER_IDLE_EXIT_MS` sets another delay, for tests). There is no setting that keeps it running for good:
  item 5 wants idle builders gone.
- `status`'s JSON names are the server lane's (Orc-Ting #27507): `layerBuild`, `indexSync` and `indexJob`. The place
  in each is `queuePlace`, as in rule 39's JSON note, so one number has one name. A root that `index` or `uninit` is
  rebuilding or removing gives `incomplete-index` in rule 45's completeness object, as every other answer gives it
  (rule 56), not in a list of its own. The text lines stay the server's: the spec fixes what a program reads.
