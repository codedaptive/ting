use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_own_layers_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_own_layers",
        vec![
            Col::text("folder"),
            Col::text("index_folder"),
            Col::int("next_generation"),
            Col::int("current_generation").nullable(),
            Col::int("last_used_at").nullable(),
            Col::int("unreferenced_since").nullable(),
        ],
        vec!["folder".into(), "index_folder".into()],
    )
}
