use persistence_kit::{ColumnDeclaration, TableDeclaration};

use super::edge_overrides_table::edge_overrides_table;

pub(super) fn edge_override_causes_table() -> TableDeclaration {
    let mut table = edge_overrides_table();
    table.name = "edge_override_causes".into();
    table.columns.retain(|column| table.primary_key.contains(&column.name));
    table.columns.push(ColumnDeclaration::text("cause"));
    table.primary_key.push("cause".into());
    table
}
