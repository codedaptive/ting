use persistence_kit::{ColumnDeclaration as Col, TableDeclaration, TypedValue};

use crate::row::ABSENT_COORDINATE;

pub(super) fn edge_overrides_table() -> TableDeclaration {
    let coordinate = |name: &str| Col::int(name).with_default(TypedValue::Int(ABSENT_COORDINATE));
    TableDeclaration::new(
        "edge_overrides",
        vec![
            Col::text("source"),
            Col::text("target"),
            Col::text("kind"),
            coordinate("line"),
            coordinate("col"),
            Col::int("synthesized").with_default(TypedValue::Int(0)),
        ],
        vec![
            "source".into(),
            "target".into(),
            "kind".into(),
            "line".into(),
            "col".into(),
        ],
    )
}
