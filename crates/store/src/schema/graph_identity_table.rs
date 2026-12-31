use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn graph_identity_table() -> TableDeclaration {
    TableDeclaration::new(
        "graph_identity",
        vec![
            Col::text("identity"),
            Col::int("store_format"),
            Col::int("extraction_version"),
            Col::text("repository"),
            Col::text("commit"),
            Col::text("scope_digest"),
            Col::text("parent_identity").nullable(),
            Col::text("outside_inputs_digest"),
        ],
        vec!["identity".into()],
    )
}
