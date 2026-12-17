// codechi:test rit
use super::merge_extra_json::merge_extra_json;
use crate::KernelError;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn node() -> Node {
    Node {
        id: "function:1".into(),
        kind: NodeKind::Function,
        name: "f".into(),
        qualified_name: "a.ts::f".into(),
        file_path: "a.ts".into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 9,
        docstring: None,
        signature: Some("f()".into()),
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 7,
    }
}

#[test]
fn keys_set_or_replace_node_fields_as_object_assign_does() {
    let merged = merge_extra_json(node(), r#"{"isAsync":true,"signature":"g()","decorators":["@x"]}"#).unwrap();
    assert_eq!(merged.is_async, Some(true));
    assert_eq!(merged.signature.as_deref(), Some("g()"));
    assert_eq!(merged.decorators, Some(vec!["@x".to_string()]));
    assert_eq!(merged.name, "f");
    assert_eq!(merged.updated_at, 7);
}

#[test]
fn an_empty_object_changes_nothing() {
    assert_eq!(merge_extra_json(node(), "{}").unwrap(), node());
}

#[test]
fn keys_the_node_type_does_not_have_are_dropped() {
    assert_eq!(merge_extra_json(node(), r#"{"somethingElse":1}"#).unwrap(), node());
}

#[test]
fn malformed_json_is_a_decode_error() {
    assert!(matches!(merge_extra_json(node(), "{"), Err(KernelError::Decode(_))));
}

#[test]
fn a_value_of_the_wrong_type_is_a_decode_error() {
    assert!(matches!(merge_extra_json(node(), r#"{"startLine":"x"}"#), Err(KernelError::Decode(_))));
}

#[test]
fn json_that_is_not_an_object_is_a_decode_error() {
    assert!(matches!(merge_extra_json(node(), "[1]"), Err(KernelError::Decode(_))));
}
