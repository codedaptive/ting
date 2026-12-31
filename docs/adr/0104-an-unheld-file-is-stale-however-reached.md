# 0104. A file the index should hold is stale however the answer reached it

- Date of the decision: 2026-12-11
- Decided by: the designer, while Bob was away, on Kong's finding (#26024, via Orc-Ting #26026).
- Amends: 0100.

## What changed in the spec

- Rule 33: the stale clause for a file the index does not hold now says it in its own words: a file on disk that
  Ting indexes (not an ignored path, and in a language it parses) and that is not in the index, whether the asker
  named it (rule 35) or the answer reached it another way.

## Why

- 0100's wording leaned on rule 35, which covers only a file the asker names. The case 0100 decided, a file an answer
  reaches without the asker naming it, had no words of its own in rule 33.
- What counts as stale is unchanged from 0100.
