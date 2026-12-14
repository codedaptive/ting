# Conditions

- dead owner → reclaim lease after three seconds without a heartbeat: tests/recovery.rs::a_dead_builders_lease_is_taken_once_its_heartbeat_is_older_than_the_3_s_ttl
- failed retry claim → keep written retry and retire failed job: tests/recovery.rs::a_written_retry_survives_a_failed_claim_and_retires_the_failed_job
- persisted rows → claim in stamp order: tests/recovery.rs::claims_rows_in_stamp_order_coalescing_syncs_and_finishing_unreadable_rows
- duplicate syncs → coalesce: tests/recovery.rs::claims_rows_in_stamp_order_coalescing_syncs_and_finishing_unreadable_rows
- unreadable row → finish: tests/recovery.rs::claims_rows_in_stamp_order_coalescing_syncs_and_finishing_unreadable_rows
- failed initial claim → recover job on lease: tests/recovery.rs::lease_claims_a_written_job_after_its_initial_claim_failed
- contended catch-up → back off while ready jobs proceed: tests/scheduling.rs::a_contended_catch_up_backs_off_without_blocking_ready_jobs
- closing → stop intake and retries: tests/scheduling.rs::closing_stops_intake_and_retries_but_preserves_waiting_work_for_the_next_owner
- waiting work → keep for next owner: tests/scheduling.rs::closing_stops_intake_and_retries_but_preserves_waiting_work_for_the_next_owner
- waiting full syncs → merge only for matching root and folder: tests/scheduling.rs::only_waiting_full_syncs_of_the_same_root_and_folder_coalesce
- same priority → FIFO: tests/scheduling.rs::ready_work_is_fifo_within_priority_and_does_not_preempt
- higher priority → never preempt running work: tests/scheduling.rs::ready_work_is_fifo_within_priority_and_does_not_preempt
- reopen → reclaim running and waiting jobs: tests/scheduling.rs::reopening_reclaims_running_and_waiting_work_but_never_replays_done_rows
- completed jobs → skip replay: tests/scheduling.rs::reopening_reclaims_running_and_waiting_work_but_never_replays_done_rows
