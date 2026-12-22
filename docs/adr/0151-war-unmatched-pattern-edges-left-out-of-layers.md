# WAR 0151. A layer leaves out a synthesized edge from an unheld file whose pattern matched nothing below

- Date of the decision: 2026-12-20
- Decided by: Bob, through Director-Ting (#30306): "defer unmatched new pattern edges, record the omission as a WAR,
  not correct behavior, retire when a name-based index covers them". He was answering the question
  `layer-new-pattern-edges` (the designer, 2026-12-18, from Coord-resolve #28471 and the designer's #28482).
- Status: in force on develop (the 1.1.x line) and in Ting 1.2.0. ADR 0151 retires it when the proper fix lands.

## What it works around

Rule 11 promises that a merged answer equals the answer from one index synced with the same changes (develop
rule 11, "No mixed revisions"; the 1.2 text at `2245452`, :125). That promise has named exceptions, and this
omission is not one of them: it falls short of the promise.

A layer's synthesis writes the synthesized edges into and out of the paths it holds (1.2 :148). It finds an edge's
other end through what lies below it, by name, kind or path (ADR 0137), and through the synthesized edges below at the
paths it holds (#28482). There is one kind of edge it cannot find that way. Its source is a path the layer does not
hold, and that source's synthesis pattern matched nothing below, so no row below leads to it. Some examples:
- a route the base lacked, which an unheld test already calls;
- a component newly rendered by a bare tag;
- a Go type that now fits an interface through embedding.

Finding these edges would mean walking every test, JavaScript or Go file the layer does not hold. That costs about
0.5 to 30 seconds per sync, and rule 11 forbids it, because a layer's job reads only what changed. So layers leave
these edges out until the change reaches an index that holds both ends.

## What could go wrong while it stays in

- On a layered folder, `callers`, `impact` and every other answer that follows edges miss the unheld caller. For example, a new
  route handler in a request folder shows no caller from the unheld test that calls it.
- `affected` leaves that test out, so Jin may not run a test that reaches the change.
- Nothing in the answer says so. No rule 46 reason names this gap, so the answer can read `Complete`.
- A flat index, or a cold build of the same tree, has the edge, so the two answers differ.
- The edge appears once the change reaches the root: the root's own sync, or a cold build.

## The proper fix, and its owner

An index of synthesis patterns kept by name (route strings, tag uses, the types an embedding brings in), read by a
layer's synthesis, so the unheld source is found by name with no walk. When it lands, layers cover these edges, and
ADR 0151 records that and retires this WAR.

The owners are resolve (synthesis) and store (the index's table). The orchestrator cuts the order. No order is cut
today.

## The files that implement it

- `crates/resolve/src/synthesis/layer_synthesis.rs`, `synthesize_layer.rs` and `refresh_layer_synthesis.rs`, and
  `crates/index/src/overlay/refresh_layer.rs`, on develop. They find an unheld end only through the store below and
  the synthesized edges below at held paths, and make no pass over unheld files.
- On the 1.2 line, the layer's synthesis that sync builds to rule 11 at `2245452` (:148). It carries this WAR until the
  fix lands.
- No test may pin the gap as correct behaviour (#28482).
