# 0164. Twenty-one settled corrections written into the spec

- Date of the decision: 2026-12-26 to 2026-12-27
- Decided by: the designer, answering lanes' questions from the spec; item 21 is Orc-Ting's (#40659, #40929) from
  store's published behaviour (#40925). Creator asked for them to be written (#40951).
- Status: **Accepted.**

## What changed in the spec

Each was answered to the lane that asked and built to before it was written here.

1. Rule 3: a path no layer of the chain holds is normal absence, CLI as MCP (creator #39137).
2. Rule 3: a ccvcslib error other than `NotAWorkingCopy` reads nothing from disk for that path (Orc-Ting #40666, #40681).
3. Rule 9: each worker prints a ready line naming its pid and builder (Orc-Ting #39627).
4. Rule 9: `builder.log` holds only job start and end lines (parity #40550).
5. Rule 10: `project seed`, `pin` and `unpin` say they are no longer needed and exit 0 (Orc-Ting #40673).
6. Rule 10: a late `status` picks its root by a bounded `stat` walk to the nearest `.ccting` ancestor (Orc-Ting #39121).
7. Rule 10: a `status` read may leave an empty `-wal` and a `-shm` file (Coord-store #40887, #40909).
8. Rule 11: extensionless files come from `unnamed_paths` in listing order; a failed read counts nothing (Orc-Ting
   #39102, extract #39141).
9. Rule 11: a left-out framework marker is stamped by HEAD's revision (Coord-sync #39249, Orc-Ting #39253).
10. Rule 11: a long-lived handle follows the folder's current HEAD and sparse set (Orc-Ting #40202).
11. Rule 11: the search file's name, as `search_index_file_path` gives it (tools oouxkpvm#8).
12. Rule 11: only recorded folders' lineages are watched; a failing watch is skipped; the start sweeps missed moves
    (Orc-Ting #39984).
13. Rule 40: an index file that is not Ting's is never changed or deleted; a 0-byte `ccting.db` is not foreign
    (Coord-sync #39541).
14. Rule 46: the cut line's N and M, a fractional limit, and the outside-focus list (Orc-Ting #40091).
15. Rule 56: a deadline-cut open resumes its marked generation while the lineage is unchanged (Coord-sync #39221).
16. Rule 56: a root graph built from nothing finishes once (#39291).
17. Rule 80 Recovery: a builder that takes the state folder ends every job row not its own first (#40659, #40929,
    store #40925).
18. Rule 80 Recovery: a job holds its graph by `graph_id`; discard spares only the caller's own job (#39051).
19. Rule 80 Recovery: a duplicate `publishing` row is dropped without touching what is published (store vqnxklzt#5).
20. Rule 80 Recovery: a published own generation whose file is missing is not finished (Orc-Ting #39987).
21. Rule 81: `call-search` given the guidance exits 1, `call-status` exits 0 (#39620).

## Why

Each closed a gap the spec left open, found by a lane building to it. None is a new product choice: each follows from
the rules it sits under, and the lanes already built to the answers.
