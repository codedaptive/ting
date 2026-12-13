# Store error mapping

The tests use the public From implementations in store-kit. The SQLite handles exercise the other
categories through [store](../store/CONDITIONS.md).

- GraphError::from keeps the bad row diagnosis in InvalidRow → tests/errors.rs::diagnostic_categories
- GraphError::from marks SQLite lock contention Busy and keeps the driver text → tests/errors.rs::diagnostic_categories
- GraphError::from keeps the original diagnostic for other failures in Backend → tests/errors.rs::diagnostic_categories
- StoreError::from preserves read-only refusal → tests/errors.rs::graph_base_failures_survive_store_operations
- StoreError::from preserves pin refusal → tests/errors.rs::graph_base_failures_survive_store_operations
- StoreError::from keeps the stale layer identity and both revisions → tests/errors.rs::graph_base_failures_survive_store_operations
- StoreError::from exposes the original graph error as the cause of diagnostic failures → tests/errors.rs::graph_base_failures_survive_store_operations
- StoreError::is_busy recognizes graph contention and rejects other graph errors → tests/errors.rs::graph_base_failures_survive_store_operations
- GraphError::from returns graph failures unchanged through a store operation → tests/errors.rs::graph_base_failures_survive_store_operations
