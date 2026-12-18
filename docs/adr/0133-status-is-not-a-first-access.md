# 0133. `status` is not a first access of an older-format index

- Date of the decision: 2026-12-18
- Decided by: the designer while Bob was away, on Orc-Ting's pick (#27904, from Coord-sync #27900, for Ting 1.1.4).

## What changed in the spec

Rule 56 gets a sub-bullet beside the newer-format `status` line:

- `status` on an index in an older store format, a folder's own or an overlay's layer, reads the format and nothing
  else. It deletes, opens and queues nothing.
- Beside the format it says `older format: rebuilt on the next open`, with no queue place. In JSON that is
  `"indexJob": "olderFormat"`.
- It gives no counts and never says the index is up to date.
- On an overlay, it gives `layerBuild` only while a build of the layer is queued, running or failed.

## Why

- **Status never queues.** Rule 56 deletes and rebuilds an older-format index on first access, in Bob's words "when
  Ting opens an index". Rule 10 says `status` never queues on a builder and changes nothing by being read. Rule 56
  already says `status` does not open an index in a newer format. So `status` is not a first access, in either
  direction.
- **Today's answer was false.** `status` on such an overlay answered that the layer's build was queued with no job
  queued: `crates/builder/src/builder/layer_state_of.rs:41` falls through to `Queued` for any unfinished layer. Since
  sync's 1.1.4 fix, the start-up scan skips such layers, so nothing would ever run the promised build.
- **The format is the only thing status can trust.** An index in an older format is rebuilt rather than read (rule 56:
  "no migration"). Reading only its format gives nothing it could misread.

## Choices the designer made in the wording

- **The line covers a folder's own index as well as a layer.** Rule 10's "`status` never queues" holds for both. If
  a plain index needs code beyond 1.1.4's listed items, Orc-Ting puts that on the next version's list.
- **`indexJob` carries the state, not `layerBuild`.** A plain index has no layer, so one field serves both.
  `layerBuild` is given only while a build of the layer is queued, running or failed, so it never claims a build
  nobody runs.
