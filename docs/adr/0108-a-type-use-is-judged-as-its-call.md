# 0108. A type use is judged as the call it comes with

- Date of the decision: 2026-12-12
- Decided by: the designer, while Bob was away, on Orc-Ting's notes (#26132, #26145) from the resolve and tools
  lanes (#26130, #26129).

## What changed in the spec

- Rule 50: a `references` edge rule 65 adds is name-only exactly when the call edge it comes with is. It carries that
  edge's method and confidence, and the metadata `typeQualified: true`.
- Rule 46: the `name-only` reason says a same-named symbol may own the call or, for such a use, the type.
- Rule 59: `verified` is false for such a use when its call is name-only.

## Why

- Rule 65 already says the type use carries its call's confidence and is marked and counted the same way. Rules 46,
  50 and 59 still spoke only of call edges, so the name-only test read as never applying to a `references` edge.
- The lanes built it this way: the resolver copies the call's method and confidence onto the type edge with
  `typeQualified: true`, and `is_candidate_edge` treats that edge as its call. The spec now says what they built.
