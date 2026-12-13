# File ranking and symbol lookup

- generated_paths_among skips empty input → ../store-handle/tests/index/operations.rs::reads_specific_to_one_database
- generated_paths_among returns only distinct indexed generated paths → ../store-handle/tests/index/operations.rs::reads_specific_to_one_database
- compute_dominant_file ignores tests and generated rows → ../store-handle/tests/index/explore.rs::dominant_file_excludes_generated_files_and_keeps_a_runner_up_below_the_floor
- dominant_file invalidates cached answers after a commit → ../store-handle/tests/index/explore.rs::dominant_file_excludes_generated_files_and_keeps_a_runner_up_below_the_floor
- nodes_by_name_substring preserves SQL ordering and wildcard filters across commits → ../store-handle/tests/index/explore.rs::substring_matches_sql_scan_ties_filters_and_wildcards_across_commits
- nodes_by_name_substring returns a query failure → ../store-handle/tests/index/explore.rs::explore_reads_propagate_database_errors_instead_of_empty_answers
- dominant_file returns a query failure → ../store-handle/tests/index/explore.rs::explore_reads_propagate_database_errors_instead_of_empty_answers
