# 0111. A cut-short index resumes by itself

- Date of the decision: 2026-12-12
- Decided by: the designer, while Bob was away, on creator's required fix-forward (#26461), raised from what Bob saw
  on omega that day.

## What changed in the spec

- Rule 56: an index found with its incomplete mark set, or holding references a cut-short job left waiting for
  resolution, gets one sync queued on it by itself, when the builder starts and when the index is first opened. Until
  that sync finishes its answers give `incomplete-index`, and `status` says the sync is queued or running.
- Rule 46: the `incomplete-index` detail says a sync is finishing the index and gives the count of references that
  wait for resolution, when there are any.

## Why

- On omega, moot's index was left with 166,980 references waiting for resolution after the machine rebooted mid-run.
  `callers` came back empty for a function with a caller, the agent stopped trusting Ting and fell back to shell
  searches, and the index stayed that way until a person ran `ccting sync`.
- Rule 56 already said the next build or sync finishes the work, and already queued one sync on an index with no
  record of its last job. It did not queue one on an index whose mark said its last job was cut short, so the work
  waited for someone to ask. That case is the same as the one rule 56 already handled.
- An agent reading an answer needs to know how much may be missing to judge it. A count of waiting references tells
  it; the bare reason did not.
