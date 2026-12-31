# 0105. The search index's stamp is the index's content counter

- Date of the decision: 2026-12-11
- Decided by: the designer, while Bob was away, on Coord-sync's question (#26043, via Orc-Ting #26047).
- Amends: 0098.

## What changed in the spec

- Rule 56: the search index is stamped with the index's content counter (`Store::content_revision`), which moves
  with each committed write that changes a row of the index and with nothing else. A search index whose stamp does
  not equal it, or that has no stamp, is never read beside the index. The stamp is not rule 52's write count.

## Why

- Rule 56 said the search index is stamped "with the state it holds", and rule 52's state is a revision and a write
  count. The code, and the sync and tools work being built to it, compare the content counter, so the spec named the
  wrong basis.
- The content counter is the right one: a job that writes no row (rule 52) may record a new revision, but leaves the
  rows, and so the search index, current. A write count or revision stamp would call a matching search index stale.
