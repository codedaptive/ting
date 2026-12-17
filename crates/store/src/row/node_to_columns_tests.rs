// codechi:test rit
//! `node_to_columns`: the fork's insert conventions for `nodes`.

use super::{node_to_columns, ColumnSource, SqlValue};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Visibility;

pub(super) fn bare_node() -> Node {
    Node {
        id: "a".into(),
        kind: NodeKind::Function,
        name: "alpha".into(),
        qualified_name: "src/a.ts::alpha".into(),
        file_path: "src/a.ts".into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 3,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1_700_000_000_000,
    }
}

#[test]
fn writes_every_column_of_the_table() {
    let names: Vec<&str> = node_to_columns(&bare_node())
        .expect("encodes")
        .iter()
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(
        names,
        [
            "id",
            "kind",
            "name",
            "qualified_name",
            "file_path",
            "language",
            "start_line",
            "end_line",
            "start_column",
            "end_column",
            "docstring",
            "signature",
            "visibility",
            "is_exported",
            "is_async",
            "is_static",
            "is_abstract",
            "decorators",
            "type_parameters",
            "return_type",
            "updated_at",
        ]
    );
}

#[test]
fn unset_optionals_are_null_and_unset_flags_are_zero() {
    let columns = node_to_columns(&bare_node()).expect("encodes");
    let row = columns.as_slice();
    for column in [
        "docstring",
        "signature",
        "visibility",
        "decorators",
        "type_parameters",
        "return_type",
    ] {
        assert_eq!(row.column(column), Some(&SqlValue::Null), "{column}");
    }
    for column in ["is_exported", "is_async", "is_static", "is_abstract"] {
        assert_eq!(row.column(column), Some(&SqlValue::Integer(0)), "{column}");
    }
    assert_eq!(row.column("kind"), Some(&SqlValue::Text("function".into())));
    assert_eq!(
        row.column("language"),
        Some(&SqlValue::Text("typescript".into()))
    );
    assert_eq!(
        row.column("updated_at"),
        Some(&SqlValue::Integer(1_700_000_000_000))
    );
}

#[test]
fn set_values_are_written_with_their_text_forms_and_json() {
    let node = Node {
        visibility: Some(Visibility::Protected),
        is_exported: Some(true),
        is_async: Some(false),
        decorators: Some(vec!["@a".into(), "@b(\"x\")".into()]),
        type_parameters: Some(vec![]),
        docstring: Some(String::new()),
        ..bare_node()
    };
    let columns = node_to_columns(&node).expect("encodes");
    let row = columns.as_slice();
    assert_eq!(
        row.column("visibility"),
        Some(&SqlValue::Text("protected".into()))
    );
    assert_eq!(row.column("is_exported"), Some(&SqlValue::Integer(1)));
    assert_eq!(row.column("is_async"), Some(&SqlValue::Integer(0)));
    // JSON.stringify: compact, with escapes.
    assert_eq!(
        row.column("decorators"),
        Some(&SqlValue::Text(r#"["@a","@b(\"x\")"]"#.into()))
    );
    // An empty list is truthy in JavaScript: written as [], not NULL.
    assert_eq!(
        row.column("type_parameters"),
        Some(&SqlValue::Text("[]".into()))
    );
    // `?? null` keeps an empty string.
    assert_eq!(
        row.column("docstring"),
        Some(&SqlValue::Text(String::new()))
    );
}
