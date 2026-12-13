use crate::edge_overrides_table;
use crate::name_segment_vocab_table;
use crate::path_tombstones_table;
use crate::reference_overrides_table;
use persistence_kit::ColumnDeclaration as Col;
use persistence_kit::IndexDeclaration;
use persistence_kit::Migration;
use persistence_kit::SchemaOperation;

/// The indexes `store_indices` no longer declares. Of the seven `unresolved_refs` composites, six are led by
/// `status` and `idx_unresolved_file_status_id` by `file_path`; all seven held every row, pending and failed alike;
/// the partial indexes replace them. On `edges`, no read's plan uses
/// `idx_edges_source_kind`, since every lookup by `source` seeks the unique constraint's index, which leads with the
/// same column; nor `idx_edges_provenance`, since the reads' provenance terms (`IS NULL OR != 'heuristic'`) cannot
/// seek, and `idx_edges_kind` already serves the bare edge count's covering scan.
const DROPPED: [&str; 9] = [
    "idx_unresolved_status_id",
    "idx_unresolved_file_status_id",
    "idx_unresolved_status_tail",
    "idx_unresolved_status_kind_tail",
    "idx_unresolved_status_kind_name",
    "idx_unresolved_module_name",
    "idx_unresolved_module_member",
    "idx_edges_source_kind",
    "idx_edges_provenance",
];

/// Version 7 to 8, after `node_row_id_migration` (6 to 7): drops the nine indexes in `DROPPED`. The Kit runs
/// `DROP INDEX IF EXISTS`, and creates the declared indexes after the migration ladder, so on a version 7 file the
/// partial indexes `store_indices` declares appear after the drops, and on a fresh file the drops find nothing.
pub(super) fn index_layout_migration() -> Migration {
    Migration {
        from_version: 7,
        to_version: 8,
        operations: DROPPED.iter().map(|name| SchemaOperation::DropIndex { name: name.to_string() }).collect(),
    }
}

/// Version 6 to 7, after `search_terms_file_index_migration` (5 to 6): adds the nullable `nodes.row_id`, fills it
/// with each row's SQLite rowid, and indexes it unique. The EE Kit refuses to project a column the table
/// declaration does not name, so the catalog reads `row_id`, never `rowid`; `insert_nodes` keeps it equal to
/// the rowid on every later write. The index is made here, not in `store_indices`; the Kit creates declared
/// indices after it replays migrations, so `row_id` exists by then either way. The column
/// add finds the column present on a file the declared table created, and the fill touches only rows still NULL.
pub(super) fn node_row_id_migration() -> Migration {
    Migration {
        from_version: 6,
        to_version: 7,
        operations: vec![
            SchemaOperation::AddColumn { table: "nodes".into(), column: Col::int("row_id").nullable() },
            SchemaOperation::Custom {
                sqlite: Some("UPDATE nodes SET row_id = rowid WHERE row_id IS NULL;".into()),
                postgresql: None,
            },
            SchemaOperation::AddIndex(
                IndexDeclaration::new("idx_nodes_row_id", "nodes", vec!["row_id".into()]).unique(),
            ),
        ],
    }
}

/// Version 3 to 4: creates `path_tombstones`, `edge_overrides` and `reference_overrides`. The three are also
/// declared tables, and the Kit creates declared tables (`CREATE TABLE IF NOT EXISTS`) before it replays
/// migrations, so on a Kit open these creates find the tables present. The step names what version 4 adds and
/// records the version; existing rows are untouched.
pub(super) fn overlay_migration() -> Migration {
    Migration {
        from_version: 3,
        to_version: 4,
        operations: vec![
            SchemaOperation::CreateTable(path_tombstones_table()),
            SchemaOperation::CreateTable(edge_overrides_table()),
            SchemaOperation::CreateTable(reference_overrides_table()),
        ],
    }
}

/// Version 5 to 6: drops `idx_search_terms_file`. `delete_rows_of_file` deletes a file's `search_terms` rows by its
/// node ids, which the primary key `(node_id, term)` serves, so nothing reads an index on `file_path` alone. The Kit
/// runs `DROP INDEX IF EXISTS`, and `store_indices` does not declare the index, so on a fresh file the step finds
/// nothing to drop.
pub(super) fn search_terms_file_index_migration() -> Migration {
    Migration {
        from_version: 5,
        to_version: 6,
        operations: vec![SchemaOperation::DropIndex { name: "idx_search_terms_file".into() }],
    }
}

/// Version 4 to 5: creates `name_segment_vocab`. It is also a declared table, and the Kit creates declared tables
/// (`CREATE TABLE IF NOT EXISTS`) before it replays migrations, so on a Kit open this create finds the table
/// present. The step names what version 5 adds and records the version. It fills nothing, as the fork's migration 7
/// is DDL only: a migrated index starts with the table empty until node writes or
/// `Store::heal_segment_vocab_if_empty_before` fill it.
pub(super) fn segment_vocab_migration() -> Migration {
    Migration {
        from_version: 4,
        to_version: 5,
        operations: vec![SchemaOperation::CreateTable(name_segment_vocab_table())],
    }
}
