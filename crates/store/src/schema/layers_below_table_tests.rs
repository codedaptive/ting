// codechi:test zut
use persistence_kit::ColumnType::{Int, Text};

use super::layers_below_table::layers_below_table;

#[test]
fn zut_layers_below_columns_and_key() {
    let table = layers_below_table();
    assert_eq!(table.name, "layers_below");
    assert_eq!(table.primary_key, ["depth"]);
    let columns: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.column_type, c.nullable))
        .collect();
    assert_eq!(
        columns,
        [
            ("depth", Int, false),
            ("identity", Text, false),
            ("commit", Text, false),
            ("scope_digest", Text, false),
        ]
    );
}
