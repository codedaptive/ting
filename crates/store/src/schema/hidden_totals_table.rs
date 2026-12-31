use persistence_kit::{ColumnDeclaration, TableDeclaration};

pub(super) fn hidden_totals_table() -> TableDeclaration {
    TableDeclaration::new(
        "hidden_totals",
        vec![
            ColumnDeclaration::text("class"),
            ColumnDeclaration::text("name"),
            ColumnDeclaration::int("count"),
        ],
        vec!["class".into(), "name".into()],
    )
}
