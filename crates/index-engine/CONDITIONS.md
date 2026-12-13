# index-engine

- A named sync extracts only changed files in scope → tests/paths.rs::only_the_named_files_that_changed_are_extracted_again
- Excluded named files leave the index → tests/paths.rs::a_named_file_the_project_now_excludes_leaves_the_index
- Only a full rescan repairs a missing row → tests/paths.rs::only_a_full_rescan_repairs_a_wiped_row
- Segment vocabulary is repaired before the changed file is written → tests/paths.rs::sync_segment_vocab_heals_before_writing_changed_file
- An edit, addition and removal match a cold build and use one sidecar batch → tests/sync.rs::an_edit_an_add_and_a_delete_leave_the_store_a_cold_build_would_and_one_sidecar_batch
- A stat-only change preserves the graph and updates the search stamp → tests/sync.rs::unchanged_content_only_needs_a_search_stamp_when_its_stat_changes
