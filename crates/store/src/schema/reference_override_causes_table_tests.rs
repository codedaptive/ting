// codechi:test zut
use persistence_kit::ColumnType::{Int, Text};

use super::reference_override_causes_table::reference_override_causes_table;

#[test]
fn zut_reference_override_causes_columns_and_key() {
    let table = reference_override_causes_table();
    assert_eq!(table.name, "reference_override_causes");
    assert_eq!(table.primary_key, ["from_node_id", "reference_name", "reference_kind", "line", "col", "cause"]);
    let columns: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.column_type, c.nullable))
        .collect();
    assert_eq!(
        columns,
        [
            ("from_node_id", Text, false),
            ("reference_name", Text, false),
            ("reference_kind", Text, false),
            ("line", Int, false),
            ("col", Int, false),
            ("cause", Text, false),
        ]
    );
}
