# 0112. A cut `callees` list says how to show all

- Date of the decision: 2026-12-12
- Decided by: the designer, while Bob was away, on Orc-Ting's question (#26517) from Coord-server (#26511).

## What changed in the spec

- Rule 46, `cut-short`: `callees` gives the line `callers` gives when it stops at its limit, with `callees` in place
  of `callers`, over MCP and on the CLI. A list that did not stop at its limit gives no such line. Amends 0089, which
  left the callees line unchanged.

## Why

- "Unchanged" quoted no text, and the code had two forms: the server's `Showing N of M; pass --limit to widen.` and
  the CLI's `Showing N of M; pass --limit M to widen.` An agent reading a cut `callees` list has the same need 0089
  met for `callers`: to see from the answer how to get the rest.
- One form for both lists is one thing to learn and one thing to test.
