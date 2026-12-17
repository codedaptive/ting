// codechi:test zut
//! `node_row_id_migration`: its versions and its three operations, in order.

use persistence_kit::{ColumnType, SchemaOperation};

use super::node_row_id_migration::node_row_id_migration;

#[test]
fn zut_steps_from_version_six_to_seven() {
    let migration = node_row_id_migration();
    assert_eq!((migration.from_version, migration.to_version), (6, 7));
}

#[test]
fn zut_adds_the_column_fills_it_from_the_rowid_then_indexes_it_unique() {
    let migration = node_row_id_migration();
    let [SchemaOperation::AddColumn { table, column }, SchemaOperation::Custom { sqlite, postgresql }, SchemaOperation::AddIndex(index)] =
        migration.operations.as_slice()
    else {
        panic!("AddColumn, Custom, AddIndex expected, found {:?}", migration.operations);
    };
    assert_eq!(table, "nodes");
    assert_eq!((column.name.as_str(), column.column_type, column.nullable), ("row_id", ColumnType::Int, true));
    assert_eq!(sqlite.as_deref(), Some("UPDATE nodes SET row_id = rowid WHERE row_id IS NULL;"));
    assert_eq!(postgresql.as_deref(), None);
    assert_eq!(
        (index.name.as_str(), index.table.as_str(), index.columns.as_slice(), index.unique),
        ("idx_nodes_row_id", "nodes", ["row_id".to_string()].as_slice(), true)
    );
}
