use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn layer_node_pairs_table() -> TableDeclaration {
    TableDeclaration::new(
        "layer_node_pairs",
        vec![Col::text("layer_node_id"), Col::text("base_node_id")],
        vec!["layer_node_id".into()],
    )
}
