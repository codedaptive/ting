# Index measurements

The [IndexChanges contract](../source-index-api/CONDITIONS.md) runs against the store reader in tests/contract.rs::index_changes.

- changes_since_index on matching files → zero: tests/counts.rs::inline_and_bounded_counts_follow_content_and_scope_without_updating_the_index
- count_changes_since_index detects additions: tests/counts.rs::inline_and_bounded_counts_follow_content_and_scope_without_updating_the_index
- matching timestamp with new content → modified: tests/counts.rs::inline_and_bounded_counts_follow_content_and_scope_without_updating_the_index
- deleted and excluded files → removed: tests/counts.rs::inline_and_bounded_counts_follow_content_and_scope_without_updating_the_index
- inline and bounded counts agree: tests/counts.rs::inline_and_bounded_counts_follow_content_and_scope_without_updating_the_index
- reads leave index revision and hashes unchanged: tests/counts.rs::inline_and_bounded_counts_follow_content_and_scope_without_updating_the_index
- inline read survives removal of database path: tests/counts.rs::inline_reads_the_open_connection_while_the_worker_reports_a_missing_index
- worker reports missing index without recreating it: tests/counts.rs::inline_reads_the_open_connection_while_the_worker_reports_a_missing_index
- discovery settings control removals: tests/discovery.rs::rit_discovery_settings_decide_what_is_removed_and_an_unreadable_file_is_not_counted
- unreadable content is skipped: tests/discovery.rs::rit_discovery_settings_decide_what_is_removed_and_an_unreadable_file_is_not_counted
- tracked path lost between scan and read → removed: tests/discovery.rs::rit_discovered_file_gone_before_read_is_removed_on_the_first_count
- tracked binary → removed: tests/discovery.rs::rit_a_discovered_transport_stream_is_removed_when_tracked_and_absent_otherwise
- untracked binary → absent: tests/discovery.rs::rit_a_discovered_transport_stream_is_removed_when_tracked_and_absent_otherwise
- default options start at eight seconds: tests/deadline.rs::changing_the_default_affects_only_future_probes_and_saturates
- set_default_measurement_timeout affects future probes only: tests/deadline.rs::changing_the_default_affects_only_future_probes_and_saturates
- oversized budget saturates: tests/deadline.rs::changing_the_default_affects_only_future_probes_and_saturates
- zero budget → unknown after one clock sample: tests/deadline.rs::zero_and_expired_budgets_answer_unknown_instead_of_a_partial_count
- elapsed budget → unknown without partial counts: tests/deadline.rs::zero_and_expired_budgets_answer_unknown_instead_of_a_partial_count
- third concurrent root → unknown: tests/admission.rs::a_third_root_is_rejected_while_two_owners_can_still_count_inline
- inline counting remains available: tests/admission.rs::a_third_root_is_rejected_while_two_owners_can_still_count_inline
- joining call uses first scan: tests/overlap.rs::a_zero_budget_joiner_inherits_the_first_scan_and_never_samples_its_own_clock
- join ignores its own clock and budget: tests/overlap.rs::a_zero_budget_joiner_inherits_the_first_scan_and_never_samples_its_own_clock
- waiters counts both callers: tests/measurements.rs::rit_shared_measurement_store_error_reaches_every_caller
- one reader receives original error: tests/measurements.rs::rit_shared_measurement_store_error_reaches_every_caller
- sharer receives pinned path and cause: tests/measurements.rs::rit_shared_measurement_store_error_reaches_every_caller
- changes_since_index_with_phases observes cancellation: tests/measurements.rs::a_late_old_settlement_does_not_remove_a_new_pending_entry_for_the_same_root
- late settlement preserves new owner: tests/measurements.rs::a_late_old_settlement_does_not_remove_a_new_pending_entry_for_the_same_root
- unfinished includes timed-out live workers: tests/slots/mod.rs::timed_out_workers_keep_the_two_slots_until_they_exit
- slots return only after exit: tests/slots/mod.rs::timed_out_workers_keep_the_two_slots_until_they_exit
- MeasurementStop::requested reaches all workers before joining: tests/slots/mod.rs::rit_ending_stops_an_abandoned_worker_and_frees_both_slots_for_later_work
- end_freshness_measurements joins abandoned work and releases slots: tests/slots/mod.rs::rit_ending_stops_an_abandoned_worker_and_frees_both_slots_for_later_work
- shutdown settles pending read as unknown: tests/shutdown.rs::shutdown_settles_an_admitted_probe_as_unknown_and_allows_a_clean_restart
- subsequent read starts cleanly: tests/shutdown.rs::shutdown_settles_an_admitted_probe_as_unknown_and_allows_a_clean_restart
