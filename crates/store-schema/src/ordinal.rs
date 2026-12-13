//! `reference_copy_ordinal_migration`: the step from version 8 to 9, which adds `unresolved_refs.copy_ordinal` and
//! clears an overlay whose copies predate it.

use crate::BASE_CONTENT_REVISION_KEY;
use crate::LAYER_KIND_KEY;
use crate::LAYER_KIND_OVERLAY;
use crate::OVERLAY_TABLES;
use persistence_kit::ColumnDeclaration as Col;
use persistence_kit::Migration;
use persistence_kit::SchemaOperation;

/// Version 8 to 9, after `index_layout_migration` (7 to 8), in two operations the Kit runs in the one transaction that
/// records version 9:
/// - adds the nullable `unresolved_refs.copy_ordinal`; the add finds the column present on a file the declared table
///   created. A full index's rows keep NULL, which is right: an index holds no copies.
/// - on an overlay (its `LAYER_KIND_KEY` is `LAYER_KIND_OVERLAY`) that holds any `reference_overrides` row, deletes
///   every row of `OVERLAY_TABLES` and its pin (`BASE_CONTENT_REVISION_KEY`), as `LayeredStore::clear_overlay_removing`
///   does. Such an overlay may hold copies of base references (written by `copy_base_references` at version 8), which
///   would keep `copy_ordinal` NULL and read as the overlay's own rows while the override still hides their base rows,
///   so the merged view would change. Cleared and unpinned, it answers `StoreError::StaleLayer` until it is rebuilt
///   (server spec rule 11: the layer is brought up to date before it answers). An overlay with no override holds no
///   copy and only gains the column. A fresh file has no layer kind when the ladder runs, so nothing is deleted.
///
/// The clear is SQL in the step, not a later write, so a file cannot reach version 9 without it.
pub(super) fn reference_copy_ordinal_migration() -> Migration {
    Migration {
        from_version: 8,
        to_version: 9,
        operations: vec![
            SchemaOperation::AddColumn { table: "unresolved_refs".into(), column: Col::int("copy_ordinal").nullable() },
            SchemaOperation::Custom { sqlite: Some(clear_overlay_with_copies_sql()), postgresql: None },
        ],
    }
}

/// The clear, guarded by a one-row temporary table that holds a row only on an overlay with a reference override,
/// computed once before any delete removes what it tests.
fn clear_overlay_with_copies_sql() -> String {
    let guard = "EXISTS (SELECT 1 FROM temp.copy_ordinal_reset)";
    let mut sql = format!(
        "CREATE TEMP TABLE copy_ordinal_reset AS SELECT 1 AS hit WHERE EXISTS (SELECT 1 FROM project_metadata WHERE \
         key = '{LAYER_KIND_KEY}' AND value = '{LAYER_KIND_OVERLAY}') AND EXISTS (SELECT 1 FROM reference_overrides);\n"
    );
    for table in OVERLAY_TABLES {
        sql.push_str(&format!("DELETE FROM \"{table}\" WHERE {guard};\n"));
    }
    sql.push_str(&format!("DELETE FROM project_metadata WHERE key = '{BASE_CONTENT_REVISION_KEY}' AND {guard};\n"));
    sql.push_str("DROP TABLE temp.copy_ordinal_reset;");
    sql
}
