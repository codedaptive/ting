use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn layers_below_table() -> TableDeclaration {
    TableDeclaration::new(
        "layers_below",
        vec![
            Col::int("depth"),
            Col::text("identity"),
            Col::text("commit"),
            Col::text("scope_digest"),
        ],
        vec!["depth".into()],
    )
}
