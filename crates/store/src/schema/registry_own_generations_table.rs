use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_own_generations_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_own_generations",
        vec![
            Col::text("folder"),
            Col::text("index_folder"),
            Col::int("generation"),
            Col::text("file"),
            Col::text("search_index_file"),
            Col::text("state"),
        ],
        vec!["folder".into(), "index_folder".into(), "generation".into()],
    )
}
