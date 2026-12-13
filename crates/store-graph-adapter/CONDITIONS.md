# SQLite bindings

The native facade uses the same declarations and [method contracts](../graph-api/CONDITIONS.md).
The two SQLite handles exercise error mapping through their graph implementations.

- graph_error preserves a read-only violation → ../store/tests/errors.rs::read_only_and_unbuilt_counts
- graph_error carries unreadable diagnostic text → ../store/tests/errors.rs::read_only_and_unbuilt_counts
- graph_error rejects direct writes to the protected pin → ../store/tests/errors.rs::reserved_and_stale_pin
- graph_error preserves row decoding failures → ../store/tests/errors.rs::diagnostic_categories
- graph_error preserves retryable lock failures → ../store/tests/errors.rs::diagnostic_categories
- graph_error carries other driver errors as diagnostic text → ../store/tests/errors.rs::diagnostic_categories
- graph_error preserves the stale layer path and missing pin → ../store/tests/errors.rs::reserved_and_stale_pin
