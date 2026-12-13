# Sync inputs and synthesis

The [shared values](../index-data/CONDITIONS.md) define SyncResult.

- open_synthesis skips both calls if already pending → tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- A negative check leaves pending clear and skips the write → tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- A positive check marks once before setting pending → tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- A check error propagates without attempting the mark → tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- A failed mark propagates its error and leaves pending clear → tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
- check_synthesis passes the removal path and absent content to SynthesisMarks::opens → tests/synthesis.rs::file_changes_reach_the_marker_once
- Changed content reaches opens and a positive result calls mark → tests/synthesis.rs::file_changes_reach_the_marker_once
- Further files skip opens and mark once pending → tests/synthesis.rs::file_changes_reach_the_marker_once
- SyncRun::cancelled is false without a flag → ../index-replacement/tests/batches.rs::a_batch_of_files_calling_each_other_is_never_seen_absent_and_keeps_no_edge_from_a_gone_node
- A preset flag stops extraction → ../index-replacement/tests/batches.rs::a_flag_set_before_the_run_records_the_handed_over_file_failed_with_kernel_cancelled
- sync_synthesis_due treats overlays as pending → ../tessera-sync/tests/sync/overlay_engine/changes.rs::zit_overlay_build_writes_only_the_changed_files
- Pending references require synthesis before any write → ../tessera-sync/tests/sync/sync_synthesis_flag.rs::rit_a_sync_with_resolve_off_over_pending_references_leaves_the_key_at_1
- Removing a synthesis input marks a settled store, removing an unrelated file leaves it clear → ../tessera-sync/tests/sync/sync_synthesis_flag.rs::rit_removing_a_file_synthesis_touched_or_read_sets_the_key_to_1

- A synthesis mark takes effect only after a successful write → tests/synthesis.rs::synthesis_becomes_pending_only_after_a_successful_mark
