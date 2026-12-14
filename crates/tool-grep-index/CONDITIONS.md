# tool-grep-index

- Duplicates are suffixed in output order and null symbols are ignored → tests/contracts/assign_ids.rs::duplicates_are_suffixed_in_output_order_and_null_symbols_are_ignored
- Strict removes questionable calls and changed files lose attribution → tests/contracts/attribution.rs::strict_removes_questionable_calls_and_changed_files_lose_attribution
- Column containment orders but does not filter → tests/contracts/enclosing_node.rs::column_containment_orders_but_does_not_filter
- Multiline zero end column contains end line → tests/contracts/enclosing_node.rs::multiline_zero_end_column_contains_end_line
- Ties use lines then columns then binary id → tests/contracts/enclosing_node.rs::ties_use_lines_then_columns_then_binary_id
- Non enclosing kinds are skipped → tests/contracts/enclosing_node.rs::non_enclosing_kinds_are_skipped
- Equal size and mtime are unchanged without hashing → tests/contracts/file_matches_row.rs::equal_size_and_mtime_are_unchanged_without_hashing
- Differing stamp uses hash even when size is unchanged → tests/contracts/file_matches_row.rs::differing_stamp_uses_hash_even_when_size_is_unchanged
- Oversize is checked using its stamp → tests/contracts/file_matches_row.rs::oversize_is_checked_using_its_stamp
- Directory is not regular and missing file is an error → tests/contracts/file_matches_row.rs::directory_is_not_regular_and_missing_file_is_an_error
- Grep index ranks groups stably then assigns ids and counts kept hits → tests/contracts/grep_index.rs::zit_grep_index_ranks_groups_stably_then_assigns_ids_and_counts_kept_hits
- Grep index returns v8 pattern error before search → tests/contracts/grep_index.rs::grep_index_returns_v8_pattern_error_before_search
- Line only languages are exactly the fork set → tests/contracts/is_line_only_language.rs::line_only_languages_are_exactly_the_fork_set
- Empty index has no groups → tests/project_handle.rs::empty_index_has_no_groups
- A pre-epoch time recorded as zero takes the equal-stamp path only for a zero row → tests/contracts/file_matches_row.rs::pre_epoch_mtime_matches_the_indexers_zero_stamp
