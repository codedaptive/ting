# tool-node-file

- Names up to eight dependents → tests/contracts/dependents_summary.rs::names_up_to_eight_dependents
- Each symbol is its name kind signature and line → tests/contracts/file_symbol_map.rs::each_symbol_is_its_name_kind_signature_and_line
- Test file markers apply to full and past end views → tests/contracts/numbered_file_text.rs::test_file_markers_apply_to_full_and_past_end_views
- The whole file has no range line and a window has one → tests/contracts/numbered_file_text.rs::the_whole_file_has_no_range_line_and_a_window_has_one
- Past end offsets keep javascript number spelling → tests/contracts/numbered_file_text.rs::past_end_offsets_keep_javascript_number_spelling
- The character budget cuts the read but never to nothing → tests/contracts/numbered_file_text.rs::the_character_budget_cuts_the_read_but_never_to_nothing
- Large suffix start is rounded as JS number → tests/contracts/resolve_indexed_file.rs::large_suffix_start_is_rounded_as_js_number
- Infinite suffix end saturates count → tests/contracts/resolve_indexed_file.rs::infinite_suffix_end_saturates_count
- Infinite suffix start is absent → tests/contracts/resolve_indexed_file.rs::infinite_suffix_start_is_absent
- A path resolves exactly by suffix or by substring ignoring case → tests/contracts/resolve_indexed_file.rs::a_path_resolves_exactly_by_suffix_or_by_substring_ignoring_case
- A line suffix is read off only when the literal spelling finds nothing → tests/contracts/resolve_indexed_file.rs::a_line_suffix_is_read_off_only_when_the_literal_spelling_finds_nothing
- Unindexed file is not stale → tests/project_handle.rs::unindexed_file_is_not_stale
