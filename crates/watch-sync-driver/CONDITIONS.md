# Conditions

- edits during sync → one follow-up: tests/driver/delivery.rs::changes_received_during_a_sync_are_drained_into_one_follow_up
- named edits → stay pending until covered by a commit: tests/driver/delivery.rs::push_changes_keeps_named_paths_pending_until_the_covering_sync_commits
- up to 500 names → sync by name: tests/driver/delivery.rs::push_changes_uses_a_full_rescan_only_above_five_hundred_paths
- more than 500 names → rescan: tests/driver/delivery.rs::push_changes_uses_a_full_rescan_only_above_five_hundred_paths
- watch refused → fail startup: tests/driver/lifecycle.rs::a_refused_watch_is_a_refused_start
- start → no pending paths or unsolicited sync: tests/driver/lifecycle.rs::starts_watching_with_nothing_pending_and_no_sync
- stop twice → terminate safely: tests/driver/lifecycle.rs::stopping_twice_ends_the_driver_and_disables_rearm_even_after_contention
- stop after contention → disable rearm: tests/driver/lifecycle.rs::stopping_twice_ends_the_driver_and_disables_rearm_even_after_contention
- brief contention → quiet retries with the same paths: tests/driver/recovery.rs::brief_contention_is_quiet_and_retries_the_same_paths_until_commit
- failure or missing hold → report each attempt and refuse rearm: tests/driver/recovery.rs::failed_and_not_held_are_reported_per_attempt_and_cannot_rearm
- cooldown → check supplied clock before rearming: tests/driver/recovery.rs::rearm_clock_controls_the_lock_contention_cooldown
- rearm → request full catch-up: tests/driver/recovery.rs::rearms_with_a_full_catch_up_and_keeps_the_banner_until_it_commits
- pending recovery → retain banner until commit: tests/driver/recovery.rs::rearms_with_a_full_catch_up_and_keeps_the_banner_until_it_commits
