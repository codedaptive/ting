use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn layer_search_totals_table() -> TableDeclaration {
    TableDeclaration::new(
        "layer_search_totals",
        vec![
            Col::text("side"),
            Col::int("documents"),
            Col::int("tokens"),
        ],
        vec!["side".into()],
    )
}
