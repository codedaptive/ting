# 0120. An index in an older store format is deleted on first access and rebuilt

- Date of the decision: 2026-12-17
- Decided by: Bob (creator #27177), for round 2 of the 1.1.0 hotfix. It replaces creator's ruling #27168, which the
  designer had written in first with a copy from a sibling that Bob's rule leaves out.

## What changed in the spec

- Rule 56, new bullet, in Bob's words: "when Ting opens an index whose format is older than its own, it deletes it on
  that first access and rebuilds. A folder registered as an overlay rebuilds only its layer over its base; anything
  else gets a full rebuild. No error, no migration, no disk sweep, and the same for anyone running Ting." Until the
  rebuild finishes, answers give the building note (rule 39).
- Rule 56: `status` fails naming both formats only on an index in a newer store format; on an older one, the new
  bullet applies. Amends 0116.
- Rule 12: `index` stays a full build from scratch, except on an index in an older store format.

## Why

- 1.1.0 changed the store format from 10 to 11. With 1.1.0 installed, every index 1.0.2 had written refused every
  read, `sync` failed (`the index builder does not hold the root`), `index` said the index was in use and `init` said
  `Already initialized`: installing it left every index on the machine unusable (Orc-Ting's round 2 brief).
- Rebuilding on first access needs no step from the user, and a registered overlay rebuilds only its small layer, so
  the rebuild does not repeat the morning's jam (0116).
