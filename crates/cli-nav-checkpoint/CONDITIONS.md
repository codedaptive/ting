# cli-nav-checkpoint

- Fresh sync still running is waited for up to the settle cap → tests/cases/checkpoint_cli_command_tests.rs::zit_fresh_sync_still_running_is_waited_for_up_to_the_settle_cap
- Parse error goes to stderr → tests/cases/checkpoint_command_tests.rs::parse_error_goes_to_stderr
- Help goes to stdout without index → tests/cases/checkpoint_command_tests.rs::help_goes_to_stdout_without_index
- checkpoint passes the request folder to the opener and reports its failure on stderr with status 1 → tests/project_handle.rs::unavailable_folder_reports_the_opener_error
- Checkpoint reports zero pending changes and the layer state in JSON: tests/cases/checkpoint_cli_command_tests.rs::zit_checkpoint_is_answered_from_the_index_root
- Checkpoint appends the same layer state to its text answer: tests/cases/checkpoint_cli_command_tests.rs::zit_checkpoint_is_answered_from_the_index_root
- A fresh project requires no sync: tests/cases/checkpoint_cli_command_tests.rs::zit_checkpoint_is_answered_from_the_index_root
- A fresh request without a builder returns the read-only diagnostic and status 1: tests/cases/checkpoint_cli_command_tests.rs::zit_checkpoint_is_answered_from_the_index_root
- Checkpoint gives exit 3, unknown pending count and fresh false before the first completed job: tests/cases/checkpoint_cli_command_tests.rs::an_unrecorded_job_reports_unknown_pending_and_incomplete_results
- Checkpoint identifies an incomplete index and zero writes before the first job: tests/cases/checkpoint_cli_command_tests.rs::an_unrecorded_job_reports_unknown_pending_and_incomplete_results
