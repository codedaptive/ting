// codechi:test rit

use persistence_kit::{ColumnType, SchemaOperation};

use super::reference_copy_ordinal_migration::reference_copy_ordinal_migration;

#[test]
fn zut_adds_the_nullable_copy_ordinal_then_runs_the_overlay_clear_from_version_eight_to_nine() {
    let migration = reference_copy_ordinal_migration();
    assert_eq!((migration.from_version, migration.to_version), (8, 9));
    let [SchemaOperation::AddColumn { table, column }, SchemaOperation::Custom { sqlite, postgresql }] =
        migration.operations.as_slice()
    else {
        panic!("AddColumn, Custom expected, found {:?}", migration.operations);
    };
    assert_eq!(table, "unresolved_refs");
    assert_eq!((column.name.as_str(), column.column_type, column.nullable), ("copy_ordinal", ColumnType::Int, true));
    assert!(sqlite.is_some());
    assert_eq!(postgresql.as_deref(), None);
}
