use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_job_graphs_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_job_graphs",
        vec![Col::int("job_id"), Col::int("graph_id")],
        vec!["job_id".into(), "graph_id".into()],
    )
}
