# 0148. Ting marks each file that reads an environment variable (accepted, not built)

- Date of the decision: 2026-12-19
- Decided by: Bob, through Director-Jin (#13710, #13711, #13726) and creator (#29030, #29071). He chose option B: the
  flag is built on Ting's cleanup branch after the working release ships, and Jin's build 3 does not depend on it. The
  designer wrote the rule while Bob was away, in the shape Bob accepted from the designer's #29042. Bob reviews the
  wording on his return.

## What changed in the spec

- **Rule 75, new, accepted and not built.** When Ting extracts a source file, it scans it, as best it can, for a read
  of an environment variable. It records whether it found one, and `files -j` gives the flag on each file's entry.
- **No new reach.** Jin runs every test whose file is flagged, and every test that reaches a flagged file through its
  dependencies. It finds the second kind with `affected` on the flagged files (rule 48), so Ting adds no reach of its
  own.
- No lane builds it until an order names it, on the cleanup branch.

## Why

- **Jin cannot reuse a stored result for a test that reads the environment.** That test's outcome can change while
  its code does not. Bob's change has Jin run such tests every time, with an agent warning, instead of reusing a
  stored result or receipt (#29030).
- **The reach already exists.** `affected` answers which tests reach a set of files through the code graph. A flag
  per file is all Ting has to add.

## Choices left open

- What counts as a read in each language, the flag's JSON key, and whether the text form of `files` shows the flag.
  These are settled when the order is written. A corner case found then is a plain edit of the rule.
