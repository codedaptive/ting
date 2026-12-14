# cli-index-status

- Status is answered from the index root → tests/cases/status_cli_command_tests.rs::zit_status_is_answered_from_the_index_root
- Status reads the index in the requests data folder → tests/cases/status_cli_command_tests.rs::zit_status_reads_the_index_in_the_requests_data_folder
- Help prints to stdout and succeeds → tests/cases/status_command_tests.rs::help_prints_to_stdout_and_succeeds
- Parse error prints to stderr and fails → tests/cases/status_command_tests.rs::parse_error_prints_to_stderr_and_fails
- status passes the request folder to the opener and reports its failure on stderr with status 1 → tests/project_handle.rs::unavailable_folder_reports_the_opener_error
