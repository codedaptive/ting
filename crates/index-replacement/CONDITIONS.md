# Conditions

- two rewrites → old rows visible until batch commit: tests/batches.rs::batch_updates_are_atomic_and_exclude_rewritten_callers
- rewritten callers → drop old edges: tests/batches.rs::batch_updates_are_atomic_and_exclude_rewritten_callers
- successful replacement → return paths and count deleted nodes: tests/batches.rs::batch_updates_are_atomic_and_exclude_rewritten_callers
- cancellation before handoff → record failure and stop after first file: tests/batches.rs::cancelled_file_is_failed
- cancelled removal → no rows removed: tests/batches.rs::removal_obeys_cancellation
- uncancelled removal → delete rows and record paths: tests/batches.rs::removal_obeys_cancellation
- empty paths → no change: tests/batches.rs::removal_obeys_cancellation
