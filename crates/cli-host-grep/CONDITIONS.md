# cli-host-grep

- Fixed search accepts regex metacharacters and dash patterns → tests/cases/grep_cli_command_tests.rs::fixed_search_accepts_regex_metacharacters_and_dash_patterns
- Zero hits are a text note or an empty JSON answer → tests/cases/grep_cli_command_tests.rs::zero_hits_are_a_text_note_or_an_empty_json_answer
- Json hits print formatted JSON and newline → tests/cases/grep_cli_command_tests.rs::rit_json_hits_print_formatted_json_and_newline
- Unknown scope is an error → tests/cases/grep_cli_command_tests.rs::rit_unknown_scope_is_an_error
- Command passes pattern and multiple options → tests/cases/grep_cli_command_tests.rs::rit_command_passes_pattern_and_multiple_options
- Missing pattern prints usage → tests/cases/grep_command_tests.rs::zit_missing_pattern_prints_usage
- grep passes the request folder to the opener and reports its failure on stderr with status 1 → tests/project_handle.rs::unavailable_folder_reports_the_opener_error
