# 0142. A cold build resolves in memory only when it fits

- Date of the decision: 2026-12-19
- Decided by: the designer, while Bob was away. It keeps Coord-resolve's pick (#28765) for the 10x hunt's
  in-memory cold resolve (phase 1, order R3, Orc #28734). Bob reviews it on his return.

## What changed in the spec

- **Rule 10.** A new line under the cold-build cap:
  - before it resolves, a cold build estimates its peak memory from the counts of its files, nodes, edges and
    references;
  - it resolves in memory only when the estimate fits in its share of the memory available when it starts, which is
    that memory divided by the 3 cold builds that may run at once;
  - otherwise it resolves through the index on disk, as before.
  - Both ways build the same index. The way through the disk is slower and never fails for want of memory.

## Why

- **The in-memory graph grows with the repo.** A cold build of Ting's own repo resolved in memory peaked at 5.3 GB RSS;
  the same build through the disk peaked at about 4.2 GB (the hunt's phase 1 report). A repo ten times larger would
  need ten times the memory in one piece.
- **Rule 10 already sizes a cold build against the memory available when it starts.** This line applies that to the
  new way of resolving. A build that does not fit takes the slower way instead of failing. That is Bob's house rule 3:
  only a failing test or build stops work.
- **One builder process runs every repo's builders (rule 9).** A cold build that ran the process out of memory would
  cut short every job in it, other repos' included, and its next run would do the same again.

## Choices the designer made

- **The share divides by the cap, not by the builds running now.** Builds that start together all read the same free
  memory, and a build's peak comes long after its start. Dividing by the builds already running would let each of
  them count memory that the others are about to take.
- **Rule 9 is unchanged.** It quotes Bob, including his note that each cold build held about 4 GB at the time. The cap
  stays at 3. Whether a larger in-memory build changes the cap is Bob's call, and it is on his review list.
- **The spec names the bound, not the code's margin.** The comparison reads the same available memory the resolver
  pool's sizing reads. Any margin the estimate needs belongs to the code, as the pool's own margin does.
