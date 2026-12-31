// codechi:test zut
use persistence_kit::ColumnType::Text;

use super::layer_held_paths_table::layer_held_paths_table;

#[test]
fn zut_layer_held_paths_columns_and_key() {
    let table = layer_held_paths_table();
    assert_eq!(table.name, "layer_held_paths");
    assert_eq!(table.primary_key, ["path"]);
    let columns: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.column_type, c.nullable))
        .collect();
    assert_eq!(
        columns,
        [
            ("path", Text, false),
            ("blob_id", Text, true),
        ]
    );
}
