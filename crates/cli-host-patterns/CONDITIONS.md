# cli-host-patterns

- Reads all options and long equals values: tests/cases/parse_grep_args_tests.rs::zut_reads_all_options_and_long_equals_values
- Only one pattern is accepted including after the separator: tests/cases/parse_grep_args_tests.rs::only_one_pattern_is_accepted_including_after_the_separator
- Invalid options and missing values name the flag: tests/cases/parse_grep_args_tests.rs::invalid_options_and_missing_values_name_the_flag
- Inline values are kept for paths and ignored for switches: tests/cases/parse_grep_args_tests.rs::inline_values_are_kept_for_paths_and_ignored_for_switches
- Help and option precedence: tests/cases/parse_grep_args_tests.rs::zut_help_and_option_precedence
- Write grep answer: tests/cases/write_grep_answer_tests.rs::zut_write_grep_answer
