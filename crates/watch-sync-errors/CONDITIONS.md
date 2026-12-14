# Watch sync errors

- Backend lock messages are retryable → tests/errors.rs::sqlites_busy_and_locked_are_contention
- Constraint violations with lock text are failures → tests/errors.rs::the_lock_text_in_a_non_backend_error_is_a_failure
- Read-only and unrelated backend failures remain failures → tests/errors.rs::every_other_error_is_a_failure
- Table locks survive graph conversion → tests/errors.rs::graph_round_trip_preserves_lock_classification
- Explicit busy messages survive graph conversion → tests/errors.rs::graph_round_trip_preserves_lock_classification
- Ordinary locks and I/O errors retain their category → tests/errors.rs::graph_round_trip_preserves_lock_classification
- message preserves the text of each failure mode → tests/errors.rs::all_modes_keep_their_diagnostic
