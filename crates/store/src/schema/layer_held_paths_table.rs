use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn layer_held_paths_table() -> TableDeclaration {
    TableDeclaration::new(
        "layer_held_paths",
        vec![Col::text("path"), Col::text("blob_id").nullable()],
        vec!["path".into()],
    )
}
