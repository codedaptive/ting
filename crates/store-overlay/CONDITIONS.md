# SQLite overlay

The [graph contracts](../graph-api/CONDITIONS.md) cover the graph methods.

- Synthesized rows on an overlay match replacement on a full index → tests/stack/synthesis.rs::whole_graph_synthesis_replace_matches_full_store
- Replacing a base id hides the old node without hiding its edges → tests/stack/changes.rs::upserting_base_node_id_at_unshadowed_path_matches_full_store
- Removing a duplicate allows parked references from the base to reopen → tests/stack/changes.rs::removed_duplicate_requeues_parked_base_references
- Three layers agree with a full graph after edits → tests/stack/changes.rs::three_deep_writes_match_one_full_store
- Repeated base overrides do not duplicate visible rows → tests/stack/changes.rs::repeating_base_overrides_matches_full_store
- into_store maps layered row ids back to the correct rows without changing the base → tests/stack/row_ids.rs::handle_row_id_calls_answer_without_writing_the_base
- Local metadata overrides the base while absent keys fall through → tests/stack/row_ids.rs::handle_metadata_overlay_wins
- completion gives incomplete layers priority over unrecorded and complete layers → tests/stack/handle.rs::handle_completion_folds_stack
- into_store writes deletions, rows and metadata only to the overlay → tests/stack/handle.rs::handle_writes_land_only_in_overlay
- Vocabulary pruning keeps names visible in the merged graph → tests/stack/handle.rs::handle_prune_keeps_names_the_merged_view_carries
- Stat-only updates retain base rows for unchanged hashes → tests/stack/handle.rs::same_hash_stat_row_keeps_base_rows
- A moving base makes reads stale → tests/stack/pins.rs::a_moving_base_invalidates_reads_until_a_new_pin_is_committed
- clear_overlay_removing leaves no pin → tests/stack/pins.rs::a_moving_base_invalidates_reads_until_a_new_pin_is_committed
- write_batch_pinned restores reads against the new base → tests/stack/pins.rs::a_moving_base_invalidates_reads_until_a_new_pin_is_committed
- A plain store refuses an overlay file → tests/stack/pins.rs::an_overlay_needs_a_base_and_reader_handles_refuse_writes
- open_reader refuses a full index → tests/stack/pins.rs::an_overlay_needs_a_base_and_reader_handles_refuse_writes
- A read-only overlay converted to a handle refuses writes → tests/stack/pins.rs::an_overlay_needs_a_base_and_reader_handles_refuse_writes
- open clears legacy overrides and leaves the layer unpinned after migration → tests/stack/migration.rs::zit_a_version_eight_overlay_with_an_override_is_cleared_unpinned_and_stale
- open refuses missing files → tests/stack/state.rs::opening_missing_and_existing_paths
- open_reader leaves missing paths absent → tests/stack/state.rs::opening_missing_and_existing_paths
- open refuses a full index → tests/stack/state.rs::opening_missing_and_existing_paths
- create refuses an existing file → tests/stack/state.rs::opening_missing_and_existing_paths
- own_metadata rejects an unpinned layer → tests/stack/state.rs::opening_missing_and_existing_paths
- write_batch_pinned accepts an empty batch → tests/stack/state.rs::opening_missing_and_existing_paths
- create sets base_pin to the current content revision → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- own_metadata excludes inherited values → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- write_batch_with_metadata stores local metadata → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- copied_in starts false → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- write_count starts at zero → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- begin_index_job makes own_completion incomplete → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- finish_index_job increments the local count and completes only this layer → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- finish_index_job_removing rejects a key both written and removed without changing the count → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- finish_index_job_removing removes local keys on success → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- read_one_state returns top-first identities and local write counts → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer
- clear_overlay_removing rejects reserved keys without losing the pin → tests/stack/state.rs::overlay_job_and_snapshot_belong_to_the_top_layer

## Graph contracts
- The layered handle satisfies NodeReads through graph-api → tests/contract.rs::node_reads
- The layered handle satisfies EdgeReads through graph-api → tests/contract.rs::edge_reads
- The layered handle satisfies EdgeWrites through graph-api → tests/contract.rs::edge_writes
- The layered handle satisfies FileReads through graph-api → tests/contract.rs::file_reads
- The layered handle satisfies FileWrites through graph-api → tests/contract.rs::file_writes
- The layered handle satisfies CatalogReads through graph-api → tests/contract.rs::catalog_reads
- The layered handle satisfies CountReads through graph-api → tests/contract.rs::count_reads
- The layered handle satisfies ReferenceReads through graph-api → tests/contract.rs::reference_reads
- The layered handle satisfies ReferenceWrites through graph-api → tests/contract.rs::reference_writes
- The layered handle satisfies FailedReferencesBase through graph-api → tests/contract.rs::failed_references_base
- The layered handle satisfies IndexLayer through graph-api → tests/contract.rs::index_layer
- The layered handle satisfies LayerDepth through graph-api → tests/contract.rs::layer_depth
- The layered handle satisfies LayerStamps through graph-api → tests/contract.rs::layer_stamps
- The layered handle satisfies LayeredRowIds through graph-api → tests/contract.rs::layered_row_ids
- The layered handle satisfies FailedParseCountAt through graph-api → tests/contract.rs::failed_parse_count_at
- The layered handle satisfies SyncReads through graph-api → tests/contract.rs::sync_reads
- The layered handle satisfies MetadataWrites through graph-api → tests/contract.rs::metadata_writes
- The layered handle satisfies SynthesisWrites through graph-api → tests/contract.rs::synthesis_writes
- The layered handle satisfies SegmentVocabReads through graph-api → tests/contract.rs::segment_vocab_reads
- The layered handle satisfies StatsReads through graph-api → tests/contract.rs::stats_reads
- The layered handle satisfies TopLevelSignatureNodes through graph-api → tests/contract.rs::top_level_signature_nodes
- The layered handle satisfies TopLevelSignatureReads through graph-api → tests/contract.rs::top_level_signature_reads
- The layered handle satisfies OverlayBase, IndexRead and IndexWrite through graph-api → tests/contract.rs::overlay_base
- The layered handle supports a shared IndexRead object → tests/contract.rs::index_read

## SQLite errors
- An overlay reader satisfies the read-only graph contract → tests/errors.rs::read_only_overlay
- Direct writes to an overlay pin return ReservedPin → tests/errors.rs::reserved_and_stale_pin
- An unpinned layer reports StaleLayer with its identity → tests/errors.rs::reserved_and_stale_pin

- The merged handle exposes the stale overlay and raw base states → tests/contract.rs::stale_stack
