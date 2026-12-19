# 0140. `status` says whether the search index file is there, not whether search reads it

- Date of the decision: 2026-12-18
- Decided by: the designer, keeping Orc-Ting's pick (#28645, server #28641) while Bob was away. The spec did not
  cover `status`'s `Backend` line.

## What changed in the spec

- **Rule 56, the search index.** A new sub-bullet: `status`, as a command or a tool, does not open the search index.
  Its `Backend` line (`backend` in JSON) says only whether the search index file is there, never whether text search
  will read it. A stale or unreadable search index is found by the first search, which falls back until the next job
  rebuilds it.
- **Rule 10, `status` within 2 seconds.** When `status` gives the index's format and state without the rest, they are
  one line, `Index:   <state>, built with <version> (extraction <n>)`, and in JSON the `index` object with only
  `builtWithVersion`, `builtWithExtractionVersion`, `currentExtractionVersion` and `state` (Orc-Ting #28642). This
  writes down the form the server prints and decides nothing new.

## Why

- **The search index opens on the first search.** Opening a project no longer loads it (tools 54d21cc33c), so a
  `status` that reported whether search reads it would have to open it, which `status` no longer does.
- **Opening it is not free of effects.** Even a read-only open of the search index can recover a hot journal and leave
  `-wal` and `-shm` files beside it (`crates/search/src/search/corpus/writer/admit_writer_sidecar.rs`). Reading
  `status` changes nothing (rule 10), and `status` is not a first access (rule 56).
- **A stale search index does not last.** The next job on the index rebuilds it (rule 56), and until then text search
  falls back, so the line that says the file is there is wrong only until that job.

## Choices the designer made

- **The cost is not the reason.** Judging the search index means reading its stamp, one row, beside the index's
  content counter, not loading the search index. The pick stands because `status` does not open the file, not because
  the read is slow.
- **The command and the tool say the same.** Both print the same `Backend` wording, so both follow the line.
