use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_graphs_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_graphs",
        vec![
            Col::int("graph_id"),
            Col::text("identity").nullable(),
            Col::text("repository"),
            Col::text("commit_id"),
            Col::text("parent").nullable(),
            Col::text("scope_digest"),
            Col::text("file"),
            Col::text("search_index_file"),
            Col::text("state"),
            Col::int("last_used_at").nullable(),
            Col::int("unreferenced_since").nullable(),
        ],
        vec!["graph_id".into()],
    )
}
