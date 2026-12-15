# cli-index-status

- Status reads the index in the requests data folder → tests/cases/status_cli_command_tests.rs::zit_status_reads_the_index_in_the_requests_data_folder
- Help prints to stdout and succeeds → tests/cases/status_command_tests.rs::help_prints_to_stdout_and_succeeds
- Parse error prints to stderr and fails → tests/cases/status_command_tests.rs::parse_error_prints_to_stderr_and_fails
- status passes the request folder to the opener and reports its failure on stderr with status 1 → tests/project_handle.rs::unavailable_folder_reports_the_opener_error
- Status prints the project path, kind counts and final state line: tests/cases/status_cli_command_tests.rs::zit_status_is_answered_from_the_index_root
- JSON status emits one line with the project path, version, file count and index state: tests/cases/status_cli_command_tests.rs::zit_status_is_answered_from_the_index_root
- An unregistered project gives an error on stderr and status 1: tests/cases/status_cli_command_tests.rs::zit_status_is_answered_from_the_index_root
