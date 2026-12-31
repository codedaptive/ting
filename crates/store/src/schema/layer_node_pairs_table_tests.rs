// codechi:test zut
use persistence_kit::ColumnType::Text;

use super::layer_node_pairs_table::layer_node_pairs_table;

#[test]
fn zut_layer_node_pairs_columns_and_key() {
    let table = layer_node_pairs_table();
    assert_eq!(table.name, "layer_node_pairs");
    assert_eq!(table.primary_key, ["layer_node_id"]);
    let columns: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.column_type, c.nullable))
        .collect();
    assert_eq!(
        columns,
        [
            ("layer_node_id", Text, false),
            ("base_node_id", Text, false),
        ]
    );
}
