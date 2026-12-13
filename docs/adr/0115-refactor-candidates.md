# 0115. Refactor candidates from the graph

- Date of the decision: 2026-12-13
- Decided by: Bob, with creator.

## What changed in the spec

- Rule 73, new: `refactor-candidates` (MCP `refactor_candidates`, CLI `ccting refactor-candidates`) returns the places
  where the code breaks the house design rule, ranked: deep chains, uses that reach around a unit's interface,
  duplicates, misplaced functions and hubs with side effects that others depend on directly.

## Why

- Bob: tests exist to verify that the code works and that it is structurally sound. Tests that are hard to build or
  that compile deep chains of the code are a warning that the code needs a refactor, and code that cannot be tested
  efficiently is very likely leaving performance on the table.
- Ting's own crates showed it on 2026-12-13: 3,452 public functions and 59 traits, the store compiled into 295 of 470
  tested packages, and test chains up to 80 crates long. Jin's code slop warning shows the symptom per test; the graph
  shows the cause per unit, so a lead can pick the fixes that shorten the most tests first.
- One call, ranked by how many tests a fix shortens, keeps the answer short enough to act on.
