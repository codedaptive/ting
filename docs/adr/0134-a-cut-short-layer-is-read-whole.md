# 0134. A layer whose last job was cut short is read whole by its next sync

- Date of the decision: 2026-12-18
- Decided by: the designer while Bob was away, on Orc-Ting's pick (#27932, Kong's question via Coord-sync #27930, on
  ADR 0132 for Ting 1.1.4 item 13).

## What changed in the spec

- **Rule 11, ADR 0132's line:** the narrow sync now applies to a layer that is current over its base and has no
  incomplete mark (rule 56).
- **A new sub-bullet under it, for a layer that has the mark:**
  - Its next sync, a watcher's sync of named paths included, looks at every path that may differ from the base, as
    the layer's build does:
    - the paths version control reports as changed since the base's revision;
    - the uncommitted changes;
    - the paths whose scope differs from the base's;
    - every path the layer holds.
  - Its finishing write clears the mark.

## Why

- **The mark means the rows are not the last finished state** (rule 56).
- **The recorded revision can't narrow the sync.** It moves only in a job's finishing write, so a cut-short job
  leaves the old one in place.
  - That job may have cleared the layer for a rebuild.
  - Paths that differ from the base through commits older than the recorded revision are then missing from the
    layer, and changes since that revision do not name them.
- **A watcher's list can't narrow it either.** The list names only what the watcher saw, not what the stopped job
  left unwritten.
- **1.1.3 already worked this way.** A marked layer was finished by running its build's sync again over the base's
  revision (`crates/index/src/overlay/finish_overlay.rs`, through `catch_up_overlay.rs:71-74`).

## Choices the designer made in the wording

- **The line says which paths the sync looks at, not how it tells that a file changed.** As in ADR 0132, how it tells
  is the sync lane's choice. For example, 1.1.3's finish skips a file the stopped build already wrote and that still
  matches.
- **Whether the layer is cleared first is left open.** Rule 56 says the next sync "finishes the work or starts it
  again", so either is allowed.
