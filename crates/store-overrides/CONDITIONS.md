# Writing over a base graph

- content_paths separates changed content from same-hash stats → ../store-overlay/tests/stack/handle.rs::same_hash_stat_row_keeps_base_rows
- write_merged_rows preserves base content for stat changes → ../store-overlay/tests/stack/handle.rs::same_hash_stat_row_keeps_base_rows
- drop_merged_file hides a deleted base path → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- shadow_with_paths makes prior changes visible within a replacement → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- hide_base_edge suppresses an overridden edge only once → ../store-overlay/tests/stack/changes.rs::repeating_base_overrides_matches_full_store
- hide_base_reference suppresses an overridden reference only once → ../store-overlay/tests/stack/changes.rs::repeating_base_overrides_matches_full_store
- copy_base_references keeps the visible multiplicity of a key → ../store-overlay/tests/stack/changes.rs::repeating_base_overrides_matches_full_store
- copy_parked_base_references makes matching base failures available to requeue → ../store-overlay/tests/stack/changes.rs::removed_duplicate_requeues_parked_base_references
- overlay_reference_ids maps a base reference before changing it → ../store-overlay/tests/stack/row_ids.rs::handle_row_id_calls_answer_without_writing_the_base
- overlay_references changes the ids used for parking → ../store-overlay/tests/stack/row_ids.rs::handle_row_id_calls_answer_without_writing_the_base
- layered_edge_keys accepts ids from the merged view → ../store-overlay/tests/stack/row_ids.rs::handle_row_id_calls_answer_without_writing_the_base
- delete_merged_edges removes the selected rows without touching the base → ../store-overlay/tests/stack/row_ids.rs::handle_row_id_calls_answer_without_writing_the_base
- layered_edge_by_id returns a visible edge and misses zero → ../store/tests/contract.rs::layered_row_ids
- layered_reference_by_id returns a visible reference and misses zero → ../store/tests/contract.rs::layered_row_ids
