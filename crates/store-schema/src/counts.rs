//! `search_counts_migration`: the step from version 2 to 3, which flags an index whose BM25 counts are not built.

use persistence_kit::Migration;
use persistence_kit::SchemaOperation;

/// Set `search_counts_pending` only where `nodes` has rows, as `synthesis_inputs_migration` sets its flag.
const SQL: &str = "INSERT OR REPLACE INTO project_metadata (key, value, updated_at) SELECT 'search_counts_pending', '1', 0 WHERE EXISTS (SELECT 1 FROM nodes);";

/// Version 2 to 3. The count tables `search_lengths` and `search_terms` are declared, so the Kit creates them before
/// it runs migrations; this step only marks an index that already holds nodes, whose counts the count reads then
/// refuse until `Store::fill_search_counts` builds them and clears the flag. A fresh file replays this step with no
/// nodes and gets no flag from it; the writer open flags a new file itself.
pub(super) fn search_counts_migration() -> Migration {
    Migration {
        from_version: 2,
        to_version: 3,
        operations: vec![SchemaOperation::Custom { sqlite: Some(SQL.to_string()), postgresql: None }],
    }
}
