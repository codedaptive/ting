# Conditions

- successful git build → stamp HEAD: tests/cancel.rs::with_git_a_finished_build_stamps_head_and_a_cancelled_one_leaves_the_stamp_cleared
- cancelled build → keep incomplete mark and empty commit: tests/cancel.rs::with_git_a_finished_build_stamps_head_and_a_cancelled_one_leaves_the_stamp_cleared
- cancelled parse → report kernel cancellation: tests/cancel.rs::with_git_a_finished_build_stamps_head_and_a_cancelled_one_leaves_the_stamp_cleared
- write failure → return error: tests/cold.rs::a_store_write_that_fails_ends_the_build_with_its_error
- sidecar failure → warn without failing build: tests/cold.rs::sidecar_failure_leaves_an_unresolved_build_successful_with_its_references_pending
- resolution off → preserve pending references: tests/cold.rs::sidecar_failure_leaves_an_unresolved_build_successful_with_its_references_pending
- cold build → scan in discovery order: tests/cold.rs::the_cold_build_publishes_its_resolved_rows_in_one_search_rebuild
- successful resolution → publish one rebuild with stored nodes: tests/cold.rs::the_cold_build_publishes_its_resolved_rows_in_one_search_rebuild
- three silent budgets → record timeout: tests/timeout.rs::rit_a_file_silent_for_three_budgets_is_recorded_timed_out_and_its_late_result_dropped
- late result → discard nodes and continue other files: tests/timeout.rs::rit_a_file_silent_for_three_budgets_is_recorded_timed_out_and_its_late_result_dropped
