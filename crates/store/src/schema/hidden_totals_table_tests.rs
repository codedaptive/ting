use persistence_kit::{ColumnType, SchemaOperation};

use super::hidden_totals_table::hidden_totals_table;
use super::store_schema;

#[test]
fn hidden_totals_key_and_columns_at_version_twelve() {
    let table = hidden_totals_table();
    assert_eq!(table.name, "hidden_totals");
    assert_eq!(table.primary_key, ["class", "name"]);
    assert_eq!(table.columns.len(), 3);
    for (column, (name, kind)) in table.columns.iter().zip([
        ("class", ColumnType::Text),
        ("name", ColumnType::Text),
        ("count", ColumnType::Int),
    ]) {
        assert_eq!(column.name, name);
        assert_eq!(column.column_type, kind);
    }
    let migration = store_schema().migrations.pop().unwrap();
    assert_eq!((migration.from_version, migration.to_version), (11, 12));
    assert!(matches!(&migration.operations[..], [SchemaOperation::CreateTable(t)] if t.name == "hidden_totals"));
}
