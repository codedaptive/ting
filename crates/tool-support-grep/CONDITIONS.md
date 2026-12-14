# tool-support-grep

- Accepts only canonical relative paths → tests/cases/is_canonical_indexed_path.rs::accepts_only_canonical_relative_paths
- Normalizes separators leading dots and trailing slashes → tests/cases/normalize_grep_prefix.rs::normalizes_separators_leading_dots_and_trailing_slashes
- Scope is segment aware and scope check precedes focus → tests/cases/search_index_text.rs::scope_is_segment_aware_and_scope_check_precedes_focus
- Invalid pattern is v8 error before the search and fixed is literal → tests/cases/search_index_text.rs::invalid_pattern_is_v8_error_before_the_search_and_fixed_is_literal
- Focus cap case and utf16 column apply to real search → tests/cases/search_index_text.rs::focus_cap_case_and_utf16_column_apply_to_real_search
- Scoped directory excludes a matching sibling with the same prefix → tests/cases/search_index_text.rs::scoped_directory_excludes_a_matching_sibling_with_the_same_prefix
- Scoped prefix also matches an indexed file at the exact path → tests/cases/search_index_text.rs::scoped_prefix_also_matches_an_indexed_file_at_the_exact_path
- Unreadable indexed file counts as truncated → tests/cases/search_index_text_unreadable.rs::unreadable_indexed_file_counts_as_truncated
- Missing and external symlinks count as truncated files → tests/cases/search_index_text_unreadable.rs::missing_and_external_symlinks_count_as_truncated_files
- Stage returns ranks for focused files even when none are readable → tests/cases/search_stage.rs::stage_returns_ranks_for_focused_files_even_when_none_are_readable
- Empty index searches no files → tests/project_handle.rs::empty_index_searches_no_files
