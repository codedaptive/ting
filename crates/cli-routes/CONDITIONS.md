# Routes

## cwd_route
- Refactor and Xiu words route to their commands with their arguments → tests/cases/cwd_route_tests.rs::zut_xiu_words_route_to_their_commands_with_their_arguments

## help_route
- Help flags and bare help ask for the program help → tests/cases/help_route_tests.rs::zut_help_flags_and_bare_help_ask_for_the_program_help
- Help with a command asks for that commands help → tests/cases/help_route_tests.rs::zut_help_with_a_command_asks_for_that_commands_help
- Other words are not help words → tests/cases/help_route_tests.rs::zut_other_words_are_not_help_words

## prompt_hook_in
- No arguments and no directory end silently with 0 → tests/cases/prompt_hook_in_tests.rs::zut_no_arguments_and_no_directory_end_silently_with_0
- help still prints with 0 without a directory → tests/cases/prompt_hook_in_tests.rs::rit_help_still_prints_with_0_without_a_directory
- Usage errors are still reported when the working directory is missing → tests/cases/prompt_hook_in_tests.rs::usage_errors_are_still_reported_when_the_working_directory_is_missing

## run_cwd_command
- Unknown word returns none without output → tests/cases/run_cwd_command_tests.rs::zut_unknown_word_returns_none_without_output
- Version and its alias print the build stamp and the alias ignores extra arguments → tests/cases/run_cwd_command_tests.rs::version_and_its_alias_print_the_build_stamp_and_the_alias_ignores_extra_arguments

## run_project
- Help and bad options are resolved before state lookup → tests/cases/run_project_tests.rs::help_and_bad_options_are_resolved_before_state_lookup

## stdin_route
- Words that are not stdin commands have no route → tests/cases/stdin_route_tests.rs::zut_words_that_are_not_stdin_commands_have_no_route
- affected reaches the affected command → tests/cases/stdin_route_tests.rs::rit_affected_reaches_the_affected_command
- affected reads stdin under the flag → tests/cases/stdin_route_tests.rs::rit_affected_reads_stdin_under_the_flag
- parse check reaches the parse check command → tests/cases/stdin_route_tests.rs::rit_parse_check_reaches_the_parse_check_command

## write_program_help
- The help names the program and its commands → tests/cases/write_program_help_tests.rs::zut_the_help_names_the_program_and_its_commands
- A refused write answers one → tests/cases/write_program_help_tests.rs::zut_a_refused_write_answers_one
- run_install directs install help to stdout without touching services: tests/installation.rs::installation_help_selects_the_requested_command_without_side_effects
- run_install directs uninstall help to stdout without touching services: tests/installation.rs::installation_help_selects_the_requested_command_without_side_effects
