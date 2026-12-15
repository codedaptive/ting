# Conditions

- failed run without indexed files → replace log only on hard errors: tests/errors.rs::a_failed_run_without_indexed_files_only_replaces_the_log_for_hard_errors
- hard errors → group in discovery order: tests/errors.rs::groups_hard_errors_in_discovery_order_and_drops_stale_logs_on_clean_runs
- clean run → remove stale log: tests/errors.rs::groups_hard_errors_in_discovery_order_and_drops_stale_logs_on_clean_runs
