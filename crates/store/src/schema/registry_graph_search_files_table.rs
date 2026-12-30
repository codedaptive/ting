use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_graph_search_files_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_graph_search_files",
        vec![
            Col::int("graph_id"),
            Col::int("generation"),
            Col::text("file"),
            Col::int("current"),
        ],
        vec!["graph_id".into(), "generation".into()],
    )
}
