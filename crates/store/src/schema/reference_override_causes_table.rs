use persistence_kit::{ColumnDeclaration, TableDeclaration};

use super::reference_overrides_table::reference_overrides_table;

pub(super) fn reference_override_causes_table() -> TableDeclaration {
    let mut table = reference_overrides_table();
    table.name = "reference_override_causes".into();
    table.columns.push(ColumnDeclaration::text("cause"));
    table.primary_key.push("cause".into());
    table
}
