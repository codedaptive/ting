//! `unresolved_reference_to_columns`: the fork's insert conventions for `unresolved_refs`.

use super::{unresolved_reference_to_columns, ColumnSource, SqlValue};
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

pub(super) fn bare_reference() -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "r".into(),
        reference_name: "lazy-import:./pages/Team".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 0,
        file_path: None,
        language: None,
        candidates: None,
        row_id: None,
        type_line: None,
        type_column: None,
    }
}

#[test]
fn writes_every_column_of_the_table() {
    let names: Vec<&str> = unresolved_reference_to_columns(&bare_reference())
        .expect("encodes")
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        names,
        [
            "from_node_id",
            "reference_name",
            "reference_kind",
            "line",
            "col",
            "candidates",
            "file_path",
            "language",
            "type_line",
            "type_col",
        ]
    );
}

#[test]
fn writes_optional_type_positions() {
    for (type_line, type_column, line, col) in [
        (Some(7), Some(4), SqlValue::Integer(7), SqlValue::Integer(4)),
        (None, None, SqlValue::Null, SqlValue::Null),
    ] {
        let columns = unresolved_reference_to_columns(&UnresolvedReference {
            type_line,
            type_column,
            ..bare_reference()
        }).unwrap();
        assert_eq!(columns.as_slice().column("type_line"), Some(&line));
        assert_eq!(columns.as_slice().column("type_col"), Some(&col));
    }
}

#[test]
fn a_missing_file_and_language_take_the_forks_defaults() {
    let columns = unresolved_reference_to_columns(&bare_reference()).expect("encodes");
    let row = columns.as_slice();
    assert_eq!(
        row.column("file_path"),
        Some(&SqlValue::Text(String::new()))
    );
    assert_eq!(
        row.column("language"),
        Some(&SqlValue::Text("unknown".into()))
    );
    assert_eq!(row.column("candidates"), Some(&SqlValue::Null));
}

#[test]
fn the_row_id_status_and_tail_are_left_to_the_database() {
    let reference = UnresolvedReference {
        row_id: Some(9),
        ..bare_reference()
    };
    let columns = unresolved_reference_to_columns(&reference).expect("encodes");
    for column in ["id", "status", "name_tail"] {
        assert_eq!(columns.as_slice().column(column), None, "{column}");
    }
}

#[test]
fn function_ref_and_candidates_are_written_as_text() {
    let reference = UnresolvedReference {
        reference_kind: ReferenceKind::FunctionRef,
        candidates: Some(vec!["a::b".into()]),
        ..bare_reference()
    };
    let columns = unresolved_reference_to_columns(&reference).expect("encodes");
    assert_eq!(
        columns.as_slice().column("reference_kind"),
        Some(&SqlValue::Text("function_ref".into()))
    );
    assert_eq!(
        columns.as_slice().column("candidates"),
        Some(&SqlValue::Text(r#"["a::b"]"#.into()))
    );
}
