# 0095. `init` copies from an indexed sibling

- Date of the decision: 2026-12-11
- Decided by: the designer, while Bob was away, on Orc-Ting's question (#25913) from sync's findings
  (`workcrews/sync/ledger/reports/sync-builder-throughput-findings.md`, creator #25908).
- Replaced by 0150 (2026-12-20) for Ting 1.2.0; Ting 1.1.x still follows this record.

## What changed in the spec

- Rule 12: `init` on a folder with an indexed sibling of the same repo copies from the nearest one and catches up, as
  a folder's first call already does (rule 11). With none, it cold-builds. `index` stays a full build.
- Rule 12: a copy source must have finished its last job (no incomplete mark, no build holding it); otherwise the
  next-nearest sibling is used.

## Why

- On 2026-12-11 every one of 21 cold builds was an explicit `ccting init` on a worktree whose siblings were indexed,
  5 to 10 minutes each, one at a time. A copy of the same index takes about 0.1 s.
- The catch-up brings the copy to the folder's own revision and scope (rule 11, Scope files), so the answer equals a
  fresh build's. The fork's `init` always builds; the result, not the path to it, is what parity compares.
- A copy of a source that is mid-job inherits its incomplete mark, and the next catch-up then rebuilds the whole
  search index. Passing such a source over avoids that.
