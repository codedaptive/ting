# Default discovery settings

- ChangesSinceIndexOptions::default uses CCTING_DIR for the scan folder → tests/index_folder.rs::default_scan_skips_the_environment_folder
- ChangesSinceIndexOptions::default starts with an eight-second timeout → tests/deadline.rs::changing_the_default_affects_only_future_probes_and_saturates
- set_default_measurement_timeout affects only later probes and saturates at the largest nanosecond count → tests/deadline.rs::changing_the_default_affects_only_future_probes_and_saturates
- changes_since_index returns unknown on zero or expired budgets → tests/deadline.rs::zero_and_expired_budgets_answer_unknown_instead_of_a_partial_count
- changes_since_index rejects a third root without blocking inline counting → tests/admission.rs::a_third_root_is_rejected_while_two_owners_can_still_count_inline
- count_changes_since_index and changes_since_index compare content and scope without writing → tests/counts.rs::inline_and_bounded_counts_follow_content_and_scope_without_updating_the_index
- count_changes_since_index uses the open connection when the worker cannot reopen the index → tests/counts.rs::inline_reads_the_open_connection_while_the_worker_reports_a_missing_index
- changes_since_index shares the original scan and clock with joiners → tests/overlap.rs::a_zero_budget_joiner_inherits_the_first_scan_and_never_samples_its_own_clock
- changes_since_index reports the same store error to all joiners → tests/measurements.rs::rit_shared_measurement_store_error_reaches_every_caller
- changes_since_index keeps newer pending work when older work settles → tests/measurements.rs::a_late_old_settlement_does_not_remove_a_new_pending_entry_for_the_same_root
- changes_since_index holds slots for timed-out workers until they exit → tests/slots/mod.rs::timed_out_workers_keep_the_two_slots_until_they_exit
- end_freshness_measurements releases both slots after stopping abandoned work → tests/slots/mod.rs::rit_ending_stops_an_abandoned_worker_and_frees_both_slots_for_later_work
- end_freshness_measurements returns unknown for admitted work and allows restart → tests/shutdown.rs::shutdown_settles_an_admitted_probe_as_unknown_and_allows_a_clean_restart
- changes_since_index counts exclusions as removals and skips unreadable files → tests/discovery.rs::rit_discovery_settings_decide_what_is_removed_and_an_unreadable_file_is_not_counted
- changes_since_index counts a tracked file lost after discovery as removed immediately → tests/discovery.rs::rit_discovered_file_gone_before_read_is_removed_on_the_first_count
- changes_since_index treats transport streams as removed if tracked and absent otherwise → tests/discovery.rs::rit_a_discovered_transport_stream_is_removed_when_tracked_and_absent_otherwise
