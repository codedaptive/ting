// codechi:test rit
//! `node_from_row`: the fork's `rowToNode`, and round trips through `node_to_columns`.

use super::node_to_columns_tests::bare_node;
use super::{node_from_row, node_to_columns, RowError, SqlValue};
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Visibility;

fn with(node: &Node, column: &'static str, value: SqlValue) -> Vec<(&'static str, SqlValue)> {
    let mut columns = node_to_columns(node).expect("encodes");
    columns
        .iter_mut()
        .find(|(name, _)| *name == column)
        .expect("a nodes column")
        .1 = value;
    columns
}

#[test]
fn a_fully_set_node_round_trips() {
    let node = Node {
        kind: NodeKind::Method,
        docstring: Some("Adds.".into()),
        signature: Some("(a: number) => number".into()),
        visibility: Some(Visibility::Public),
        is_exported: Some(true),
        is_async: Some(false),
        is_static: Some(true),
        is_abstract: Some(false),
        decorators: Some(vec!["@memo".into()]),
        type_parameters: Some(vec!["T".into(), "U".into()]),
        return_type: Some("Foo".into()),
        ..bare_node()
    };
    assert_eq!(
        node_from_row(node_to_columns(&node).expect("encodes").as_slice()),
        Ok(node)
    );
}

#[test]
fn unset_flags_read_back_as_false() {
    // The fork writes an unset flag as 0 and reads `=== 1`, so a node never reads back with no flag.
    let read = node_from_row(node_to_columns(&bare_node()).expect("encodes").as_slice())
        .expect("a valid row");
    assert_eq!(
        (
            read.is_exported,
            read.is_async,
            read.is_static,
            read.is_abstract
        ),
        (Some(false), Some(false), Some(false), Some(false))
    );
    assert_eq!(
        read,
        Node {
            is_exported: Some(false),
            is_async: Some(false),
            is_static: Some(false),
            is_abstract: Some(false),
            ..bare_node()
        }
    );
}

#[test]
fn a_flag_is_true_only_for_one() {
    for (value, expected) in [
        (SqlValue::Integer(1), true),
        (SqlValue::Integer(2), false),
        (SqlValue::Null, false),
    ] {
        let read = node_from_row(with(&bare_node(), "is_exported", value).as_slice())
            .expect("a valid row");
        assert_eq!(read.is_exported, Some(expected));
    }
}

#[test]
fn bad_json_reads_as_no_list() {
    for value in ["", "not json", "{\"a\":1}", "[1,2]", "null"] {
        let read = node_from_row(
            with(&bare_node(), "decorators", SqlValue::Text(value.into())).as_slice(),
        )
        .expect("a valid row");
        assert_eq!(read.decorators, None, "{value:?}");
    }
}

#[test]
fn a_row_selected_without_return_type_reads_it_as_none() {
    let mut columns = node_to_columns(&bare_node()).expect("encodes");
    columns.retain(|(name, _)| *name != "return_type");
    assert_eq!(
        node_from_row(columns.as_slice()).map(|n| n.return_type),
        Ok(None)
    );
}

#[test]
fn rows_a_node_cannot_hold_are_errors() {
    let unknown = with(&bare_node(), "kind", SqlValue::Text("gizmo".into()));
    assert_eq!(
        node_from_row(unknown.as_slice()),
        Err(RowError::UnknownValue {
            column: "kind",
            value: "gizmo".into()
        })
    );
    let negative = with(&bare_node(), "start_line", SqlValue::Integer(-1));
    assert_eq!(
        node_from_row(negative.as_slice()),
        Err(RowError::OutOfRange {
            column: "start_line",
            value: -1
        })
    );
    let null = with(&bare_node(), "name", SqlValue::Null);
    assert_eq!(
        node_from_row(null.as_slice()),
        Err(RowError::WrongType {
            column: "name",
            expected: "text",
            found: SqlValue::Null
        })
    );
    let mut missing = node_to_columns(&bare_node()).expect("encodes");
    missing.retain(|(name, _)| *name != "id");
    assert_eq!(
        node_from_row(missing.as_slice()),
        Err(RowError::MissingColumn { column: "id" })
    );
}
