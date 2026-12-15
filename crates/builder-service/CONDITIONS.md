# Conditions

- failed or unavailable step → continue subsequent steps: tests/lifecycle/maintenance.rs::a_failed_or_not_available_step_does_not_stop_the_steps_after_it
- stop during wait → return error and release registrations: tests/lifecycle/maintenance.rs::stopping_while_a_window_waits_returns_an_error_and_releases_all_of_its_registrations
- overlapping windows → separate reports and no retained registrations: tests/lifecycle/maintenance.rs::two_concurrent_windows_each_get_their_own_report_and_leave_nothing_kept
- first init → report progress: tests/lifecycle/requests.rs::init_reports_progress_and_a_second_init_preserves_the_original_index
- second init → preserve index: tests/lifecycle/requests.rs::init_reports_progress_and_a_second_init_preserves_the_original_index
- maintenance → truncate owned indexes in order: tests/lifecycle/requests.rs::maintenance_truncates_owned_indexes_in_order_and_stop_releases_each_folder
- stop → release each folder: tests/lifecycle/requests.rs::maintenance_truncates_owned_indexes_in_order_and_stop_releases_each_folder
- numeric request id → reply: tests/lifecycle/requests.rs::serve_answers_numeric_ids_and_only_logs_unaddressed_input
- unaddressed input → log only: tests/lifecycle/requests.rs::serve_answers_numeric_ids_and_only_logs_unaddressed_input
- project excludes → same scope for cold build and queued sync: tests/lifecycle/watching.rs::cold_build_and_queued_path_sync_share_the_projects_excludes
