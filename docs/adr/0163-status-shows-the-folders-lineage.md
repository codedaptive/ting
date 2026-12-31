# 0163. status shows the folder's lineage: newest, in-progress and pinned graph per step

- Date of the decision: 2026-12-26 to 2026-12-27
- Decided by: the designer, for milestone 1.2's acceptance evidence (creator #40339, Orc-Ting #40351), with the
  choices of Coord-store and Orc-Ting confirmed (#40352, #40361, #40364, #40451, #40476, #40696).
- Status: **Accepted.**

## What changed in the spec

- **status (new bullet after "status reads through an open of its own", SPEC :94).** For each lineage step, keyed by
  repository, branch, parent and scope digest, status gives the newest graph (the pointer publication moves), the
  newest graph still preparing or publishing, and the graph the folder's own layer pins, in text and JSON.
- A pin move under way shows only there: in progress beside pinned, then newest differing from pinned.
- The registry is read through a read-only open that writes nothing and never waits; missing, busy or another format
  gives `**Lineage:** not read (no registry, another format, or busy)` and JSON `"lineage": null`.
- Each status open is stamped with the own layer's published generation (or a flat index's published state) from the
  same open; an earlier open is reused only on a matching stamp, and no stamp means no reuse (Orc-Ting #40704).
- The bullet for status on a folder whose pins are moving (rule 78) is removed: the chain now comes from version
  control and that signal is gone (server #40693); a pin move shows in the lineage instead, and status reads its
  counts as usual.

## Why

Milestone 1.2 must prove that a moved branch's own graph was published at the new commit and the newest pointer
moved, while dependents stay pinned. No command showed a branch's newest graph: status showed only pins, the queue
was read by nothing, and the builder log gives job start and end only. Parity could not prove publication without
going around store's interface. The read keys on the full step, since a branch alone has one newest per parent and
scope (rule 77). It never waits, so it keeps Bob's rule that status never waits behind the builder (#28985).
