# 0137. A layer's synthesis reads through the base, and a base change can owe it

- Date of the decision: 2026-12-18
- Decided by: the designer, answering Coord-resolve (#28298, answer #28302) while Bob was away. This puts in plain
  words what rule 11's lines already said together. Rule 11's one exception to the merged-answer promise is unchanged.
  This is part of Ting 1.1.4 item 13, the one-file overlay sync.

## What changed in the spec

- **Rule 11, "A layer's build and sync touch only the layer."**
  - The rule says what "never sweeps the whole graph" means: no pass runs over every file or edge, and neither the
    build nor the sync resolves the base's pending references.
  - A new bullet: a pass that finds an edge's source or target by name or by file text reads through the base by
    name, kind or path to find the other end of an edge into or out of a path the layer holds, held or not. It writes
    only those edges, and only to the layer.
- **Rule 11, when synthesis is owed.** A new bullet: when a layer catches up over its base's new revision, the base's
  changes count among the changes, a change to a path the layer does not hold included. Synthesis is owed when such a
  change would owe it on one index.

## Why

- **The two promises did not conflict.**
  - Several synthesis passes find their source by name or file text: Go's `New` types, interface overrides, JSX
    children, test requests and HTTP routes, Pascal forms, SvelteKit's load and link, constant aliases and MyBatis.
  - Read only over the layer's held paths and one hop, they missed edges from an unheld source into a held target, and
    MyBatis could bind a name to a wrong target (Coord-resolve #28298).
  - Rule 11 promises that a merged answer equals one index's, except for a synthesized edge between two unheld paths.
    It also says that synthesis covers the edges into and out of the changed files, and that the sync reads through
    the base. So these edges were already owed.
  - "Sweep" is ADR 0122's word for the cost it removed: synthesis and resolution run over the whole graph, base and
    layer, which resolved the base's pending references into the layer. A read through the base that finds one edge's
    other end is not that.
- **A false edge is a wrong answer.** Widening the exception would have let an edge into a changed file go missing or
  point to the wrong place. That is a change to Bob's promise, not a reading of it.
- **The layer owns its edges into held paths.** The layer's synthesized edges into and out of a path it holds replace
  the base's. So when the base changes an unheld file that one of those edges came from, the base's own sync rewrites
  only the base's edges, which the layer hides. Only the layer's synthesis brings that edge up to date.

## Choices the designer made

- **Reads by name, kind or path.** A pass looks up the other end. It does not walk every file or node to find it, so
  a layer's sync still costs what its changes cost. A pass that can find its sources only by such a walk is to be
  named to the designer, with its time on a large repository. That would be a question for Bob.
- **How the layer tells that a base change owes synthesis is the resolve and sync lanes' choice.** The layer records
  synthesis inputs for its held paths only, and the rule does not say it must record more.
