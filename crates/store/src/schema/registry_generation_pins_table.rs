use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

pub(super) fn registry_generation_pins_table() -> TableDeclaration {
    TableDeclaration::new(
        "registry_generation_pins",
        vec![
            Col::text("folder"),
            Col::text("index_folder"),
            Col::int("generation"),
            Col::int("depth"),
            Col::text("identity"),
        ],
        vec!["folder".into(), "index_folder".into(), "generation".into(), "depth".into()],
    )
}
