use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn own_generation_table() -> TableDeclaration {
    TableDeclaration::new(
        "own_generation",
        vec![
            Col::text("folder"),
            Col::text("index_folder"),
            Col::int("generation"),
            Col::text("scope_digest"),
            Col::text("outside_inputs_digest"),
            Col::text("sparse_membership").nullable(),
        ],
        vec!["folder".into(), "index_folder".into(), "generation".into()],
    )
}
