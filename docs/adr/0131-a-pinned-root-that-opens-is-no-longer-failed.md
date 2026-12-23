# 0131. A pinned root that opens is no longer one whose open failed

- Date of the decision: 2026-12-18
- Decided by: the designer while Bob was away (#27780, on server's pinned-pass change for Ting 1.1.3). A reading of
  rule 13 made plain, written in at Kong's request (Orc-Ting, #27796).
- Replaced by 0150 (2026-12-20) for Ting 1.2.0; Ting 1.1.x still follows this record.

## What changed in the spec

- Rule 10, "A failed open or build is never queued again in a loop": the pinned pass does not open again a pinned root
  whose open failed while the server runs, until the root opens.
- Rule 13, new sub-bullet: when the pass's open of a pinned root succeeds, or the pass finds it open (a caller opened
  it), the pass forgets the failure and opens the root again whenever it is not open, as it does any pinned root.

## Why

- Server's change kept a root's failed record, marked spent, after its one reopen succeeded
  (`crates/server-host/src/pinned_open/pinned_opener_run.rs:24-35` at ee8e8ba896). Pinned roots skip the idle close
  (`crates/server-core/src/projects/open_projects_close_idle.rs:28-33`), so such a root closes only when something
  closes it, such as an `index` run. After that, the pass never opened it again while the server ran, against rule
  13's "always open and current".
- Rule 13 skips only a root whose open failed. A root whose last open succeeded has not failed. Server drops the
  record on a successful open and when the pass finds the root open (a2417fc287, server #27784).

## Choices the designer made in the wording

- A caller's successful open clears the failure once the pass finds the root open, as the pass's own open does, since
  either one shows the root opens. The pass learns of a caller's open only by finding the root open.
