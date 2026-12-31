use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_leases_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_leases",
        vec![
            Col::int("view_id"),
            Col::int("ordinal"),
            Col::int("pid"),
            Col::int("started_at"),
            Col::text("graph_identity").nullable(),
            Col::text("folder").nullable(),
            Col::text("index_folder").nullable(),
            Col::int("generation").nullable(),
        ],
        vec!["view_id".into(), "ordinal".into()],
    )
}
