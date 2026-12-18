# 0122. An overlay's build and sync touch only its layer

- Date of the decision: 2026-12-17
- Decided by: creator (#27305, from Ting-Creator), for Ting 1.1.1. When synthesis is owed, and why the base's pending
  references stay the base's: the designer (#27298 to Coord-sync, #27299 to Orc-Ting), while Bob was away.

## What changed in the spec

- Rule 11, under "The overlay is built by the existing sync", three new bullets:
  - A layer's build and sync touch only the layer. Extraction, resolution and callback synthesis cover the layer's
    changed files and the edges into and out of them. The layer's synthesized edges into and out of a path it holds
    replace the base's. Neither ever sweeps the whole graph.
  - Synthesis is owed when the same changes on one index would owe it, or when the layer's own cut-short job left
    synthesis or references pending, never for what the base left pending.
  - Neither resolves the base's pending references. The sync rule 56 queues on the base does that, and until it
    finishes, answers through the layer say the index is incomplete.
- Rule 11, Merged answers: a merged answer still equals one index synced with the same changes, with one exception. A
  synthesized edge between two paths the layer does not hold stays as the base has it.

## Why

- An overlay is meant to cost what its changes cost. Before this change, any overlay sync that wrote a file marked
  synthesis due. It then ran synthesis over the whole graph, base and layer, and its sweep resolved the base's
  pending references into the layer.
  - One layer open ran 33 minutes while 28 first builds waited behind it (creator #27305).
  - Most of that time was spent elsewhere, as measured afterwards (Orc #27321). Of one 28 min 32 s layer catch-up,
    26 min 50 s went to the extraction and write loop, which rebuilt the layered view in full before each file, a
    cost that grows with the square of the layer's size; resolution took 60 s, the sweep 18 s and synthesis 2 s.
    That layer held 7,038 files, not the 36 first reported (Orc #27291), because its base was parked two commits
    behind. Ting 1.1.1 removes that cost as well. This rule keeps synthesis and resolution to the layer, so a layer
    still costs only what its changes cost.
- The base's pending references are the base's work. An overlay holds only the paths that differ from its base, and
  its sync writes only to the overlay, so resolving them there put rows for unchanged paths into the layer. Rule 56
  already queues a sync on any index that a cut-short job left them in.
- When synthesis is owed follows the fork. One index's sync reruns synthesis only when its changes make it due, so a
  layer whose changes would not make it due runs none either.
- Synthesis passes join files: a callback registered in one file wires a function in a second file to one in a third,
  an interface is paired with classes in other files under a per-channel limit, and JSX tags are read through modules
  that other files import. So limiting synthesis to edges into and out of the changed files misses an edge between
  two unchanged files that a change alters. That edge stays as the base has it until the change reaches a whole index
  with no base, whose sync reruns synthesis as one index does.
