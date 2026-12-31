use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_graph_branches_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_graph_branches",
        vec![
            Col::int("graph_id"),
            Col::text("branch"),
        ],
        vec!["graph_id".into(), "branch".into()],
    )
}
