// codechi:test zut
use persistence_kit::ColumnType::{Int, Text};

use super::own_generation_table::own_generation_table;

#[test]
fn zut_own_generation_columns_and_key() {
    let table = own_generation_table();
    assert_eq!(table.name, "own_generation");
    assert_eq!(table.primary_key, ["folder", "index_folder", "generation"]);
    let columns: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.column_type, c.nullable))
        .collect();
    assert_eq!(
        columns,
        [
            ("folder", Text, false),
            ("index_folder", Text, false),
            ("generation", Int, false),
            ("scope_digest", Text, false),
            ("outside_inputs_digest", Text, false),
            ("sparse_membership", Text, true),
        ]
    );
}
