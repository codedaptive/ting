// codechi:test zut
use persistence_kit::ColumnType::{Int, Text};

use super::edge_override_causes_table::edge_override_causes_table;

#[test]
fn zut_edge_override_causes_columns_and_key() {
    let table = edge_override_causes_table();
    assert_eq!(table.name, "edge_override_causes");
    assert_eq!(table.primary_key, ["source", "target", "kind", "line", "col", "cause"]);
    let columns: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.column_type, c.nullable))
        .collect();
    assert_eq!(
        columns,
        [
            ("source", Text, false),
            ("target", Text, false),
            ("kind", Text, false),
            ("line", Int, false),
            ("col", Int, false),
            ("cause", Text, false),
        ]
    );
}
