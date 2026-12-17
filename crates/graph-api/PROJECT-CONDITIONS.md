# Resolution commits and project graph reads

## CommitResolution
- Duplicate edges count separately from successful inserts → contract::commit_resolution
- Deleting one repeated row id leaves equal-key siblings intact → contract::commit_resolution
- Parking one sibling makes it discoverable by tail and leaves the other pending → contract::commit_resolution
- A missing deletion and a failure without a row id change nothing → contract::commit_resolution
- A failed commit leaves no inserted edges → contract::commit_resolution
- A failed commit retains every pending row id → contract::commit_resolution
- A failed commit parks no rows → contract::commit_resolution
- Failure preserves the content revision → contract::commit_resolution
- The same writer accepts a subsequent valid batch → contract::commit_resolution

## IndexStatusReads and LayerStamps
- completion starts unrecorded → contract::index_status
- A valid write count means complete → contract::index_status
- An incomplete marker takes precedence → contract::index_status
- copied_in is false without the mark → contract::index_status
- A mark with value zero counts as present → contract::index_status
- db_size_bytes is positive for a populated graph → contract::index_status
- wal_size_bytes is positive after an outstanding write → contract::index_status
- layer_stamps includes the write count → contract::index_status
- The stored revision is preserved → contract::index_status
- Stamps include completion and copy status → contract::index_status
- A current graph needs no stale layer guidance → contract::index_status

## FailedReferenceReads
- failed_references_with_full_name ignores pending rows → contract::paired_reads
- An empty list matches nothing → contract::paired_reads
- A tail alone cannot select a qualified name → contract::paired_reads
- Repeated names select each row once → contract::paired_reads
- Rows without a source node are omitted → contract::paired_reads
- Matches carry the stored source and row id → contract::paired_reads
- Matches sort by full name before row id → contract::paired_reads
- A tail query can return several full names → contract::paired_reads

## Snapshot and stale layers
- snapshot retries an error across a changed stamp → contract::snapshots
- A settled error propagates → contract::snapshots
- A moving index stops at STATE_READ_TRIES and returns the last states → contract::snapshots
- Invalid counts fail completion → contract::snapshots
- A stamp error prevents the callback → contract::snapshots
- A matching pin yields no guidance → contract::stale_stack
- A moved base identifies the pinned layer → contract::stale_stack
- Raw states are returned top first even after a pin mismatch → contract::stale_stack
- A settled project has no outstanding WAL → ../tool-protocol/src/contracts/mod.rs::populated_project
## Read-only writers
- write_batch rejects an empty batch on a reader → contract::reject_writes
- delete_file_rows rejects a missing path on a reader → contract::reject_writes
- replace_file_rows rejects an empty replacement on a reader → contract::reject_writes
- delete_edges_by_key rejects empty keys on a reader → contract::reject_writes
- set_metadata rejects writes on a reader → contract::reject_writes
- delete_references_by_key rejects empty keys on a reader → contract::reject_writes
- replace_synthesized_edges rejects empty inputs on a reader → contract::reject_writes
