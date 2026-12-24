// codechi:test zut
use persistence_kit::ColumnType::{Int, Text};

use super::layer_search_totals_table::layer_search_totals_table;

#[test]
fn zut_layer_search_totals_columns_and_key() {
    let table = layer_search_totals_table();
    assert_eq!(table.name, "layer_search_totals");
    assert_eq!(table.primary_key, ["side"]);
    let columns: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.column_type, c.nullable))
        .collect();
    assert_eq!(
        columns,
        [
            ("side", Text, false),
            ("documents", Int, false),
            ("tokens", Int, false),
        ]
    );
}
