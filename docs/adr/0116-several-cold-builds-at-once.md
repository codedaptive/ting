# 0116. Several cold builds at once; copy or build decided at the start

- Date of the decision: 2026-12-17
- Decided by:
  - Rules 10 and 12: creator (#26918), on Dan2x-Creator's report (#26904) and the designer's reading (#26892); creator
    took the decision as its own while Ting's queue stalled every team. Listed for Bob's review.
  - Rule 56's `status` line: Orc-Ting (#26836, creator #26830), as Coord-server built it.
  - Rule 44's stop line: Orc-Ting (#26865), on Xiu's report (#26863).

## What changed in the spec

- Rule 10: the main runner runs several cold builds at once, one per root. It starts one while fewer run than the
  machine has cores and the available memory covers the measured peak of a cold build; until a peak is measured, one
  at a time. A build's peak is its rise in the builder's resident memory, taken only from a build that ran alone
  (Coord-sync #26924). Each build sizes its resolver pool against the memory available when it starts. Maintenance
  starts only when no cold build runs or waits.
- Rule 12: a copy source must be in this binary's store format, and copy or build is decided when the job starts, so
  a cold build queued while no sibling qualified copies from one that has finished since.
- Rule 56: `status` on an index of another store format fails, naming both formats and `run ccting index to rebuild`;
  on a current index it prints the format.
- Rule 44: `ccting daemon --stop` removes a `server.pid` or `builder.pid` naming no live process, says
  `No Ting server running` and exits 0.

## Why

- At 04:45 on 2026-12-17, 45 `ccting init` runs from every team waited on one builder, the oldest for 41 minutes. The
  builder log showed one job at a time for a whole day (about 10,000 jobs), and in the last hour 32 cold builds of up
  to 291 s each against 2 seeds. After 1.0.1's store format change every index on the machine needed rebuilding, and
  every folder was cold-built because no sibling was finished when its job was queued.
- The second runner rule 10 already gave was never built; it is built now. With the copy decided at the start, the
  folders of one repo cost one cold build. Several cold builds at once spread what remains, one per repository.
- The bound comes from the machine: a cold build held about 5 GB, so the number that run together is limited by
  memory as well as cores, and is learned from the builds themselves rather than fixed.
- `status` on another format: an index that cannot be read is named, not opened; `index` is the command that discards
  it and builds anew. `daemon --stop` with a stale pid file: a leftover file from a crashed server is not an error.
