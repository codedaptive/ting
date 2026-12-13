# Merging graph layers

- merged_dominant_file ranks useful paths and preserves a runner-up below the floor → ../store/tests/contract.rs::file_reads
- merged_edges_with_ids keeps row ids consistent in both directions → ../store/tests/contract.rs::layered_row_ids
- merged_node_row_ids agrees with catalog paging → ../store/tests/contract.rs::layered_row_ids
- layered_distinct_node_names returns distinct sorted names → ../store/tests/contract.rs::sync_reads
- layered_parsed_file_counts omits empty groups → ../store/tests/contract.rs::count_reads
- merged_value_counts retains populated enum values in order → ../store/tests/contract.rs::count_reads
- merged_edges removes hidden rows across multiple layers → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- hidden_rows accounts for shadowed files, references and edges → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- duplicate_edges prevents double counting → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- merged_catalog_after continues past hidden rows → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- layered_page crosses from base to overlay in row order → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- PagedRow::row_id and set_row_id preserve exclusive cursors for catalog and reference pages → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- merged_prefix_matches keeps visible matches in name order → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- merged_substring_matches returns the visible matches in rank order → ../store-overlay/tests/stack/changes.rs::three_deep_writes_match_one_full_store
- pending_in_place preserves the cursor position of copied references → ../store-overlay/tests/stack/changes.rs::repeating_base_overrides_matches_full_store
