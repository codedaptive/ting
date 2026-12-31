// codechi:test zut
use persistence_kit::ColumnType::{Int, Text};

use super::graph_identity_table::graph_identity_table;

#[test]
fn zut_graph_identity_columns_and_key() {
    let table = graph_identity_table();
    assert_eq!(table.name, "graph_identity");
    assert_eq!(table.primary_key, ["identity"]);
    let columns: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.name.as_str(), c.column_type, c.nullable))
        .collect();
    assert_eq!(
        columns,
        [
            ("identity", Text, false),
            ("store_format", Int, false),
            ("extraction_version", Int, false),
            ("repository", Text, false),
            ("commit", Text, false),
            ("scope_digest", Text, false),
            ("parent_identity", Text, true),
            ("outside_inputs_digest", Text, false),
        ]
    );
}
