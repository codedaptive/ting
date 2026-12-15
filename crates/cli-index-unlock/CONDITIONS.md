# cli-index-unlock

- Help precedes other options and never resolves: tests/cases/run_unlock_tests.rs::zut_help_precedes_other_options_and_never_resolves
- Invalid unlock arguments fail before path resolution: tests/cases/run_unlock_tests.rs::invalid_unlock_arguments_fail_before_path_resolution
- Marker passes help as path and resolve receives cwd: tests/cases/run_unlock_tests.rs::zut_marker_passes_help_as_path_and_resolve_receives_cwd
- Uninitialized reports error but succeeds without repair: tests/cases/run_unlock_tests.rs::zut_uninitialized_reports_error_but_succeeds_without_repair
- Held and contended report their messages: tests/cases/run_unlock_tests.rs::zut_held_and_contended_report_their_messages
- Repair error is reported: tests/cases/run_unlock_tests.rs::zut_repair_error_is_reported
- Either stream failing turns an otherwise successful unlock into failure: tests/cases/run_unlock_tests.rs::either_stream_failing_turns_an_otherwise_successful_unlock_into_failure
