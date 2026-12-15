# Conditions

- completed retry at deadline → prefer result: tests/ownership.rs::a_finished_retry_wins_over_the_deadline_and_the_last_waiter_releases_both_ids
- last waiter → retire both job ids: tests/ownership.rs::a_finished_retry_wins_over_the_deadline_and_the_last_waiter_releases_both_ids
- recovered build → mark only its folder busy: tests/ownership.rs::recovered_builds_are_busy_only_in_the_folder_the_job_named
- release during job → wait for job: tests/ownership.rs::rit_a_release_waits_out_the_job_running_on_the_root_and_then_frees_writer_pid_and_hold
- job complete → release writer, pid and hold: tests/ownership.rs::rit_a_release_waits_out_the_job_running_on_the_root_and_then_frees_writer_pid_and_hold
- stale job → reject write to replacement hold: tests/ownership.rs::stale_jobs_cannot_write_to_a_new_hold_or_to_one_being_released
- releasing hold → reject write: tests/ownership.rs::stale_jobs_cannot_write_to_a_new_hold_or_to_one_being_released
