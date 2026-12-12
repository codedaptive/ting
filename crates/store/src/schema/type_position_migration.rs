use persistence_kit::{ColumnDeclaration as Col, Migration, SchemaOperation};

pub(super) fn type_position_migration() -> Migration {
    Migration {
        from_version: 9,
        to_version: 10,
        operations: ["type_line", "type_col"]
            .into_iter()
            .map(|name| SchemaOperation::AddColumn {
                table: "unresolved_refs".into(),
                column: Col::int(name).nullable(),
            })
            .collect(),
    }
}
