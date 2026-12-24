use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_counters_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_counters",
        vec![
            Col::text("counter"),
            Col::int("next_id"),
        ],
        vec!["counter".into()],
    )
}
