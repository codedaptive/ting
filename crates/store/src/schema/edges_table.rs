use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

use crate::row::ABSENT_COORDINATE;

pub(super) fn edges_table() -> TableDeclaration {
    let coordinate = |name: &str| Col::int(name).with_default(TypedValue::Int(ABSENT_COORDINATE));
    TableDeclaration::new(
        "edges",
        vec![
            Col::int("id").nullable(),
            Col::text("source"),
            Col::text("target"),
            Col::text("kind"),
            Col::text("metadata").nullable(),
            coordinate("line"),
            coordinate("col"),
            Col::text("provenance").nullable(),
            Col::text("ref_name").nullable(),
            Col::text("ref_name_tail").nullable(),
            Col::text("ref_member_tail").nullable(),
        ],
        vec!["id".into()],
    )
    .with_unique_constraints(vec![vec![
        "source".into(),
        "target".into(),
        "kind".into(),
        "line".into(),
        "col".into(),
    ]])
}
