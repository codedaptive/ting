# 0149. The older-format rebuild window

- Date of the decision: 2026-12-19
- Decided by: Orc-Ting (#29343), choosing server's three picks (#29341). The designer wrote them into the spec while
  Bob was away. Bob reviews it on his return.

## What changed in the spec

- **Rule 39, the queued note.** A root whose index in an older store format waits for its rebuild (rule 56) is a
  queued first build, so its building note says it is queued and gives its place.
- **Rule 56, a rebuild that did not finish.** An index deleted for its rebuild, with no rebuild queued or running, is
  owed that rebuild. The next open or command on the folder, other than `status`, queues it once and answers the
  queued note. It never answers `Ting not initialized`.
- **Rule 56, `status` on an older index.** Once an open has queued the rebuild, the older-format line is
  `older format: rebuild queued, place <N>`, and the JSON adds `"queuePlace": <N>`.

## Why

- **Jin read "no index" during a rebuild.** On 1.1.4, `ccting checkpoint --json` on an overlay waiting for its
  older-format rebuild answered `Ting not initialized`, so Jin ran its full test set (creator #29261, Orc #29264). The
  folder was initialized; only Ting's rebuild was pending.
- **The spec left three gaps in that window.** Rule 39 gave a queue place for a queued sync but not for a queued
  rebuild. No line covered a rebuild whose process ended before it finished. And `status` said no job was queued even
  when an open had queued one.
