# Conditions

- Busy with any message → retry with the original diagnostic: tests/errors.rs::only_busy_is_retried
- Backend, unreadable or invalid row containing lock text → report failure: tests/errors.rs::only_busy_is_retried
- read-only, stale layer and reserved pin → report graph diagnostic: tests/errors.rs::only_busy_is_retried
- lock, failed and not held → message returns the original text: tests/errors.rs::all_modes_keep_their_diagnostic
