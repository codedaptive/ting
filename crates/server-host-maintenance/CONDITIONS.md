# server-host-maintenance

- Report steps are recorded and restart waits a day from finish → tests/contracts/records.rs::report_steps_are_recorded_and_restart_waits_a_day_from_finish
- Builder error is recorded without steps and counts as run → tests/contracts/records.rs::builder_error_is_recorded_without_steps_and_counts_as_run
- Failed record write still advances finish in memory → tests/contracts/records.rs::failed_record_write_still_advances_finish_in_memory
- Unavailable builder records nothing and retries no sooner than quiet → tests/contracts/records.rs::unavailable_builder_records_nothing_and_retries_no_sooner_than_quiet
- Retains only the latest thirty complete records → tests/contracts/retention.rs::retains_only_the_latest_thirty_complete_records
- Stop during blocked builder returns promptly and discards result → tests/contracts/stop.rs::stop_during_blocked_builder_returns_promptly_and_discards_result
- Recent touch defers due work until thirty minutes after touch → tests/contracts/window.rs::recent_touch_defers_due_work_until_thirty_minutes_after_touch
- Activity cannot defer maintenance past a day after it is due → tests/contracts/window.rs::activity_cannot_defer_maintenance_past_a_day_after_it_is_due
