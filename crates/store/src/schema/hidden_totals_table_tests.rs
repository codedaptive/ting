// codechi:test zut
use persistence_kit::ColumnType;

use super::hidden_totals_table::hidden_totals_table;

#[test]
fn hidden_totals_key_and_columns() {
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
}
