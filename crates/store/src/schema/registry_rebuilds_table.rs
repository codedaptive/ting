use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_rebuilds_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_rebuilds",
        vec![Col::int("rebuilt_at")],
        vec!["rebuilt_at".into()],
    )
}
