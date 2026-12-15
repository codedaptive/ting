# cli-host-frontload

- Package name mention frontloads match and nudges other: tests/cases/plan_frontload_tests.rs::zut_package_name_mention_frontloads_match_and_nudges_other
- Workspace without indexed subprojects returns none: tests/cases/plan_frontload_tests.rs::zut_workspace_without_indexed_subprojects_returns_none
- Ancestor lookup stops after the fifth parent: tests/cases/plan_frontload_tests.rs::ancestor_lookup_stops_after_the_fifth_parent
- Tied candidates prefer shorter paths then scan order: tests/cases/plan_frontload_tests.rs::tied_candidates_prefer_shorter_paths_then_scan_order
- Path score beats name score even when path is longer: tests/cases/plan_frontload_tests.rs::zut_path_score_beats_name_score_even_when_path_is_longer
- Names must be whole words of at least three UTF-16 units: tests/cases/plan_frontload_tests.rs::names_must_be_whole_words_of_at_least_three_utf16_units
- Path and name matching are case insensitive: tests/cases/plan_frontload_tests.rs::zut_path_and_name_matching_are_case_insensitive
- Relative cwd is made absolute and normalized lexically: tests/cases/plan_frontload_tests.rs::zut_relative_cwd_is_made_absolute_and_normalized_lexically
- plan_frontload selects the current index: tests/cases/plan_frontload_tests.rs::the_index_is_found_from_its_root_and_a_nested_directory
- plan_frontload finds an indexed ancestor of a nested directory: tests/cases/plan_frontload_tests.rs::the_index_is_found_from_its_root_and_a_nested_directory
- plan_frontload selects a single indexed child without a prompt match: tests/cases/plan_frontload_tests.rs::workspace_selection_changes_with_the_number_of_indexes_and_the_prompt
- plan_frontload selects the named subproject and nudges the others: tests/cases/plan_frontload_tests.rs::workspace_selection_changes_with_the_number_of_indexes_and_the_prompt
- plan_frontload nudges all indexed children when no project matches: tests/cases/plan_frontload_tests.rs::workspace_selection_changes_with_the_number_of_indexes_and_the_prompt
- plan_frontload skips the subproject scan outside a workspace: tests/cases/plan_frontload_tests.rs::rit_non_workspace_dir_gives_nothing
