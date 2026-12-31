mod add_copy_causes;
mod add_hidden_reference_causes;
mod add_named_copy_causes;
mod add_reach_copy_causes;
mod appended_copies;
#[cfg(test)]
mod appended_copies_tests;
mod base_pin;
pub(in crate::database) mod base_references_from_nodes;
mod belongs_to_base;
mod boxed_layered_store_into_arc;
mod boxed_store_into_arc;
mod clear_overlay_removing;
pub(in crate::database) mod content_chain;
mod content_paths;
mod layered_content_chain;
#[cfg(test)]
mod layered_content_chain_tests;
mod store_content_chain;
#[cfg(test)]
mod store_content_chain_tests;
pub(in crate::database) mod layer_identities;
mod layered_layer_identities;
mod layered_store_layer_identities;
#[cfg(test)]
mod layered_store_layer_identities_tests;
mod store_layer_identities;
#[cfg(test)]
mod store_layer_identities_tests;
mod copy_base_key_groups;
mod copy_base_references;
mod copy_base_rows;
mod copy_listed_parked_base_references;
mod copy_parked_base_references;
mod count_hidden_pending_pages;
mod create;
mod decode;
mod delete_merged_edges;
mod delete_rows_with_ids;
mod drop_merged_file;
mod encode;
pub(in crate::database) mod counts_at;
pub(in crate::database) mod failed_parse_count_at;
pub(in crate::database) mod failed_references_base;
mod affected_edges;
mod clear_hidden_totals;
mod hidden_region_columns;
mod hidden_region_snapshot;
mod hidden_totals_add;
mod hidden_totals_combine;
mod hidden_totals_sub;
#[cfg(test)]
mod layered_parsed_file_counts_zit_tests;
mod merged_hidden_parsed;
#[cfg(test)]
mod merged_hidden_parsed_tests;
mod merged_hidden_values;
#[cfg(test)]
mod merged_hidden_values_tests;
mod path_state_content_hidden;
mod path_state_shadowed;
mod read_path_state;
mod recording_rows_finish;
mod recording_rows_new;
mod recording_rows_record;
mod recording_rows_take_tables;
mod remaining;
mod merged_hidden_graph;
#[cfg(test)]
mod merged_hidden_graph_tests;
mod hidden_stamp;
mod read_hidden_totals;
mod write_base_epoch;
mod write_hidden_totals;
#[cfg(test)]
mod hidden_totals_rows_tests;
mod layered_full_hidden_totals;
#[cfg(test)]
mod layered_full_hidden_totals_tests;
mod layered_stored_hidden_totals;
#[cfg(test)]
mod layered_stored_hidden_totals_tests;
mod delta_edges;
mod delta_pair_maps;
#[cfg(test)]
mod delta_pair_maps_tests;
mod delta_paths;
mod delta_pending;
mod hidden_totals_delta;
#[cfg(test)]
mod hidden_totals_delta_tests;
mod layer_transaction;
mod shadowed_reads_extend_in_place;
#[cfg(test)]
mod shadowed_reads_extend_in_place_tests;
mod shadowed_reads_remove_in_place;
#[cfg(test)]
mod shadowed_reads_remove_in_place_tests;
mod layer_transaction_touching;
#[cfg(test)]
mod layer_transaction_touching_tests;
mod overlay_edge_overrides;
mod overlay_reference_overrides;
mod layered_store_clear_caches_on_reconnect;
#[cfg(test)]
mod layered_store_clear_caches_on_reconnect_tests;
#[cfg(test)]
mod layer_transaction_tests;
mod hidden_base_edge_keys;
mod hidden_region;
mod path_state;
#[cfg(test)]
mod path_state_tests;
mod recording_rows;
#[cfg(test)]
mod recording_rows_tests;
mod recording_rows_row_store;
mod hidden_totals;
#[cfg(test)]
mod hidden_totals_tests;
mod hide_base_edge;
mod hide_base_reference;
mod hide_unpaired_below;
mod hide_for_causes;
mod in_place_pairs;
mod in_place_references;
mod projected_copy_rows;
#[cfg(test)]
mod projected_copy_rows_tests;
mod into_store;
pub(in crate::database) mod insert_or_ignore;
mod is_stat;
mod key_complete_batches;
mod keyed_memo;
#[cfg(test)]
mod key_complete_batches_tests;
#[cfg(test)]
mod keyed_memo_tests;
pub(in crate::database) mod latest_indexed_outside;
pub(in crate::database) mod layer_branches;
pub(in crate::database) mod layer_depth;
pub(in crate::database) mod layer_pending_references;
pub(in crate::database) mod layer_stamps;
mod layered_begin_index_job;
mod layered_fill_search_counts;
mod layered_catalog_reads;
mod layered_completion;
mod layered_copied_in;
mod layered_count_reads;
mod layered_distinct_node_names;
mod layered_delete_edges_by_id;
mod layered_delete_references_by_row_id;
mod layered_edge_by_id;
mod layered_edge_keys;
mod layered_edge_reads;
mod layered_edge_writes;
mod layered_failed_references_by_full_name_unpaired;
mod layered_failed_references_by_tail_unpaired;
mod layered_failed_references_unpaired;
mod layered_failed_retryable_candidates;
mod layered_failed_references_from_nodes;
mod layered_failed_references_named;
mod layered_failed_references_with_full_name;
mod layered_file_reads;
mod layered_file_paths;
mod layered_files_by_paths;
mod layered_index_health;
mod layered_file_writes;
mod layered_finish_index_job;
mod layered_finish_index_job_recording;
mod layered_finish_index_job_removing;
mod layered_heal_segment_vocab_if_empty;
mod layered_held_paths;
mod layered_hidden_edges;
mod layered_hidden_file_counts;
mod layered_hidden_pending_count;
mod layered_index_layer;
mod layered_latest_indexed_outside;
mod layered_layer_branches;
mod layered_layer_file_reads;
#[cfg(test)]
mod layered_layer_file_reads_tests;
mod layer_of;
mod node_pairs_in;
#[cfg(test)]
mod node_pairs_in_tests;
mod layered_layer_file_writes;
#[cfg(test)]
mod layered_layer_file_writes_tests;
mod override_cause_text;
#[cfg(test)]
mod override_cause_text_tests;
mod override_rows;
#[cfg(test)]
mod override_rows_tests;
mod layered_layer_stamps;
mod layered_metadata_writes;
mod layered_node_reads;
mod layered_own_completion;
mod layered_own_pending_references_after;
mod layered_page;
mod layered_park_references;
mod layered_parsed_file_counts;
mod layered_persist_resolve_batch;
mod layered_read_one_state;
mod layered_record_caught_up_recording;
mod layered_prune_name_segment_vocab;
mod layered_qualified_name_prefix_reads;
pub(in crate::database) mod layered_row_ids;
mod layered_pending_references_in_files_after;
mod layered_pending_references_in_files_count;
#[cfg(test)]
mod layered_pending_references_in_files_count_tests;
mod layered_reference_by_id;
mod layered_reference_reads;
mod layered_references_from_nodes;
mod layered_reference_writes;
mod layered_relabel;
mod layered_requeue_retryable_parked;
mod retarget_own_edges;
#[cfg(test)]
mod retarget_own_edges_tests;
pub(super) mod retryable_candidate;
mod retryable_eligible_ids;
mod retryable_name_causes;
mod layered_replace_edges_with_references;
mod layered_replace_node_pairs;
mod layered_replace_synthesized;
mod layered_failed_references_in_files_unpaired;
mod layered_requeue_parked_references_in_files;
mod layered_resolution_edges_by_source_files;
mod layered_resolution_edges_by_source_language;
mod layered_resolution_edges_from_sources;
mod visible_parked_references;
mod layered_resolution_edges_by_target_name;
mod layered_resolution_edges_through;
mod layered_return_paths;
mod layered_segment_vocab_reads;
mod layered_shadowed_reads;
mod layered_stats_reads;
mod layered_store;
mod layered_store_counts_at;
mod layered_store_failed_parse_count_at;
mod layered_store_layered_row_ids;
mod layered_store_new;
mod layered_store_new_sharing;
mod layered_store_overlay_base;
mod layered_sync_reads;
mod layered_open_status_reader;
mod layered_own_metadata;
mod layered_synthesis_writes;
mod layered_top_level_signature_nodes;
mod layered_top_level_signature_reads;
mod layered_write_batch_with_metadata;
mod layered_write_count;
mod local_bits;
mod merged_by_edge_key;
mod merged_catalog_after;
mod merged_dominant_file;
mod merged_edges;
mod merged_edges_with_ids;
mod merged_node_row_ids;
mod merged_prefix_matches;
mod merged_segmentable_name_pages;
mod merged_substring_matches;
mod merged_value_counts;
mod open;
mod open_graph_reader;
mod open_graph_reader_with;
mod open_reader;
mod open_status_graph_reader;
mod overlay_base;
mod overlay_node_pairs;
mod overlay_overrides;
mod overlay_reference_ids;
mod reference_copies;
mod overlay_references;
mod paged_row;
mod pair_copies;
mod pair_replaced_paths;
mod parked_base_references;
mod pending_in_place;
mod put_node_pairs;
mod reopened_base_references;
mod replace_held_paths;
mod replaced_of;
mod require_current_pin;
pub(in crate::database) mod shadow_cache;
mod shadow_cache_patch_through;
mod shadow_with_paths;
mod shadowed_paths;
mod shadowed_reads;
mod shadowed_reads_hides_content;
mod shadowed_reads_hides_edge;
mod shadowed_reads_hides_node;
mod shadowed_reads_hides_node_row;
mod shadowed_reads_hides_path;
mod shadowed_reads_hides_reference;
mod shadowed_reads_hides_reference_key;
mod shadowed_reads_ids_with_pairs_below;
mod shadowed_reads_in_place_local;
mod shadowed_reads_new;
mod shadowed_reads_replaces_node;
mod shadowed_reads_shown_edge;
mod shadowed_reads_with_in_place;
mod shadowed_reads_with_pairs;
mod shadowed_reads_with_replaced;
mod shadowed_reads_with_stat_paths;
mod stack_completion;
mod stat_paths;
mod store_counts_at;
mod store_failed_parse_count_at;
mod store_is_layered;
mod store_latest_indexed_outside;
mod store_layer_file_reads;
mod store_layer_file_writes;
mod store_layered_row_ids;
mod store_overlay_base;
mod store_replace_node_pairs;
mod tombstone_path;
mod tombstoned;
pub(in crate::database) mod top_level_signature_nodes;
mod unpinned_shadow;
mod visible_base_edge_keys;
mod visible_base_key_rows;
mod visible_base_references;
mod with_in_place_references;
mod write_batch_pinned;
mod write_merged_rows;
mod write_shadow;
pub use layered_store::LayeredStore;
pub use overlay_base::OverlayBase;
#[cfg(test)]
mod base_pin_tests;
#[cfg(test)]
mod base_references_from_nodes_tests;
#[cfg(test)]
mod belongs_to_base_tests;
#[cfg(test)]
mod boxed_layered_store_into_arc_tests;
#[cfg(test)]
mod boxed_store_into_arc_tests;
#[cfg(test)]
mod clear_overlay_removing_tests;
#[cfg(test)]
mod layered_replace_node_pairs_tests;
#[cfg(test)]
mod layered_replace_synthesized_tests;
#[cfg(test)]
mod copy_base_key_groups_tests;
#[cfg(test)]
mod copy_base_references_tests;
#[cfg(test)]
mod copy_base_rows_tests;
#[cfg(test)]
mod copy_parked_base_references_tests;
#[cfg(test)]
mod count_hidden_pending_pages_tests;
#[cfg(test)]
mod create_tests;
#[cfg(test)]
mod decode_tests;
#[cfg(test)]
mod delete_merged_edges_causes_tests;
#[cfg(test)]
mod delete_merged_edges_tests;
#[cfg(test)]
mod delete_rows_with_ids_tests;
#[cfg(test)]
mod drop_merged_file_tests;
#[cfg(test)]
mod encode_tests;
#[cfg(test)]
mod failed_references_base_tests;
#[cfg(test)]
mod hide_base_edge_tests;
#[cfg(test)]
mod hide_base_reference_tests;
#[cfg(test)]
mod hide_for_causes_tests;
#[cfg(test)]
mod in_place_pairs_tests;
#[cfg(test)]
mod in_place_references_tests;
#[cfg(test)]
mod insert_or_ignore_tests;
#[cfg(test)]
mod into_store_tests;
#[cfg(test)]
mod layered_begin_index_job_tests;
#[cfg(test)]
mod layered_fill_search_counts_tests;
#[cfg(test)]
mod layered_catalog_reads_tests;
#[cfg(test)]
mod layered_completion_tests;
#[cfg(test)]
mod layered_copied_in_tests;
#[cfg(test)]
mod layered_count_reads_tests;
#[cfg(test)]
mod layered_delete_edges_by_id_tests;
#[cfg(test)]
mod layered_delete_references_by_row_id_causes_tests;
#[cfg(test)]
mod layered_delete_references_by_row_id_tests;
#[cfg(test)]
mod layered_edge_by_id_tests;
#[cfg(test)]
mod layered_edge_keys_causes_tests;
#[cfg(test)]
mod layered_edge_keys_tests;
#[cfg(test)]
mod layered_edge_reads_tests;
#[cfg(test)]
mod layered_edge_writes_tests;
#[cfg(test)]
mod layered_failed_references_named_tests;
#[cfg(test)]
mod layered_failed_references_with_full_name_tests;
#[cfg(test)]
mod layered_failed_references_from_nodes_tests;
#[cfg(test)]
mod layered_failed_references_by_tail_unpaired_tests;
#[cfg(test)]
mod layered_failed_references_unpaired_tests;
#[cfg(test)]
mod layered_failed_retryable_candidates_tests;
#[cfg(test)]
mod layered_failed_references_by_full_name_unpaired_tests;
#[cfg(test)]
mod layered_parsed_file_counts_tests;
#[cfg(test)]
mod layered_file_reads_tests;
#[cfg(test)]
mod layered_file_paths_tests;
#[cfg(test)]
mod layered_files_by_paths_tests;
#[cfg(test)]
mod layered_index_health_tests;
#[cfg(test)]
mod layered_file_writes_tests;
#[cfg(test)]
mod layered_finish_index_job_removing_tests;
#[cfg(test)]
mod layered_finish_index_job_tests;
#[cfg(test)]
mod layered_heal_segment_vocab_if_empty_tests;
#[cfg(test)]
mod layered_hidden_edges_tests;
#[cfg(test)]
mod layered_hidden_file_counts_tests;
#[cfg(test)]
mod layered_hidden_pending_count_tests;
#[cfg(test)]
mod layered_index_layer_tests;
#[cfg(test)]
mod layered_latest_indexed_outside_tests;
#[cfg(test)]
mod layered_layer_stamps_tests;
#[cfg(test)]
mod layered_metadata_writes_tests;
#[cfg(test)]
mod layered_node_reads_tests;
#[cfg(test)]
mod layered_own_completion_tests;
#[cfg(test)]
mod layered_page_tests;
#[cfg(test)]
mod layered_park_references_causes_tests;
#[cfg(test)]
mod layered_park_references_tests;
#[cfg(test)]
mod layered_persist_resolve_batch_causes_tests;
#[cfg(test)]
mod layered_persist_resolve_batch_tests;
#[cfg(test)]
mod layered_qualified_name_prefix_reads_tests;
#[cfg(test)]
mod layered_read_one_state_tests;
#[cfg(test)]
mod layered_record_caught_up_recording_tests;
#[cfg(test)]
mod layered_reference_by_id_tests;
#[cfg(test)]
mod layered_reference_reads_tests;
#[cfg(test)]
mod layered_references_from_nodes_tests;
#[cfg(test)]
mod layered_reference_writes_tests;
#[cfg(test)]
mod layered_requeue_retryable_parked_causes_tests;
#[cfg(test)]
mod layered_requeue_retryable_parked_tests;
#[cfg(test)]
mod retryable_candidate_tests;
#[cfg(test)]
mod retryable_eligible_ids_tests;
#[cfg(test)]
mod retryable_name_causes_tests;
#[cfg(test)]
mod layered_replace_edges_with_references_tests;
#[cfg(test)]
mod layered_resolution_edges_by_source_language_tests;
#[cfg(test)]
mod layered_resolution_edges_by_target_name_tests;
#[cfg(test)]
mod layered_resolution_edges_through_tests;
#[cfg(test)]
mod layered_resolution_reads_fixture_tests;
#[cfg(test)]
mod layered_row_id_writes_fixture_tests;
#[cfg(test)]
mod layered_row_ids_fixture_tests;
#[cfg(test)]
mod layered_shadowed_reads_tests;
#[cfg(test)]
mod layered_segment_vocab_reads_tests;
#[cfg(test)]
mod layered_stale_reads_tests;
#[cfg(test)]
mod layered_stats_reads_tests;
#[cfg(test)]
mod layered_store_equality_tests;
#[cfg(test)]
mod layered_store_counts_at_tests;
#[cfg(test)]
mod layered_store_failed_parse_count_at_tests;
#[cfg(test)]
mod layered_store_layered_row_ids_tests;
#[cfg(test)]
mod layered_store_overlay_base_tests;
#[cfg(test)]
mod layered_synthesis_writes_tests;
#[cfg(test)]
mod layered_sync_reads_tests;
#[cfg(test)]
mod layered_own_metadata_tests;
#[cfg(test)]
mod layered_three_deep_tests;
#[cfg(test)]
mod layered_top_level_signature_reads_tests;
#[cfg(test)]
mod layered_write_batch_with_metadata_tests;
#[cfg(test)]
mod layered_write_count_tests;
#[cfg(test)]
mod merged_by_edge_key_tests;
#[cfg(test)]
mod merged_catalog_after_tests;
#[cfg(test)]
mod merged_dominant_file_tests;
#[cfg(test)]
mod merged_edges_tests;
#[cfg(test)]
mod merged_edges_with_ids_tests;
#[cfg(test)]
mod merged_node_row_ids_tests;
#[cfg(test)]
mod merged_prefix_matches_tests;
#[cfg(test)]
mod merged_substring_matches_tests;
#[cfg(test)]
mod merged_value_counts_tests;
#[cfg(test)]
mod open_reader_tests;
#[cfg(test)]
mod open_tests;
#[cfg(test)]
mod overlay_fixture_tests;
#[cfg(test)]
mod overlay_node_pairs_tests;
#[cfg(test)]
mod overlay_overrides_tests;
#[cfg(test)]
mod overlay_reference_ids_tests;
#[cfg(test)]
mod overlay_references_tests;
#[cfg(test)]
mod paged_row_tests;
#[cfg(test)]
mod pair_copies_tests;
#[cfg(test)]
mod parked_base_references_tests;
#[cfg(test)]
mod pending_in_place_tests;
#[cfg(test)]
mod require_current_pin_tests;
#[cfg(test)]
mod shadow_cache_patch_through_tests;
#[cfg(test)]
mod shadow_cache_tests;
#[cfg(test)]
mod shadow_with_paths_tests;
#[cfg(test)]
mod shadowed_paths_tests;
#[cfg(test)]
mod shadowed_reads_fixture_tests;
#[cfg(test)]
mod shadowed_reads_hides_content_tests;
#[cfg(test)]
mod shadowed_reads_hides_edge_tests;
#[cfg(test)]
mod shadowed_reads_hides_node_row_tests;
#[cfg(test)]
mod shadowed_reads_hides_node_tests;
#[cfg(test)]
mod shadowed_reads_hides_path_tests;
#[cfg(test)]
mod shadowed_reads_hides_reference_tests;
#[cfg(test)]
mod shadowed_reads_hides_reference_key_tests;
#[cfg(test)]
mod shadowed_reads_ids_with_pairs_below_tests;
#[cfg(test)]
mod shadowed_reads_in_place_local_tests;
#[cfg(test)]
mod shadowed_reads_new_tests;
#[cfg(test)]
mod shadowed_reads_replaces_node_tests;
#[cfg(test)]
mod shadowed_reads_shown_edge_tests;
#[cfg(test)]
mod shadowed_reads_with_in_place_tests;
#[cfg(test)]
mod shadowed_reads_with_pairs_tests;
#[cfg(test)]
mod shadowed_reads_with_replaced_tests;
#[cfg(test)]
mod shadowed_reads_with_stat_paths_tests;
#[cfg(test)]
mod stack_completion_tests;
#[cfg(test)]
mod stat_paths_tests;
#[cfg(test)]
mod store_counts_at_tests;
#[cfg(test)]
mod store_failed_parse_count_at_tests;
#[cfg(test)]
mod store_latest_indexed_outside_tests;
#[cfg(test)]
mod store_layered_row_ids_tests;
#[cfg(test)]
mod store_overlay_base_tests;
#[cfg(test)]
mod tombstone_path_tests;
#[cfg(test)]
mod unpinned_shadow_tests;
#[cfg(test)]
mod visible_base_edge_keys_tests;
#[cfg(test)]
mod visible_base_key_rows_tests;
#[cfg(test)]
mod visible_base_references_tests;
#[cfg(test)]
mod write_batch_pinned_tests;
#[cfg(test)]
mod write_merged_rows_tests;
#[cfg(test)]
mod write_shadow_tests;
#[cfg(test)]
mod zit_resolution_equality_tests;
