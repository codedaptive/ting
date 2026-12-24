use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

pub(super) fn nodes_table() -> TableDeclaration {
    let flag = |name: &str| Col::int(name).with_default(TypedValue::Int(0));
    TableDeclaration::new(
        "nodes",
        vec![
            Col::text("id"),
            Col::text("kind"),
            Col::text("name"),
            Col::text("name_lower"),
            Col::text("qualified_name"),
            Col::text("file_path"),
            Col::text("language"),
            Col::int("start_line"),
            Col::int("end_line"),
            Col::int("start_column"),
            Col::int("end_column"),
            Col::text("docstring").nullable(),
            Col::text("signature").nullable(),
            Col::text("visibility").nullable(),
            flag("is_exported"),
            flag("is_async"),
            flag("is_static"),
            flag("is_abstract"),
            Col::text("decorators").nullable(),
            Col::text("type_parameters").nullable(),
            Col::text("return_type").nullable(),
            Col::int("updated_at"),
            Col::int("row_id").nullable(),
        ],
        vec!["id".into()],
    )
}
