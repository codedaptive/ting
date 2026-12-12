use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

pub(super) fn unresolved_refs_table() -> TableDeclaration {
    let text_default =
        |name: &str, value: &str| Col::text(name).with_default(TypedValue::Text(value.into()));
    TableDeclaration::new(
        "unresolved_refs",
        vec![
            Col::int("id").nullable(),
            Col::text("from_node_id"),
            Col::text("reference_name"),
            Col::text("reference_kind"),
            Col::int("line"),
            Col::int("col"),
            Col::text("candidates").nullable(),
            text_default("file_path", ""),
            text_default("language", "unknown"),
            text_default("status", "pending"),
            text_default("name_tail", ""),
            Col::text("member_tail"),
            Col::int("module_parked").with_default(TypedValue::Int(0)),
            Col::int("copy_ordinal").nullable(),
            Col::int("type_line").nullable(),
            Col::int("type_col").nullable(),
        ],
        vec!["id".into()],
    )
}
