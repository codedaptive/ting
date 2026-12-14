# tool-orphans-freshness

- No unsynced files has no failure → tests/cases/currency_failure.rs::no_unsynced_files_has_no_failure
- One unsynced file uses singular → tests/cases/currency_failure.rs::one_unsynced_file_uses_singular
- Seven unsynced files report two more → tests/cases/currency_failure.rs::seven_unsynced_files_report_two_more
- Relative paths with no parent segment are inside → tests/cases/is_inside_root.rs::relative_paths_with_no_parent_segment_are_inside
- Empty absolute parent and nul paths are outside → tests/cases/is_inside_root.rs::empty_absolute_parent_and_nul_paths_are_outside
- Unchanged and uncheckable files are skipped → tests/cases/unsynced_files.rs::unchanged_and_uncheckable_files_are_skipped
- Differing hashes are listed in diff order → tests/cases/unsynced_files.rs::differing_hashes_are_listed_in_diff_order
- Empty changes give no stale paths → tests/currency.rs::currency_follows_links_and_compares_only_recorded_readable_changes
- Changed targets of symlinks count in diff order alongside regular files → tests/currency.rs::currency_follows_links_and_compares_only_recorded_readable_changes
- Unrecorded, missing, deleted and unchanged files do not count → tests/currency.rs::currency_follows_links_and_compares_only_recorded_readable_changes
- A failed index read returns the graph error even when the file is absent → tests/currency.rs::failed_index_read_stops_before_the_file_is_checked
