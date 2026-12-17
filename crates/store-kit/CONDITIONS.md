# Store connections and errors

The public error conversions are checked in [store-graph-adapter](../store-graph-adapter/CONDITIONS.md)
and the SQLite reader and pin cases in [store](../store/CONDITIONS.md).

- kit_storage opens a new UTF-8 path → tests/connection.rs::key_refusal_needs_a_readable_nonempty_file
- kit_storage sets a 256 MiB SQLite page cache → tests/connection.rs::key_refusal_needs_a_readable_nonempty_file
- kit_storage rejects non-UTF-8 paths on Unix before opening → tests/connection.rs::invalid_paths_fail_before_opening
- kit_storage preserves a corrupt database error → ../store-connection/tests/access.rs::zit_a_store_with_a_corrupt_first_page_is_unreadable
- kit_error keeps ordinary driver errors → tests/connection.rs::driver_categories
- kit_error turns disk I/O errors on WSL Windows drives under the default index directory into WSL guidance → tests/connection.rs::driver_categories
- kit_error keeps disk I/O errors outside the shared directory → tests/connection.rs::driver_categories
- is_wsl_windows_drive excludes local paths → tests/connection.rs::driver_categories
- is_wsl_windows_drive recognizes a drive mount only under WSL → tests/connection.rs::driver_categories
- WslSharedIndexError::fmt gives the failing directory, reason and separate-index setting → tests/connection.rs::driver_categories
- StoreError::is_busy accepts a prefixed lock failure and excludes other driver failures → tests/connection.rs::driver_categories
- StoreError::is_not_a_database accepts a prefixed database rejection → tests/connection.rs::driver_categories
- StoreError::is_not_a_database excludes lock and read-only failures → tests/connection.rs::driver_categories
- kit_refused_foreign_file excludes missing files and directories → tests/connection.rs::key_refusal_needs_a_readable_nonempty_file
- kit_refused_foreign_file excludes empty files → tests/connection.rs::key_refusal_needs_a_readable_nonempty_file
- kit_refused_foreign_file recognizes both key messages on nonempty readable files → tests/connection.rs::key_refusal_needs_a_readable_nonempty_file
- kit_refused_foreign_file ignores unrelated failures → tests/connection.rs::key_refusal_needs_a_readable_nonempty_file

## Conversions into graph-api's GraphError (moved from store-graph-adapter)

The tests use the public From implementations in store-kit. The SQLite handles exercise the other
categories through [store](../store/CONDITIONS.md).

- GraphError::from keeps the bad row diagnosis in InvalidRow → tests/graph_errors.rs::diagnostic_categories
- GraphError::from marks SQLite lock contention Busy and keeps the driver text → tests/graph_errors.rs::diagnostic_categories
- GraphError::from keeps the original diagnostic for other failures in Backend → tests/graph_errors.rs::diagnostic_categories
- StoreError::from preserves read-only refusal → tests/graph_errors.rs::graph_base_failures_survive_store_operations
- StoreError::from preserves pin refusal → tests/graph_errors.rs::graph_base_failures_survive_store_operations
- StoreError::from keeps the stale layer identity and both revisions → tests/graph_errors.rs::graph_base_failures_survive_store_operations
- StoreError::from exposes the original graph error as the cause of diagnostic failures → tests/graph_errors.rs::graph_base_failures_survive_store_operations
- StoreError::is_busy recognizes graph contention and rejects other graph errors → tests/graph_errors.rs::graph_base_failures_survive_store_operations
- GraphError::from returns graph failures unchanged through a store operation → tests/graph_errors.rs::graph_base_failures_survive_store_operations
- is_lock_contention recognizes table locks and converts them to Busy → tests/graph_errors.rs::sync_contention_requires_a_backend_lock
- Explicit busy text becomes Busy → tests/graph_errors.rs::sync_contention_requires_a_backend_lock
- Ordinary locks retain their retry policy → tests/graph_errors.rs::sync_contention_requires_a_backend_lock
- Unrelated backend failures stay Backend → tests/graph_errors.rs::sync_contention_requires_a_backend_lock
- Constraint text cannot mark a sync busy → tests/graph_errors.rs::sync_contention_requires_a_backend_lock

- Structured store and graph failures have identical diagnostics → tests/graph_errors.rs::graph_base_failures_survive_store_operations
