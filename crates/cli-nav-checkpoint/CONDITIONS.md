# cli-nav-checkpoint

- Checkpoint is answered from the index root → tests/cases/checkpoint_cli_command_tests.rs::zit_checkpoint_is_answered_from_the_index_root
- Fresh sync still running is waited for up to the settle cap → tests/cases/checkpoint_cli_command_tests.rs::zit_fresh_sync_still_running_is_waited_for_up_to_the_settle_cap
- Parse error goes to stderr → tests/cases/checkpoint_command_tests.rs::parse_error_goes_to_stderr
- Help goes to stdout without index → tests/cases/checkpoint_command_tests.rs::help_goes_to_stdout_without_index
- checkpoint passes the request folder to the opener and reports its failure on stderr with status 1 → tests/project_handle.rs::unavailable_folder_reports_the_opener_error
