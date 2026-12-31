// codechi:test zit
//! `catalog_node_from_row`: the projected catalog columns, and unknown enum text.

use super::{catalog_node_from_row, RowError, SqlValue};
use ::shared::Language;
use ::shared::NodeKind;
use crate::CatalogNode;

fn row(kind: &str) -> Vec<(&'static str, SqlValue)> {
    vec![
        ("row_id", SqlValue::Integer(7)),
        ("id", SqlValue::Text("n1".into())),
        ("name", SqlValue::Text("alpha".into())),
        ("qualified_name", SqlValue::Text("a.ts::alpha".into())),
        ("kind", SqlValue::Text(kind.into())),
        ("language", SqlValue::Text("typescript".into())),
        ("file_path", SqlValue::Text("a.ts".into())),
    ]
}

#[test]
fn reads_the_projected_columns_and_the_row_id() {
    assert_eq!(
        catalog_node_from_row(row("function").as_slice()),
        Ok(CatalogNode {
            row_id: 7,
            id: "n1".into(),
            name: "alpha".into(),
            qualified_name: "a.ts::alpha".into(),
            kind: NodeKind::Function,
            language: Language::Typescript,
            file_path: "a.ts".into(),
        })
    );
}

#[test]
fn an_unknown_kind_is_an_error() {
    assert_eq!(
        catalog_node_from_row(row("gadget").as_slice()),
        Err(RowError::UnknownValue {
            column: "kind",
            value: "gadget".into()
        })
    );
}

#[test]
fn a_missing_row_id_is_an_error() {
    let mut columns = row("function");
    columns.remove(0);
    assert_eq!(
        catalog_node_from_row(columns.as_slice()),
        Err(RowError::MissingColumn { column: "row_id" })
    );
}
